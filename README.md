# libvtium

The terminal engine and the renderer of [vtium](https://github.com/vtium/vtium), as a Rust library for other programs. Give it the bytes that a program writes, and it keeps the screen they describe and draws that screen into memory. What it draws is what vtium's console draws.

![A large heading, a line of text, and samples of a curly underline, struck text, reverse video, box drawing and colors](docs/picture.png)

[`examples/picture.rs`](examples/picture.rs) made that picture:

```sh
cargo run --example picture --features render < examples/hello.txt > hello.ppm
```

## Use it

```toml
[dependencies]
libvtium = { git = "https://github.com/vtium/libvtium", features = ["render"] }
```

```rust
use libvtium::engine::Terminal;

let mut terminal = Terminal::new(80, 24, 1000);
terminal.input(b"Hello\x1b[6n");
// The program asked where the cursor is. The host sends it the answer.
assert_eq!(terminal.take_replies(), b"\x1b[1;6R");
```

| Feature | What it adds |
|---|---|
| none | The engine: the screen, the scrollback, the cursor, the answers to a program's questions, and the encoding of keys and the mouse |
| `render` | Fonts, and a renderer that draws the screen into memory |
| `images` | sixel, kitty graphics and iTerm2 pictures |
| `bidi` | Text that runs from right to left |

Your program brings the window, the keyboard, the clock and the pty. [vtium-qt](https://github.com/vtium/vtium-qt) is a small terminal that shows how a host is put together, and [the guide](https://lib.vtium.org/) goes further.

## Where the code is

This repository holds the interface: the names that other programs use, the tests of what they promise, and the examples. The code behind them is in vtium's own repository for now, and this crate names one release of it. A program that uses only `libvtium` changes nothing when the code moves here.

If you need something that is in vtium's crates and not here, [open an issue](https://github.com/vtium/libvtium/issues). Before 1.0 a name can still change between releases.

## License

[MIT](LICENSE). The built-in font is cut from Terminus and Unscii, and [vtium's notices](https://github.com/vtium/vtium/blob/main/COPYING) cover it.
