//! vtium's terminal engine and renderer, for programs other than the
//! console.
//!
//! [`engine`] reads the bytes that a program writes and keeps the screen
//! they describe. With the `render` feature, [`draw`] turns that screen into
//! pixels in memory, as the console draws it. Neither one opens a display,
//! a keyboard or a pty. That is the host's part.
//!
//! ```
//! use libvtium::engine::Terminal;
//!
//! let mut terminal = Terminal::new(80, 24, 1000);
//! terminal.input(b"Hello\x1b[6n");
//! // The program asked where the cursor is. The host sends it the answer.
//! assert_eq!(terminal.take_replies(), b"\x1b[1;6R");
//! ```
//!
//! # What this crate promises
//!
//! The names here are the ones that other programs use. A name that a
//! program needs and does not find is worth asking for, because taking it
//! from vtium's own crates ties the program to the console's insides.
//! Before 1.0 a name can still change, and the release notes say so.

/// The terminal: what a program's bytes mean, and the screen they make.
pub mod engine {
    /// Which way a paragraph runs.
    #[cfg(feature = "bidi")]
    pub use vtium_term::TextDirection;
    /// The screen, and one moment of it to draw.
    pub use vtium_term::{
        Age, Cursor, CursorShape, CursorStyle, Damage, Frame, Palette, Screen, Special,
    };
    /// How a character looks.
    pub use vtium_term::{Attrs, Color, Rgb, Script, Style, UnderlineStyle};
    /// A line and the characters on it.
    pub use vtium_term::{
        Cell, Glyph, Line, LineFlags, LineId, LineSize, LinkId, SizedRun, TextSize, Width,
    };
    /// How many cells a piece of text takes.
    pub use vtium_term::{ClusterWidth, Clusters, cluster_width, clusters};
    /// The terminal itself.
    pub use vtium_term::{InputStep, InputStop, Terminal, WidthMethod};
    /// What the person types and points at, for the engine to encode.
    pub use vtium_term::{
        Key, KeyEvent, Mods, MouseButton, MouseEvent, MouseTracking, PointerShape,
    };
}

/// The pictures that a program shows on the screen.
#[cfg(feature = "images")]
pub mod images {
    pub use vtium_image::{ImageKey, NewImage, Pixels, Refusal};
    pub use vtium_term::{ImageNote, ImageString};
}

/// Fonts, and a renderer that draws a screen into memory with one.
#[cfg(feature = "render")]
pub mod draw {
    /// What a font is to the renderer. A program can bring its own by
    /// implementing [`Face`].
    pub use vtium_font::{
        Cell as CellSize, Face, Font, Format, Glyph as DrawnGlyph, Style as FaceStyle,
        Width as GlyphWidth, set::own::OwnFace as BuiltIn,
    };
    /// The renderer and the memory it draws into.
    pub use vtium_render::{
        Canvas, Config, DrawState, Drawn, Orientation, Rect, Renderer, Stats, Target,
    };

    /// The font that is part of vtium, at a cell of `width` by `height`
    /// pixels. It holds ASCII, Latin-1, box drawing and the rest of code
    /// page 437, and draws any other character as a hollow box. `None` for a
    /// cell of no size, or one too large to draw.
    pub fn built_in(width: u32, height: u32) -> Option<Font<BuiltIn>> {
        let sides = 1..=vtium_font::CELL_SIDE_MAX;
        if !sides.contains(&width) || !sides.contains(&height) {
            return None;
        }
        let cell = CellSize { width, height };
        Some(Font::new(vtium_font::set::own::face(cell)?))
    }
}
