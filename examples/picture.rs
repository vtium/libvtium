//! Draws what a program printed as a picture, with vtium's renderer.
//!
//!     ls --color=always | cargo run --example picture --features render > ls.ppm
//!
//! The picture is a PPM file, 80 columns by 24 rows in the built-in font.

use libvtium::draw::{Canvas, Config, DrawState, Renderer, built_in};
use libvtium::engine::{Age, Terminal};
use std::io::{self, Read, Write};

fn main() -> io::Result<()> {
    let (cols, rows, cell) = (80, 24, (8, 16));
    let mut typed = Vec::new();
    io::stdin().read_to_end(&mut typed)?;
    let mut terminal = Terminal::new(cols, rows, 0);
    // A terminal device adds the carriage return that a pipe leaves out.
    for line in typed.split_inclusive(|&b| b == b'\n') {
        terminal.input(line);
        if line.ends_with(b"\n") {
            terminal.input(b"\r");
        }
    }
    let (width, height) = (cols as u32 * cell.0, rows as u32 * cell.1);
    let mut canvas = Canvas::new(width, height, 0);
    let font = built_in(cell.0, cell.1).expect("the built-in font draws an 8 by 16 cell");
    let mut renderer = Renderer::new(font, width, height, Config::default());
    let frame = terminal.screen().frame(terminal.palette(), Age::NEVER);
    renderer.draw(&frame, &mut canvas, 0, &DrawState::default());
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "P6 {width} {height} 255")?;
    for pixel in canvas.pixels() {
        out.write_all(&pixel.to_be_bytes()[1..])?;
    }
    out.flush()
}
