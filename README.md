<p align="center"><img src="assets/p-rust-logo.png" width="112" alt="P-Rust logo"></p>

<h1 align="center">P-Rust</h1>

<p align="center">Write your app once in Rust. Run it on Android, iPhone, the web, Windows, macOS and Linux.</p>

<p align="center">
<a href="https://yagiz243.github.io/p-rust-docs/">Documentation</a> ·
<a href="https://github.com/Yagiz243/p-rust-examples">Examples</a> ·
<a href="README.fr.md">Français</a>
</p>

You describe screens in Rust. P-Rust draws them with Jetpack Compose on Android, SwiftUI on iPhone, and a web page in the browser and in desktop windows.

```rust
use p_rust::*;

#[derive(Default)]
struct Counter { total: i32 }

#[derive(Clone)]
enum Msg { Add }

impl App for Counter {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Add => self.total += 1,
        }
    }

    fn view(&self) -> Widget<Msg> {
        screen("Counter", [
            text(self.total).style(Style::Display),
            button("Add").primary().on_click(Msg::Add),
        ])
    }
}

export_app!(Counter);
```

## Install

With [Rust](https://rustup.rs) installed:

```
cargo install --git https://github.com/Yagiz243/p-rust p-rust-cli
p-rust new my-app
cd my-app
p-rust run web
```

Then replace `web` with `android`, `ios`, `windows`, `mac` or `linux`. `p-rust doctor` tells you what each platform needs.

## Platforms

| Platform | Tested |
|---|---|
| Android 8 and later | in an emulator |
| iPhone, iOS 17 and later | in a simulator |
| Windows 10 and 11 | on Windows |
| macOS 11 and later | on macOS 15 |
| Linux | by hand |
| Web | in Chrome |

Android, iPhone, Windows and Mac tests run on GitHub with the [example apps](https://github.com/Yagiz243/p-rust-examples).

## Learn more

- [Read the documentation](https://yagiz243.github.io/p-rust-docs/), in English and French: installation, screens, data, servers and publishing.
- [Try the examples](https://github.com/Yagiz243/p-rust-examples): a to-do list, a shop, a chat with its server, a social feed.

## Status

P-Rust is young. The API can still change, and apps have been tried on few real phones. The command line tool still speaks French, and an English version is on the way. Server push notifications in Android and iPhone apps, and Bluetooth, are not available yet.

Questions, bugs and ideas are welcome in the [issues](https://github.com/Yagiz243/p-rust/issues).

## License

[MIT](LICENSE). The bundled Figtree font uses the SIL Open Font License, and the icons come from Material Icons (Apache 2.0).

P-Rust is an independent project, not affiliated with or endorsed by the Rust Foundation.
