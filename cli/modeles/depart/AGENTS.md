# Write a P-Rust app

This summary is for AI assistants and developers. The app fits in `src/lib.rs`.
Do not write Kotlin, HTML or CSS: everything goes through the components below. Do not invent a
component: if a need is not covered, say so.

## Principle

1. `struct`: the state of the app.
2. `enum Msg` (`#[derive(Clone)]`): everything that can happen.
3. `update(&mut self, msg, ctx)`: changes the state. Never wait, never call `thread::sleep`.
4. `view(&self) -> Widget<Msg>`: describes the screen from the state.
5. `export_app!(MyApp);` once, at the end.

The state must implement `Default`. Navigation: keep the current screen in an `enum`, and choose with `match`.

## Components

Layout: `screen(title, [..])`, `column([..])`, `row([..])`, `list([..])`, `grid([..])` (2 columns),
`card([..])`, `divider()`, `wrap([..])` (wraps to the next line), `strip(width, [..])` (scrolls sideways).
Display: `text(x)`, `pair(label, value)`, `tag(x)` (`.icon` `.tint(color)` `.on_click(msg)`), `avatar(name)`, `picture(art)`, `photo(&photo)`, `loading()`,
`time(seconds)` (Unix time), `bubble(text, from_me)` (chat message), `progress(0.0 to 1.0)`, `photo_at(url)`,
`audio(url, seconds)`, `video(url)`, `map(latitude, longitude)`.
Actions: `button(x)`, `icon_button(Icon, label)`, `text_field(label, value)`, `switch(label, on)`, `item(title, ticked)`,
`menu_item(icon, label, detail)`, `stepper(n)`, `chips([chip(label, selected, msg)])`.
Forms: `checkbox(label, ticked)`, `slider(label, value, 0.0..=100.0)`, `select(label, ["A", "B"], Option<usize>)`,
`date_field(label, "2026-12-25")`, `time_field(label, "14:30")` (empty text: nothing chosen).
Social feed: `banner(cover, photo, name)`, `people([(photo, name)], text)`, `story(StoryPage { .. })`,
`reels([reel(url).with([..]).action(Icon, label, active, msg)])`, `search_bar(title, detail)`,
`pin_map([pin(latitude, longitude, name, selected, msg)])` (`.on_pick(|latitude, longitude| msg)` to choose a place), `calendar(title, offset, [(DayLook::Free, Some(msg))])`,
`curve([1.0, 2.0], from, to)`. `story` and `reels` go alone in a screen; `reels` accepts `chips` above it.
Animations: `reveal(visible, [..])` opens and closes; keep it in the view even when closed.
`.animate(Animation::Fade / Rise / Zoom)`, placed last, animates the arrival of a component.

The children of one `[..]` or `vec![..]` are all `Widget<Msg>`.

Methods:

| Component | Methods |
|---|---|
| `screen` | `.subtitle(x)` `.on_back(msg)` `.action(Icon, label, msg)` `.cover(art)` `.footer([..])` `.stick_to_bottom()` `.dialog(dialog(title, text, (label, yes_msg), (label, no_msg)))` `.tabs([tab(label, Icon, selected, msg).badge(n)])` `.header([..])` `.floating(Icon, label, msg)` `.sheet([..], close_msg)` `.notice(x)` `.on_refresh(msg)` |
| `text` | `.style(Style::Title / Heading / Body / Caption / Error / Display)` `.center()` `.on_click(msg)` `.one_line()` `.max_lines(n)` `.accent()` `.tint(color)` `.verified(yes)` `.badges([colors])` `.icon(Icon)` `.eyebrow()` `.fit()` |
| `button` | `.primary()` `.solid()` `.plain()` `.small()` `.icon(Icon)` `.on_click(msg)`; without `on_click`, it is disabled |
| `icon_button` | `.primary()` `.plain()` `.small()` `.count(x)` `.dot(n)` `.active(yes)` `.on_click(msg)` |
| `bubble` | `.at(seconds)` `.status(1 to 3)` `.quote(name, text)` `.from(name, photo, first, last)` `.note(x)` `.highlight(yes)` `.faded()` `.on_long(msg)` `.with([..])` |
| `card` | `.primary()` `.flat()` `.flush()` `.chosen()` `.on_click(msg)` |
| `chips` | `.lines()` (underlined tabs) `.swipe()` (swiping the page changes tab; one row per screen) |
| `grid` | `.columns(n)` `.tight()` |
| `strip` | `.paged()` (one image per page, with "1/3") |
| `calendar` | `.arrows(Option<msg>, Option<msg>)` |
| `loading` | `.on_seen(msg)` to load more |
| `row` | `.top()` |
| `video` | `.ratio(w, h)` `.quiet()` `.on_click(msg)` `.on_double(msg)` |
| `text_field` | `.on_input(Msg::Variant)` `.on_submit(msg)` `.password()` `.multiline()` `.placeholder(x)` `.icon(Icon)` |
| `switch` | `.on_toggle(msg)` |
| `checkbox` | `.on_toggle(msg)` |
| `slider` | `.on_change(Msg::Variant)` (an `f64`) `.step(x)` `.unit("kg")` |
| `select` | `.on_select(Msg::Variant)` (a `usize`) `.placeholder(x)` |
| `date_field`, `time_field` | `.on_input(Msg::Variant)` (a `String`) `.placeholder(x)` |
| `item` | `.on_toggle(msg)` `.on_click(msg)` |
| `menu_item` | `.on_click(msg)` |
| `stepper` | `.on_less(msg)` `.on_more(msg)` |
| `pair` | `.strong()` |
| `photo`, `photo_at` | `.height(n)` `.size(n)` `.ratio(w, h)` `.round()` `.ring(yes)` `.fallback(name)` `.overlay(title, detail)` `.label(x)` `.favorite(yes, msg)` `.with_plus()` `.on_click(msg)` `.on_double(msg)` |
| `picture` | `.background(Color(0xrrggbb))` `.height(n)` `.size(n)` `.stamp(url)` |

`on_input` takes a variant that holds a `String`: `Msg::Name(String)` gives `.on_input(Msg::Name)`.

Icons: `Home`, `Search`, `Cart`, `Person`, `Settings`, `Favorite`, `FavoriteOutline`, `Bell`, `Receipt`, `Logout`, `Send`, `Chat`, `Add`, `Delete`,
`Mic`, `Image`, `Camera`, `Video`, `Place`, `Close`. Any other icon: `Icon::Path("SVG path on 24 × 24")`; a leading `~` draws it as an outline,
like Lucide icons.

Appearance: `fn theme(&self) -> Theme` (light and dark colours, corners, font) and `fn look(&self) -> Look`
(`pill`, `glass`, `outline`, `compact`, `system_font`, `dark`, `button`), with `..Default::default()`.

Illustrations: `Art { width, height, shapes: vec![Shape::path("M… Z", 0xrrggbb), Shape::ellipse(cx, cy, rx, ry, 0xrrggbb)] }`.

## Store data

`fn save(&self) -> Option<String>` is called after each message, `fn load(&mut self, saved: &str)` at startup.
Use `serde_json`. Never store a password. In `load`, ignore data that cannot be read.

## Internet

```rust
use p_rust::http::{Error, Request};

// In update:
ctx.send(Request::get("https://example.com/notes").bearer(&token), |r| Msg::Notes(r.json()));
ctx.send(Request::post(url).json(&data), |r| Msg::Sent(r.json()));

// The answer comes back as a message: Msg::Notes(Result<Vec<Note>, Error>)
```

`Error` is `Unreachable`, `Status(code, text)` or `Invalid(text)`. Always handle the error, and show
`loading()` while waiting. First request at startup: `fn start(&mut self, ctx: &mut Ctx<Msg>)`.
Android only accepts HTTPS, except `10.0.2.2` and `localhost` during development.
Never put a secret key in the app: anyone can extract it from an APK.

Real time (WebSocket), with `use p_rust::live::Event;`: `ctx.connect(name, "wss://…", Msg::Live)`, `ctx.emit(name, &value)`,
`ctx.emit_text(name, text)`, `ctx.disconnect(name)`. `Event` is `Open`, `Message(String)` or `Closed`; `event.json()` reads a message. After `Closed`,
call `connect` again with `ctx.after(3000, Msg::Reconnect)`. A browser cannot send a header: put the token in the
first message, at `Open`.

## Phone

In `update`, with `use p_rust::device::{Error, Media, Notification, Photo, Position};`:

- with an answer: `ctx.take_photo(f)`, `ctx.pick_photo(f)` (`Result<Photo, Error>`), `ctx.locate(f)` (`Result<Position, Error>`),
  `ctx.notify(Notification::new(id, title, text).after_seconds(n), f)` (`Result<(), Error>`)
- voice, video and document: `ctx.record(f)` (`Result<(), Error>`), `ctx.stop_recording(f)`, `ctx.pick_video(f)` and `ctx.pick_file(f)` (`Result<Media, Error>`),
  `ctx.cancel_recording()`; send with `Request::post(url).media(&media)`, and `.form("field")` for a form
- without an answer: `ctx.call(number)`, `ctx.sms(number, text)`, `ctx.email(address, subject, text)`, `ctx.open(url)`,
  `ctx.share(text)`, `ctx.copy(text)`, `ctx.vibrate()`, `ctx.open_settings()` (after a refused permission), `ctx.cancel_notification(id)`, `ctx.delete_photo(&photo)`, `ctx.clear_files()` (all the files kept by the app)

`f` is often a variant of `Msg`. `Error` is `Denied`, `Cancelled`, `Unavailable` or `NotDeclared`.
Notifications, location and microphone: add `permissions = ["notifications", "location", "microphone"]` under `[package.metadata.p-rust]`.
A `Photo` is kept with `save` and sent with `Request::post(url).photo(&photo)`.
There are two `Error` types: `p_rust::http::Error` and `p_rust::device::Error`. Rename one of them if you use both.
Links (Android): `links = ["example.com/p/"]` under `[package.metadata.p-rust]`, then `fn link(&self, url: &str) -> Option<Msg>` in `App`.
The site must also publish `/.well-known/assetlinks.json` with the `id` and signature of the app.
New version (Android, outside the Play Store): `ctx.install_update(url, f)` with the `"updates"` permission downloads an APK and installs it.
Notifications from a server: on the web and Android, with `ctx.subscribe_push(key, f)`. Android needs `google_services = "google-services.json"` (Firebase). Not available: Bluetooth.

## Settings

Under `[package.metadata.p-rust]` in `Cargo.toml`: `name`, `id` (unique, permanent once published), `color` (icon background),
`icon` (a square PNG of 512 pixels or more), `description`, `permissions`, and `language` (such as `"fr"`).
P-Rust writes a few words itself, such as "Back" or "Show". They exist in English and French, and follow the device.
`language` forces one of the two.

## Test

```rust
let (mut app, mut ctx) = (MyApp::default(), Ctx::default());
app.update(Msg::Load, &mut ctx);
let (request, msg) = ctx.answer(Response::new(200, "[]"));
app.update(msg, &mut ctx);
```

For the phone: `let (request, msg) = ctx.answer_device(Response::new(403, ""));`, where `msg` is an `Option`.

Check with `cargo test`, then `p-rust run web`.
