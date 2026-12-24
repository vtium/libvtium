//! What a program that uses this library can count on, checked through the
//! library's own names alone.

use libvtium::engine::{Glyph, Line, LineSize, Terminal};

fn text(line: &Line) -> String {
    let text: String = line
        .cells()
        .iter()
        .map(|&cell| match line.glyph(cell) {
            Glyph::Char(c) => c.to_string(),
            Glyph::Cluster(s) => s.into(),
            Glyph::Empty => " ".into(),
        })
        .collect();
    text.trim_end().into()
}

#[test]
fn bytes_make_a_screen() {
    let mut terminal = Terminal::new(20, 3, 10);
    let bytes = b"Loading\rDone\x1b[K\r\nReady";
    assert_eq!(terminal.input(bytes), bytes.len());
    let screen = terminal.screen();
    assert_eq!(text(screen.line(0).unwrap()), "Done");
    assert_eq!(text(screen.line(1).unwrap()), "Ready");
    assert_eq!(screen.cursor(), (5, 1));
}

#[test]
fn a_question_gets_its_answer_from_the_host() {
    let mut terminal = Terminal::new(20, 3, 0);
    terminal.input(b"ab\x1b[6n");
    assert_eq!(terminal.take_replies(), b"\x1b[1;3R");
    assert_eq!(terminal.take_replies(), b"");
}

#[test]
fn each_half_of_a_tall_line_stands_alone() {
    let mut terminal = Terminal::new(20, 3, 0);
    terminal.input(b"\x1b#3Big\r\n\x1b#4Big\r\n\x1b#6Wide");
    let sizes: Vec<_> = (0..3)
        .map(|y| terminal.screen().line(y).unwrap().flags().size())
        .collect();
    assert_eq!(
        sizes,
        [
            LineSize::DoubleHeightTop,
            LineSize::DoubleHeightBottom,
            LineSize::DoubleWidth
        ]
    );
}

#[cfg(feature = "render")]
mod drawing {
    #[test]
    fn the_built_in_font_refuses_a_cell_it_cannot_draw() {
        assert!(built_in(0, 16).is_none() && built_in(8, 1_000_000).is_none());
        assert!(built_in(8, 16).is_some());
    }

    use libvtium::draw::{Canvas, Config, DrawState, Renderer, built_in};
    use libvtium::engine::{Age, Terminal};

    const CELL: (u32, u32) = (8, 16);

    /// The rows of pixels that hold any ink, for what `bytes` draw on a
    /// screen of 8 by 2 cells.
    fn draw(bytes: &[u8]) -> Canvas {
        let mut terminal = Terminal::new(8, 2, 0);
        // Without the cursor, every pixel comes from the text.
        terminal.input(b"\x1b[?25l");
        terminal.input(bytes);
        let (width, height) = (8 * CELL.0, 2 * CELL.1);
        let mut canvas = Canvas::new(width, height, 0);
        let font = built_in(CELL.0, CELL.1).unwrap();
        let mut renderer = Renderer::new(font, width, height, Config::default());
        renderer.draw(
            &terminal.screen().frame(terminal.palette(), Age::NEVER),
            &mut canvas,
            0,
            &DrawState::default(),
        );
        canvas
    }

    fn cell(canvas: &Canvas, col: u32, row: u32) -> Vec<u32> {
        let (x, y) = (col * CELL.0, row * CELL.1);
        (y..y + CELL.1)
            .flat_map(|y| (x..x + CELL.0).map(move |x| (x, y)))
            .map(|(x, y)| canvas.pixel(x, y).unwrap())
            .collect()
    }

    #[test]
    fn a_background_fills_its_cell_and_no_other() {
        let canvas = draw(b"\x1b[48;2;255;0;0m \x1b[0m ");
        assert!(cell(&canvas, 0, 0).iter().all(|&p| p == 0xff_00_00));
        assert!(
            cell(&canvas, 1, 0)
                .iter()
                .all(|&p| p == cell(&canvas, 7, 1)[0])
        );
    }

    #[test]
    fn a_letter_has_ink_in_its_own_color() {
        let canvas = draw(b"\x1b[38;2;0;255;0mH");
        let ink = cell(&canvas, 0, 0)
            .iter()
            .filter(|&&p| p == 0x00_ff_00)
            .count();
        assert!((10..100).contains(&ink), "{ink} pixels");
    }

    #[test]
    fn a_tall_letter_is_the_small_one_twice_as_large() {
        let small = draw(b"\x1b[38;2;0;255;0mH");
        let tall = draw(b"\x1b[38;2;0;255;0m\x1b#3H\r\n\x1b#4H");
        let lit = |c: &Canvas, x, y| c.pixel(x, y) == Some(0x00_ff_00);
        for y in 0..2 * CELL.1 {
            for x in 0..2 * CELL.0 {
                assert_eq!(lit(&tall, x, y), lit(&small, x / 2, y / 2), "at {x}, {y}");
            }
        }
    }
}

#[cfg(feature = "bidi")]
#[test]
fn right_to_left_text_is_kept_in_the_order_it_was_written() {
    let mut terminal = Terminal::new(20, 1, 0);
    terminal.input("שלום".as_bytes());
    assert_eq!(text(terminal.screen().line(0).unwrap()), "שלום");
}
