//! P-Rust: write apps in Rust.
//! The app describes its screen in Rust, and a renderer draws it: Jetpack Compose on Android,
//! SwiftUI on iPhone, a web page in the browser and in desktop windows.

#[cfg(not(target_arch = "wasm32"))]
pub mod jni;

pub mod call;
pub mod device;
pub mod http;
pub mod live;

use device::{Device, Media, Notification, Photo, Picked, Position};
use http::{Request, Response};
use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::Rc;

/// An illustration made of solid shapes. It stays sharp at any size.
#[derive(Clone, Debug)]
pub struct Art {
    pub width: f32,
    pub height: f32,
    pub shapes: Vec<Shape>,
}

/// A shape: an SVG path and a colour.
#[derive(Clone, Debug)]
pub struct Shape {
    path: Cow<'static, str>,
    color: Color,
    x: f32,
    y: f32,
    scale: f32,
}

impl Shape {
    pub fn path(path: impl Into<Cow<'static, str>>, color: u32) -> Self {
        Shape { path: path.into(), color: Color(color), x: 0.0, y: 0.0, scale: 1.0 }
    }

    pub fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, color: u32) -> Self {
        let (left, d) = (cx - rx, rx * 2.0);
        Self::path(
            format!("M{left} {cy} a{rx} {ry} 0 1 0 {d} 0 a{rx} {ry} 0 1 0 -{d} 0 Z"),
            color,
        )
    }
}

impl Art {
    /// The shapes, moved and scaled, to compose a scene.
    pub fn placed(self, x: f32, y: f32, scale: f32) -> impl Iterator<Item = Shape> {
        self.shapes.into_iter().map(move |s| Shape {
            x: x + s.x * scale,
            y: y + s.y * scale,
            scale: s.scale * scale,
            ..s
        })
    }
}

/// An app: a state, messages, and a view.
pub trait App: Default {
    type Msg: Clone + 'static;

    /// Changes the state. `ctx` sends requests and talks to the phone.
    fn update(&mut self, msg: Self::Msg, ctx: &mut Ctx<Self::Msg>);

    /// Describes the screen that matches the state.
    fn view(&self) -> Widget<Self::Msg>;

    /// Colours, corners and font of the app.
    fn theme(&self) -> Theme {
        Theme::default()
    }

    /// Appearance settings that change every component at once.
    fn look(&self) -> Look {
        Look::default()
    }

    /// Data to keep on the device. Called after each message.
    fn save(&self) -> Option<String> {
        None
    }

    /// Receives at startup what `save` returned.
    fn load(&mut self, _saved: &str) {}

    /// Called once at startup, after `load`.
    fn start(&mut self, _ctx: &mut Ctx<Self::Msg>) {}

    /// The page goes to the background (`false`) or comes back (`true`). On the web and iPhone.
    fn visible(&mut self, _visible: bool, _ctx: &mut Ctx<Self::Msg>) {}

    /// Where the user is: open screens, text being typed. Android can close an app while a file is being
    /// picked or another app is open, and gives this back to `restore` when the user returns.
    /// Keep passwords out of it. On Android.
    fn place(&self) -> Option<String> {
        None
    }

    /// Goes back to what `place` returned. Called after `start`.
    fn restore(&mut self, _place: &str, _ctx: &mut Ctx<Self::Msg>) {}

    /// A file picked just before the app was closed by the phone. Called after `restore`. The message goes to `update`.
    fn picked(&self, _file: Picked) -> Option<Self::Msg> {
        None
    }

    /// Someone opened a link of the app, such as `https://example.com/p/12`. The message goes to `update`.
    /// Needs `links = ["example.com/p/"]` in Cargo.toml. On Android.
    fn link(&self, _url: &str) -> Option<Self::Msg> {
        None
    }
}

enum Call {
    Http(Request),
    Device(Device),
}

type Reply<M> = Box<dyn FnOnce(Response) -> M>;
/// Le nom de l'appel parmi les connexions en temps réel.
const CALL: &str = "@call";

type Listener<M> = Rc<dyn Fn(live::Event) -> M>;

/// What an app can ask of the phone during `update`.
pub struct Ctx<M> {
    calls: Vec<(Call, Option<Reply<M>>)>,
    listeners: HashMap<String, Listener<M>>,
}

impl<M> Default for Ctx<M> {
    fn default() -> Self {
        Ctx { calls: Vec::new(), listeners: HashMap::new() }
    }
}

impl<M> Ctx<M> {
    /// Sends a request. The answer comes back to `update` as a message.
    pub fn send(&mut self, request: Request, reply: impl FnOnce(Response) -> M + 'static) {
        self.calls.push((Call::Http(request), Some(Box::new(reply))));
    }

    fn ask(&mut self, device: Device, reply: impl FnOnce(Response) -> M + 'static) {
        self.calls.push((Call::Device(device), Some(Box::new(reply))));
    }

    fn tell(&mut self, device: Device) {
        self.calls.push((Call::Device(device), None));
    }

    /// Opens the camera.
    pub fn take_photo(&mut self, reply: impl FnOnce(Result<Photo, device::Error>) -> M + 'static) {
        self.ask(Device::TakePhoto, |r| reply(device::result(r)));
    }

    /// Lets the user pick an existing photo.
    pub fn pick_photo(&mut self, reply: impl FnOnce(Result<Photo, device::Error>) -> M + 'static) {
        self.ask(Device::PickPhoto, |r| reply(device::result(r)));
    }

    /// Lets the user pick a video.
    pub fn pick_video(&mut self, reply: impl FnOnce(Result<Media, device::Error>) -> M + 'static) {
        self.ask(Device::PickVideo, |r| reply(device::result(r)));
    }

    /// Lets the user pick a document: a PDF, a spreadsheet, an archive…
    pub fn pick_file(&mut self, reply: impl FnOnce(Result<Media, device::Error>) -> M + 'static) {
        self.ask(Device::PickFile, |r| reply(device::result(r)));
    }

    /// Starts recording the microphone. Needs `permissions = ["microphone"]` in Cargo.toml.
    pub fn record(&mut self, reply: impl FnOnce(Result<(), device::Error>) -> M + 'static) {
        self.ask(Device::Record, |r| reply(device::result(r)));
    }

    /// Ends the recording and gives the sound.
    pub fn stop_recording(&mut self, reply: impl FnOnce(Result<Media, device::Error>) -> M + 'static) {
        self.ask(Device::StopRecord, |r| reply(device::result(r)));
    }

    /// Drops the recording.
    pub fn cancel_recording(&mut self) {
        self.tell(Device::CancelRecord);
    }

    /// Deletes a photo kept by the app.
    pub fn delete_photo(&mut self, photo: &Photo) {
        self.tell(Device::DeletePhoto(photo.clone()));
    }

    /// Deletes all the photos, sounds, videos and documents kept by the app. Taken and picked
    /// files stay on the phone until they are deleted: call this in `start` if the app
    /// sends them to a server and does not need them afterwards.
    pub fn clear_files(&mut self) {
        self.tell(Device::ClearFiles);
    }

    /// Shows a notification. Needs `permissions = ["notifications"]` in Cargo.toml.
    pub fn notify(
        &mut self,
        notification: Notification,
        reply: impl FnOnce(Result<(), device::Error>) -> M + 'static,
    ) {
        self.ask(Device::Notify(notification), |r| reply(device::result(r)));
    }

    /// Cancels a scheduled notification, or removes the one on screen.
    pub fn cancel_notification(&mut self, id: u32) {
        self.tell(Device::CancelNotification(id));
    }

    /// Asks permission for notifications sent by a server, even when the page is closed.
    /// `key` is the server's public VAPID key. The answer is the subscription, in JSON, to give to the server.
    /// Call it after a tap on a button. On the web on iPhone, the page must first be added to the Home Screen.
    ///
    /// On Android, `key` is not used and the answer is the Firebase token of the phone. Needs
    /// `google_services = "google-services.json"` and `permissions = ["notifications"]` in Cargo.toml.
    /// Android shows these notifications while the app is closed or hidden, not while it is on screen. A tap
    /// opens the app and gives `link`, from the data of the notification, to `App::link`.
    pub fn subscribe_push(
        &mut self,
        key: impl Into<String>,
        reply: impl FnOnce(Result<String, device::Error>) -> M + 'static,
    ) {
        self.ask(Device::SubscribePush(key.into()), |r| reply(device::result(r)));
    }

    /// Downloads a new version of the app (an APK, at an `https:` address) and installs it. The phone asks the user
    /// to confirm, and Android refuses an APK of another app or with another signature. The app closes during the
    /// installation, so the answer matters only when it fails. Needs `permissions = ["updates"]` in Cargo.toml.
    /// Only on Android, for an app given outside the Play Store: the Play Store forbids it and updates apps itself.
    pub fn install_update(&mut self, url: impl Into<String>, reply: impl FnOnce(Result<(), device::Error>) -> M + 'static) {
        self.ask(Device::Install(url.into()), |r| reply(device::result(r)));
    }

    /// Asks for the location. Needs `permissions = ["location"]` in Cargo.toml.
    pub fn locate(&mut self, reply: impl FnOnce(Result<Position, device::Error>) -> M + 'static) {
        self.ask(Device::Locate, |r| reply(device::result(r)));
    }

    /// Opens the share menu of the phone.
    pub fn share(&mut self, text: impl Into<String>) {
        self.tell(Device::Share(text.into()));
    }

    /// Opens a website (`https:`) or a place (`geo:`).
    pub fn open(&mut self, url: impl Into<String>) {
        self.tell(Device::Open(url.into()));
    }

    /// Opens the phone app with this number. The user starts the call.
    pub fn call(&mut self, number: &str) {
        self.tell(Device::Open(format!("tel:{}", device::encode(number))));
    }

    /// Prepares an SMS. The user sends it.
    pub fn sms(&mut self, number: &str, text: &str) {
        self.tell(Device::Open(format!("sms:{}?body={}", device::encode(number), device::encode(text))));
    }

    /// Prepares an email. The user sends it.
    pub fn email(&mut self, address: &str, subject: &str, body: &str) {
        self.tell(Device::Open(format!(
            "mailto:{address}?subject={}&body={}",
            device::encode(subject),
            device::encode(body)
        )));
    }

    /// Copies a text.
    pub fn copy(&mut self, text: impl Into<String>) {
        self.tell(Device::Copy(text.into()));
    }

    /// Opens the settings of this app, on a phone. After two refusals, the phone no longer
    /// asks for a permission: only this page can give it.
    pub fn open_settings(&mut self) {
        self.tell(Device::OpenSettings);
    }

    /// Vibrates briefly.
    pub fn vibrate(&mut self) {
        self.tell(Device::Vibrate);
    }

    /// Sends this message later, as long as the app is open.
    pub fn after(&mut self, milliseconds: u32, msg: M)
    where
        M: 'static,
    {
        self.ask(Device::Wait(milliseconds), |_| msg);
    }

    /// Opens a real-time connection (`wss://…`). `name` tells it apart from others:
    /// a new connection with the same name replaces the old one.
    pub fn connect(
        &mut self,
        name: &str,
        url: impl Into<String>,
        listener: impl Fn(live::Event) -> M + 'static,
    ) {
        self.listeners.insert(name.to_string(), Rc::new(listener));
        self.tell(Device::Connect { name: name.to_string(), url: url.into() });
    }

    /// Sends a value as JSON on an open connection. It is lost if the connection is cut.
    pub fn emit(&mut self, name: &str, value: &impl serde::Serialize) {
        let text = serde_json::to_string(value).expect("this value cannot be written as JSON");
        self.tell(Device::Emit { name: name.to_string(), text });
    }

    /// Sends a text as is, for a server with its own rules (Socket.IO, for example).
    pub fn emit_text(&mut self, name: &str, text: impl Into<String>) {
        self.tell(Device::Emit { name: name.to_string(), text: text.into() });
    }

    /// Closes a connection. No more events arrive after that.
    pub fn disconnect(&mut self, name: &str) {
        self.listeners.remove(name);
        self.tell(Device::Disconnect(name.to_string()));
    }

    /// Asks permission for the microphone before a call. Needs `permissions = ["calls"]` in Cargo.toml.
    pub fn allow_microphone(&mut self, reply: impl FnOnce(Result<(), device::Error>) -> M + 'static) {
        self.ask(Device::AllowMicrophone, |r| reply(device::result(r)));
    }

    /// Starts the sound of a voice call, once the other person has answered. The person who
    /// calls passes `offer: true`, the other one `false`. `servers` is the JSON list of ICE
    /// servers, as a browser takes it. Needs `permissions = ["calls"]` in Cargo.toml.
    pub fn start_call(&mut self, offer: bool, servers: impl Into<String>, listener: impl Fn(call::Event) -> M + 'static) {
        self.listeners.insert(CALL.to_string(), Rc::new(move |e| listener(call::Event::from(e))));
        self.tell(Device::Call { offer, servers: servers.into() });
    }

    /// Gives the call a signal received from the other person.
    pub fn call_signal(&mut self, text: impl Into<String>) {
        self.tell(Device::CallSignal(text.into()));
    }

    /// The other person no longer hears you.
    pub fn mute_call(&mut self, on: bool) {
        self.tell(Device::MuteCall(on));
    }

    /// The sound comes out of the loudspeaker instead of the earpiece.
    pub fn call_speaker(&mut self, on: bool) {
        self.tell(Device::CallSpeaker(on));
    }

    /// Ends the sound of the call, and any ringing.
    pub fn hang_up(&mut self) {
        self.listeners.remove(CALL);
        self.tell(Device::HangUp);
    }

    /// Rings while someone waits for an answer.
    pub fn ring(&mut self, ring: call::Ring) {
        self.tell(Device::Ring(ring));
    }

    /// For tests: simulates an event of the call.
    pub fn call_event(&self, event: live::Event) -> M {
        self.listeners[CALL](event)
    }

    /// For tests: simulates an event on a connection.
    pub fn event(&self, name: &str, event: live::Event) -> M {
        self.listeners[name](event)
    }

    /// For tests: how many requests wait for an answer.
    pub fn waiting(&self) -> usize {
        self.calls.len()
    }

    /// For tests: takes the first Internet request and answers it.
    pub fn answer(&mut self, response: Response) -> (Request, M) {
        let place = self.calls.iter().position(|(call, _)| matches!(call, Call::Http(_)));
        match self.calls.remove(place.expect("no Internet request")) {
            (Call::Http(request), Some(reply)) => (request, reply(response)),
            _ => unreachable!(),
        }
    }

    /// For tests: takes the first request made to the phone. The message is `None`
    /// if the app expects no answer.
    pub fn answer_device(&mut self, response: Response) -> (Device, Option<M>) {
        let place = self.calls.iter().position(|(call, _)| matches!(call, Call::Device(_)));
        match self.calls.remove(place.expect("no request to the phone")) {
            (Call::Device(device), reply) => (device, reply.map(|r| r(response))),
            _ => unreachable!(),
        }
    }
}

/// A colour, written as on the web: `Color(0xffc91f)`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color(pub u32);

impl Color {
    fn hex(self) -> String {
        format!("#{:06x}", self.0 & 0xffffff)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Palette {
    pub background: Color,
    /// Background of fields and list rows.
    pub surface: Color,
    pub text: Color,
    /// Background of primary buttons.
    pub accent: Color,
    pub on_accent: Color,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Font {
    Sans,
    Serif,
    Mono,
}

/// The overall look of an app. Everything is `false` by default.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Look {
    /// Pill-shaped buttons.
    pub pill: bool,
    /// Floating menu and frosted glass header: the content scrolls behind.
    pub glass: bool,
    /// Thin borders instead of shadows.
    pub outline: bool,
    /// Smaller text and spacing, to show more content.
    pub compact: bool,
    /// The phone's own font instead of Figtree.
    pub system_font: bool,
    /// Forces dark or light mode. `None` follows the phone.
    pub dark: Option<bool>,
    /// Background and text of the main buttons. `None` uses the accent colour of the theme.
    pub button: Option<(Color, Color)>,
}

/// The phone chooses `light` or `dark` from its settings.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub light: Palette,
    pub dark: Palette,
    /// Corner radius of buttons, from 0 (square) to 30 (pill).
    pub radius: u8,
    pub font: Font,
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            light: Palette {
                background: Color(0xffc91f),
                surface: Color(0xffffff),
                text: Color(0x14212b),
                accent: Color(0x14212b),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x122a33),
                surface: Color(0x0a1a20),
                text: Color(0xf4f7f5),
                accent: Color(0xffc91f),
                on_accent: Color(0x14212b),
            },
            radius: 30,
            font: Font::Sans,
        }
    }
}

pub enum Widget<M> {
    Column(Vec<Widget<M>>),
    Row(Vec<Widget<M>>),
    Text { value: String, style: Style, center: bool },
    Button { label: String, primary: bool, on_click: Option<M> },
    /// Text field: `on_input` receives the whole text at each keystroke.
    TextField {
        label: String,
        value: String,
        placeholder: String,
        icon: Option<Icon>,
        multiline: bool,
        password: bool,
        on_input: Option<fn(String) -> M>,
        on_submit: Option<M>,
    },
    /// List of rows made with `item`.
    List(Vec<Widget<M>>),
    /// List row: a checkbox and a title that can be tapped.
    Item { title: String, checked: bool, on_toggle: Option<M>, on_click: Option<M> },
    /// Screen with a title bar and, if needed, a back button.
    Screen {
        title: String,
        subtitle: String,
        cover: Option<Art>,
        on_back: Option<M>,
        action: Option<Action<M>>,
        body: Vec<Widget<M>>,
        footer: Vec<Widget<M>>,
        tabs: Vec<Tab<M>>,
        dialog: Option<Dialog<M>>,
        stick: bool,
    },
    /// Block on a coloured background, which can be tapped.
    Card { children: Vec<Widget<M>>, primary: bool, on_click: Option<M> },
    /// Two-column grid.
    Grid(Vec<Widget<M>>),
    /// Illustration, with or without a coloured background. Without `size`, it takes the full width.
    Picture { art: Art, background: Option<Color>, height: u16, size: Option<u16> },
    /// Photo taken or picked with `Ctx`.
    Photo { id: String, height: u16, size: Option<u16>, whole: bool, on_click: Option<M> },
    /// Sound player.
    Audio { src: String, seconds: u32 },
    /// Video player.
    Video { src: String, height: u16 },
    /// Map centred on a place.
    Map { latitude: f64, longitude: f64, height: u16, on_click: Option<M> },
    /// Map with several points, moved with a finger.
    PinMap { pins: Vec<Pin<M>>, height: u16, on_pick: Option<fn(f64, f64) -> M> },
    /// Filter buttons, on a scrolling row.
    Chips(Vec<Chip<M>>),
    /// Quantity with minus and plus. Keeps its size in a row.
    Stepper { value: u32, on_less: Option<M>, on_more: Option<M> },
    /// A label on the left and a value on the right.
    Pair { label: String, value: String, strong: bool },
    Divider,
    /// Waiting indicator, for example during a request.
    Loading,
    /// Small status label.
    Tag(String),
    /// Round button with an icon.
    IconButton { icon: Icon, label: String, primary: bool, on_click: Option<M> },
    /// Message in a conversation, on the right when it comes from the user.
    Bubble { text: String, children: Vec<Widget<M>>, mine: bool, at: Option<i64>, status: u8 },
    /// Time or date, in the phone's time zone.
    Time(i64),
    /// Circle with a person's initials.
    Avatar(String),
    /// Menu row with an icon.
    MenuItem { icon: Icon, label: String, detail: String, on_click: Option<M> },
    /// Setting with a switch.
    Switch { label: String, checked: bool, on_toggle: Option<M> },
    /// Checkbox with its text.
    Checkbox { label: String, checked: bool, on_toggle: Option<M> },
    /// Slider between two numbers.
    Slider { label: String, value: f64, min: f64, max: f64, step: f64, unit: String, on_change: Option<fn(f64) -> M> },
    /// One choice from a list that opens.
    Select {
        label: String,
        options: Vec<String>,
        selected: Option<usize>,
        placeholder: String,
        on_select: Option<fn(usize) -> M>,
    },
    /// Date (`2026-12-25`) or time (`14:30`), picked with the phone's calendar or clock.
    DateField { label: String, value: String, placeholder: String, clock: bool, on_input: Option<fn(String) -> M> },
    /// Progress bar, from 0 to 1.
    Progress(f64),
    /// Content that opens and closes smoothly.
    Reveal { visible: bool, children: Vec<Widget<M>> },
    /// Row that scrolls sideways. Each component is `width` wide.
    Strip { width: u16, children: Vec<Widget<M>> },
    /// Large bar that opens a search.
    SearchBar { label: String, detail: String, on_click: Option<M> },
    /// Full-screen videos, browsed with a finger.
    Reels(Vec<Reel<M>>),
    /// Component fully described by its settings.
    Kind(&'static str),
    /// Component with one more setting.
    With { extra: Extra<M>, child: Box<Widget<M>> },
    /// Component that arrives with an animation.
    Animated { animation: Animation, child: Box<Widget<M>> },
}

/// A setting added to a component by `small`, `ratio`, `favorite`…
pub enum Extra<M> {
    Flag(&'static str),
    Number(&'static str, f64),
    Text(&'static str, String),
    Send(&'static str, M),
    Nodes(&'static str, Vec<Widget<M>>),
}

/// How a component arrives on screen, with `animate`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animation {
    /// Fades in.
    Fade,
    /// Rises while fading in.
    Rise,
    /// Grows while fading in.
    Zoom,
}

/// A question asked on top of the screen.
pub struct Dialog<M> {
    title: String,
    text: String,
    confirm: (String, M),
    cancel: (String, M),
}

/// A question with two answers. Going back counts as `cancel`.
pub fn dialog<M>(
    title: impl ToString,
    text: impl ToString,
    confirm: (&str, M),
    cancel: (&str, M),
) -> Dialog<M> {
    Dialog {
        title: title.to_string(),
        text: text.to_string(),
        confirm: (confirm.0.to_string(), confirm.1),
        cancel: (cancel.0.to_string(), cancel.1),
    }
}

/// A filter of `chips`.
pub struct Chip<M> {
    label: String,
    selected: bool,
    icon: Option<Icon>,
    on_click: M,
}

impl<M> Chip<M> {
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
}

pub fn chip<M>(label: impl ToString, selected: bool, on_click: M) -> Chip<M> {
    Chip { label: label.to_string(), selected, icon: None, on_click }
}

/// The button on the right of a screen's title.
pub struct Action<M> {
    icon: Icon,
    label: String,
    on_click: M,
}

/// A tab of the navigation bar, at the bottom of a screen.
pub struct Tab<M> {
    label: String,
    icon: Icon,
    selected: bool,
    badge: u32,
    on_click: M,
}

impl<M> Tab<M> {
    /// Small number shown on the icon. Zero: nothing.
    pub fn badge(mut self, count: u32) -> Self {
        self.badge = count;
        self
    }
}

pub fn tab<M>(label: impl ToString, icon: Icon, selected: bool, on_click: M) -> Tab<M> {
    Tab { label: label.to_string(), icon, selected, badge: 0, on_click }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Icon {
    Home,
    Search,
    Cart,
    Person,
    Settings,
    Favorite,
    FavoriteOutline,
    Bell,
    Receipt,
    Logout,
    Send,
    Chat,
    Add,
    Delete,
    Mic,
    Image,
    Camera,
    Video,
    Place,
    Close,
    /// A 24 by 24 SVG path. If it starts with `~`, it is drawn as an outline, like Lucide icons.
    Path(&'static str),
}

impl Icon {
    /// Material Icons paths (Google, Apache 2.0 license), on 24 × 24.
    fn path(self) -> &'static str {
        match self {
            Icon::Home => "M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z",
            Icon::Search => "M15.5 14h-.79l-.28-.27A6.47 6.47 0 0 0 16 9.5 6.5 6.5 0 1 0 9.5 16c1.61 0 3.09-.59 4.23-1.57l.27.28v.79l5 4.99L20.49 19zm-6 0a4.5 4.5 0 1 1 0-9 4.5 4.5 0 0 1 0 9z",
            Icon::Cart => "M7 18a2 2 0 1 0 0 4 2 2 0 0 0 0-4zM1 2v2h2l3.6 7.59-1.35 2.45C4.52 15.37 5.48 17 7 17h12v-2H7.42l1.1-2h7.45c.75 0 1.41-.41 1.75-1.03L21.7 4H5.21l-.94-2zm16 16a2 2 0 1 0 0 4 2 2 0 0 0 0-4z",
            Icon::Person => "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zm0 2c-2.67 0-8 1.34-8 4v2h16v-2c0-2.66-5.33-4-8-4z",
            Icon::Settings => "M19.14 12.94a7 7 0 0 0 0-1.88l2.03-1.58-1.92-3.32-2.39.96a7 7 0 0 0-1.62-.94L14.88 3.6h-3.84l-.36 2.58a7 7 0 0 0-1.62.94l-2.39-.96-1.92 3.32 2.03 1.58a7 7 0 0 0 0 1.88l-2.03 1.58 1.92 3.32 2.39-.96c.5.39 1.04.71 1.62.94l.36 2.58h3.84l.36-2.58a7 7 0 0 0 1.62-.94l2.39.96 1.92-3.32zM12 15.6a3.6 3.6 0 1 1 0-7.2 3.6 3.6 0 0 1 0 7.2z",
            Icon::Favorite => "M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54z",
            Icon::FavoriteOutline => "M16.5 3c-1.74 0-3.41.81-4.5 2.09C10.91 3.81 9.24 3 7.5 3 4.42 3 2 5.42 2 8.5c0 3.78 3.4 6.86 8.55 11.54L12 21.35l1.45-1.32C18.6 15.36 22 12.28 22 8.5 22 5.42 19.58 3 16.5 3zm-4.4 15.55l-.1.1-.1-.1C7.14 14.24 4 11.39 4 8.5 4 6.5 5.5 5 7.5 5c1.54 0 3.04.99 3.57 2.36h1.87C13.46 5.99 14.96 5 16.5 5c2 0 3.5 1.5 3.5 3.5 0 2.89-3.14 5.74-7.9 10.05z",
            Icon::Bell => "M12 22c1.1 0 2-.9 2-2h-4c0 1.1.89 2 2 2zm6-6v-5c0-3.07-1.64-5.64-4.5-6.32V4c0-.83-.67-1.5-1.5-1.5s-1.5.67-1.5 1.5v.68C7.63 5.36 6 7.92 6 11v5l-2 2v1h16v-1l-2-2z",
            Icon::Receipt => "M19 3H5c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2V5c0-1.1-.9-2-2-2zm-5 14H7v-2h7v2zm3-4H7v-2h10v2zm0-4H7V7h10v2z",
            Icon::Mic => "M12 14c1.66 0 2.99-1.34 2.99-3L15 5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3zm5.3-3c0 3-2.54 5.1-5.3 5.1S6.7 14 6.7 11H5c0 3.41 2.72 6.23 6 6.72V21h2v-3.28c3.28-.48 6-3.3 6-6.72h-1.7z",
            Icon::Image => "M21 19V5c0-1.1-.9-2-2-2H5c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2zM8.5 13.5l2.5 3.01L14.5 12l4.5 6H5l3.5-4.5z",
            Icon::Camera => "M9 2L7.17 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V6c0-1.1-.9-2-2-2h-3.17L15 2H9zm3 15c-2.76 0-5-2.24-5-5s2.24-5 5-5 5 2.24 5 5-2.24 5-5 5z",
            Icon::Video => "M17 10.5V7c0-.55-.45-1-1-1H4c-.55 0-1 .45-1 1v10c0 .55.45 1 1 1h12c.55 0 1-.45 1-1v-3.5l4 4v-11l-4 4z",
            Icon::Place => "M12 2C8.13 2 5 5.13 5 9c0 5.25 7 13 7 13s7-7.75 7-13c0-3.87-3.13-7-7-7zm0 9.5c-1.38 0-2.5-1.12-2.5-2.5s1.12-2.5 2.5-2.5 2.5 1.12 2.5 2.5-1.12 2.5-2.5 2.5z",
            Icon::Path(path) => path,
            Icon::Close => "M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z",
            Icon::Send => "M2.01 21L23 12 2.01 3 2 10l15 2-15 2z",
            Icon::Chat => "M20 2H4c-1.1 0-2 .9-2 2v18l4-4h14c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2z",
            Icon::Add => "M19 13h-6v6h-2v-6H5v-2h6V5h2v6h6z",
            Icon::Delete => "M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14z",
            Icon::Logout => "M17 7l-1.41 1.41L18.17 11H8v2h10.17l-2.58 2.58L17 17l5-5zM4 5h8V3H4c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h8v-2H4V5z",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    Body,
    Title,
    Display,
    Heading,
    Caption,
    Error,
}

pub fn column<M>(children: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Column(children.into())
}

pub fn row<M>(children: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Row(children.into())
}

pub fn text<M>(value: impl ToString) -> Widget<M> {
    Widget::Text { value: value.to_string(), style: Style::Body, center: false }
}

pub fn button<M>(label: impl ToString) -> Widget<M> {
    Widget::Button { label: label.to_string(), primary: false, on_click: None }
}

pub fn text_field<M>(label: impl ToString, value: impl ToString) -> Widget<M> {
    Widget::TextField {
        label: label.to_string(),
        value: value.to_string(),
        placeholder: String::new(),
        icon: None,
        multiline: false,
        password: false,
        on_input: None,
        on_submit: None,
    }
}

pub fn list<M>(items: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::List(items.into())
}

pub fn item<M>(title: impl ToString, checked: bool) -> Widget<M> {
    Widget::Item { title: title.to_string(), checked, on_toggle: None, on_click: None }
}

pub fn screen<M>(title: impl ToString, body: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Screen {
        title: title.to_string(),
        subtitle: String::new(),
        cover: None,
        on_back: None,
        action: None,
        body: body.into(),
        footer: Vec::new(),
        tabs: Vec::new(),
        dialog: None,
        stick: false,
    }
}

pub fn card<M>(children: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Card { children: children.into(), primary: false, on_click: None }
}

pub fn grid<M>(children: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Grid(children.into())
}

pub fn picture<M>(art: Art) -> Widget<M> {
    Widget::Picture { art, background: None, height: 120, size: None }
}

pub fn photo<M>(photo: &Photo) -> Widget<M> {
    photo_at(&photo.id)
}

/// A photo from the Internet (`https://…`).
pub fn photo_at<M>(url: impl Into<String>) -> Widget<M> {
    Widget::Photo { id: url.into(), height: 220, size: None, whole: false, on_click: None }
}

/// A sound: an Internet address, or the `id` of a `Media`. `seconds` can be zero if unknown.
pub fn audio<M>(src: impl Into<String>, seconds: u32) -> Widget<M> {
    Widget::Audio { src: src.into(), seconds }
}

/// A video: an Internet address, or the `id` of a `Media`.
pub fn video<M>(src: impl Into<String>) -> Widget<M> {
    Widget::Video { src: src.into(), height: 220 }
}

/// A map with a marker. Needs the Internet.
pub fn map<M>(latitude: f64, longitude: f64) -> Widget<M> {
    Widget::Map { latitude, longitude, height: 200, on_click: None }
}

pub fn chips<M>(items: impl Into<Vec<Chip<M>>>) -> Widget<M> {
    Widget::Chips(items.into())
}

pub fn stepper<M>(value: u32) -> Widget<M> {
    Widget::Stepper { value, on_less: None, on_more: None }
}

pub fn pair<M>(label: impl ToString, value: impl ToString) -> Widget<M> {
    Widget::Pair { label: label.to_string(), value: value.to_string(), strong: false }
}

pub fn divider<M>() -> Widget<M> {
    Widget::Divider
}

pub fn loading<M>() -> Widget<M> {
    Widget::Loading
}

pub fn tag<M>(label: impl ToString) -> Widget<M> {
    Widget::Tag(label.to_string())
}

/// `label` is for screen readers.
pub fn icon_button<M>(icon: Icon, label: impl ToString) -> Widget<M> {
    Widget::IconButton { icon, label: label.to_string(), primary: false, on_click: None }
}

pub fn bubble<M>(text: impl ToString, mine: bool) -> Widget<M> {
    Widget::Bubble { text: text.to_string(), children: Vec::new(), mine, at: None, status: 0 }
}

/// `at` counts the seconds since 1970 (Unix time).
pub fn time<M>(at: i64) -> Widget<M> {
    Widget::Time(at)
}

pub fn avatar<M>(name: &str) -> Widget<M> {
    let initials = name.split_whitespace().filter_map(|w| w.chars().next()).take(2);
    Widget::Avatar(initials.flat_map(char::to_uppercase).collect())
}

pub fn menu_item<M>(icon: Icon, label: impl ToString, detail: impl ToString) -> Widget<M> {
    Widget::MenuItem { icon, label: label.to_string(), detail: detail.to_string(), on_click: None }
}

pub fn switch<M>(label: impl ToString, checked: bool) -> Widget<M> {
    Widget::Switch { label: label.to_string(), checked, on_toggle: None }
}

/// The whole row can be tapped. For a task that also opens, use `item`.
pub fn checkbox<M>(label: impl ToString, checked: bool) -> Widget<M> {
    Widget::Checkbox { label: label.to_string(), checked, on_toggle: None }
}

/// Moves by 1, unless `step` says otherwise.
pub fn slider<M>(label: impl ToString, value: f64, range: std::ops::RangeInclusive<f64>) -> Widget<M> {
    let (min, max) = range.into_inner();
    Widget::Slider { label: label.to_string(), value, min, max, step: 1.0, unit: String::new(), on_change: None }
}

/// `selected` is the number of the choice, starting at 0.
pub fn select<M, T: ToString>(
    label: impl ToString,
    options: impl IntoIterator<Item = T>,
    selected: Option<usize>,
) -> Widget<M> {
    Widget::Select {
        label: label.to_string(),
        options: options.into_iter().map(|o| o.to_string()).collect(),
        selected,
        placeholder: "@choose".into(),
        on_select: None,
    }
}

/// `value` is written `2026-12-25`. Empty: nothing chosen yet.
pub fn date_field<M>(label: impl ToString, value: impl ToString) -> Widget<M> {
    let placeholder = "@date".into();
    Widget::DateField { label: label.to_string(), value: value.to_string(), placeholder, clock: false, on_input: None }
}

/// `value` is written `14:30`. Empty: nothing chosen yet.
pub fn time_field<M>(label: impl ToString, value: impl ToString) -> Widget<M> {
    let placeholder = "@time".into();
    Widget::DateField { label: label.to_string(), value: value.to_string(), placeholder, clock: true, on_input: None }
}

/// `done` goes from 0.0 to 1.0.
pub fn progress<M>(done: f64) -> Widget<M> {
    Widget::Progress(done)
}

/// Keep `reveal` in the view even when closed: that is what makes the animation possible.
pub fn reveal<M>(visible: bool, children: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Reveal { visible, children: children.into() }
}

/// Components one after another, wrapping to the next line when space runs out.
pub fn wrap<M>(children: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Kind("wrap").extra(Extra::Nodes("children", children.into()))
}

/// Large profile cover, edge to edge, with a round photo overlapping it.
/// Without a photo, the first letter of `name`.
pub fn banner<M>(cover: Option<&str>, photo: Option<&str>, name: impl ToString) -> Widget<M> {
    let banner = Widget::Kind("banner").extra(Extra::Text("name", name.to_string()));
    let banner = if let Some(c) = cover { banner.extra(Extra::Text("cover", c.into())) } else { banner };
    if let Some(p) = photo { banner.extra(Extra::Text("photo", p.into())) } else { banner }
}

/// Small overlapping round photos, then a text: "with Awa and 2 others".
/// Each person is given by their photo and name.
pub fn people<M>(people: impl IntoIterator<Item = (Option<String>, String)>, text: impl ToString) -> Widget<M> {
    let face = |(photo, name): (Option<String>, String)| {
        let face = Widget::Kind("face").extra(Extra::Text("name", name));
        if let Some(p) = photo { face.extra(Extra::Text("photo", p)) } else { face }
    };
    let faces = people.into_iter().take(3).map(face).collect();
    Widget::Kind("people").extra(Extra::Text("value", text.to_string())).extra(Extra::Nodes("children", faces))
}

/// The look of a day in `calendar`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayLook {
    /// Highlighted: the day is free.
    Free,
    /// Normal.
    Plain,
    /// Crossed out: it cannot be chosen.
    Closed,
    /// Greyed out, like a past day.
    Past,
    Selected,
}

/// A month as a grid. `offset` is the number of empty cells before the 1st: 0 if the month starts on a Monday.
/// A day without a message cannot be tapped.
pub fn calendar<M>(title: impl ToString, offset: u8, days: impl IntoIterator<Item = (DayLook, Option<M>)>) -> Widget<M> {
    let day = |(look, msg): (DayLook, Option<M>)| {
        let name = match look {
            DayLook::Free => "free",
            DayLook::Plain => "plain",
            DayLook::Closed => "closed",
            DayLook::Past => "past",
            DayLook::Selected => "selected",
        };
        let day = Widget::Kind("day").extra(Extra::Text("look", name.into()));
        if let Some(msg) = msg { day.extra(Extra::Send("click", msg)) } else { day }
    };
    Widget::Kind("calendar")
        .extra(Extra::Text("title", title.to_string()))
        .extra(Extra::Number("offset", offset.into()))
        .extra(Extra::Nodes("children", days.into_iter().map(day).collect()))
}

/// A curve, from oldest to newest. `from` and `to` are written at both ends.
pub fn curve<M>(values: impl IntoIterator<Item = f64>, from: impl ToString, to: impl ToString) -> Widget<M> {
    let values: Vec<String> = values.into_iter().map(|v| if v.is_finite() { v } else { 0.0 }.to_string()).collect();
    Widget::Kind("curve")
        .extra(Extra::Text("values", values.join(" ")))
        .extra(Extra::Text("from", from.to_string()))
        .extra(Extra::Text("to", to.to_string()))
}

/// A story, on the whole screen: number `index` in a series of `count`. Alone in a screen.
/// Tapping the right or the left sends `next` or `previous`. The bar at the top fills up in `seconds`.
pub struct StoryPage<M> {
    pub count: usize,
    pub index: usize,
    pub seconds: f64,
    pub photo: Option<String>,
    pub video: Option<String>,
    pub text: String,
    /// The background, when there is only text.
    pub background: Color,
    pub next: M,
    pub previous: M,
    pub top: Vec<Widget<M>>,
    pub bottom: Vec<Widget<M>>,
}

pub fn story<M>(s: StoryPage<M>) -> Widget<M> {
    let story = Widget::Kind("story")
        .extra(Extra::Number("count", s.count as f64))
        .extra(Extra::Number("index", s.index as f64))
        .extra(Extra::Number("seconds", s.seconds))
        .extra(Extra::Text("text", s.text))
        .extra(Extra::Text("background", s.background.hex()))
        .extra(Extra::Send("next", s.next))
        .extra(Extra::Send("previous", s.previous))
        .extra(Extra::Nodes("top", s.top))
        .extra(Extra::Nodes("bottom", s.bottom));
    let story = if let Some(p) = s.photo { story.extra(Extra::Text("photo", p)) } else { story };
    if let Some(v) = s.video { story.extra(Extra::Text("video", v)) } else { story }
}

/// The page of a voice call, on the whole screen. Alone in a screen.
/// `waiting` draws waves around the face while the phone rings.
/// With `on_back` on the screen, a button leaves the page without hanging up.
pub fn call_page<M>(photo: Option<String>, name: impl ToString, status: impl ToString, waiting: bool, buttons: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    let page = Widget::Kind("call_page")
        .extra(Extra::Text("name", name.to_string()))
        .extra(Extra::Text("status", status.to_string()))
        .extra(Extra::Nodes("buttons", buttons.into()));
    let page = if waiting { page.extra(Extra::Flag("waiting")) } else { page };
    if let Some(p) = photo { page.extra(Extra::Text("photo", p)) } else { page }
}

/// A round button of `call_page`, with its name below. `color` fills it, as for hanging up;
/// `on` shows that a setting is active.
pub fn call_button<M>(icon: Icon, label: impl ToString, color: Option<Color>, on: bool, on_click: M) -> Widget<M> {
    let button = Widget::Kind("call_button")
        .extra(Extra::Text("icon", icon.path().into()))
        .extra(Extra::Text("label", label.to_string()))
        .extra(Extra::Send("click", on_click));
    let button = if on { button.extra(Extra::Flag("on")) } else { button };
    if let Some(c) = color { button.extra(Extra::Text("tint", c.hex())) } else { button }
}

/// A point of `pin_map`.
pub struct Pin<M> {
    latitude: f64,
    longitude: f64,
    label: String,
    selected: bool,
    on_click: M,
}

/// A point on the map, with a name. `selected` highlights it.
pub fn pin<M>(latitude: f64, longitude: f64, label: impl ToString, selected: bool, msg: M) -> Pin<M> {
    Pin { latitude, longitude, label: label.to_string(), selected, on_click: msg }
}

/// A map moved and zoomed with the fingers, with several points.
/// It opens wide enough to show them all. Needs the Internet.
pub fn pin_map<M>(pins: impl Into<Vec<Pin<M>>>) -> Widget<M> {
    Widget::PinMap { pins: pins.into(), height: 420, on_pick: None }
}

/// The current time, in seconds since 1970, as `time` and `bubble` expect it.
pub fn now() -> i64 {
    #[cfg(target_arch = "wasm32")]
    return CLOCK.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(not(target_arch = "wasm32"))]
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

/// In a browser, the page gives the time.
#[doc(hidden)]
pub static CLOCK: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

/// A video of `reels`.
pub struct Reel<M> {
    src: String,
    children: Vec<Widget<M>>,
    actions: Vec<(Action<M>, bool)>,
    double: Option<M>,
}

impl<M> Reel<M> {
    /// What is written at the bottom of the video: the author, the description.
    pub fn with(mut self, children: impl Into<Vec<Widget<M>>>) -> Self {
        self.children = children.into();
        self
    }

    /// Sends `msg` when the video is tapped twice in a row.
    pub fn on_double(mut self, msg: M) -> Self {
        self.double = Some(msg);
        self
    }

    /// A button on the right. `active` colours it, for a heart already tapped for example.
    pub fn action(mut self, icon: Icon, label: impl ToString, active: bool, msg: M) -> Self {
        self.actions.push((Action { icon, label: label.to_string(), on_click: msg }, active));
        self
    }
}

pub fn reel<M>(src: impl Into<String>) -> Reel<M> {
    Reel { src: src.into(), children: Vec::new(), actions: Vec::new(), double: None }
}

/// Full-screen videos. Use it alone in a screen, under tabs if you like.
pub fn reels<M>(items: impl Into<Vec<Reel<M>>>) -> Widget<M> {
    Widget::Reels(items.into())
}

/// Row that scrolls sideways, like film posters. `width` is the width of each component.
pub fn strip<M>(width: u16, children: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Strip { width, children: children.into() }
}

/// Large search bar: a tap opens your search page.
pub fn search_bar<M>(label: impl ToString, detail: impl ToString) -> Widget<M> {
    Widget::SearchBar { label: label.to_string(), detail: detail.to_string(), on_click: None }
}

/// These settings come last, like `animate`.
impl<M> Widget<M> {
    fn extra(self, extra: Extra<M>) -> Self {
        Widget::With { extra, child: Box::new(self) }
    }

    /// Button as wide as its text, in a row or a header.
    pub fn small(self) -> Self {
        self.extra(Extra::Flag("small"))
    }

    /// Button without background or border.
    pub fn plain(self) -> Self {
        self.extra(Extra::Flag("plain"))
    }

    /// Dark button, in the text colour.
    pub fn solid(self) -> Self {
        self.extra(Extra::Flag("solid"))
    }

    /// Round photo. Use it with `size`.
    pub fn round(self) -> Self {
        self.extra(Extra::Flag("round"))
    }

    /// Text on a single line, cut with "…".
    pub fn one_line(self) -> Self {
        self.extra(Extra::Flag("one_line"))
    }

    /// Text cut with "…" after this number of lines.
    pub fn max_lines(self, lines: u8) -> Self {
        self.extra(Extra::Number("max_lines", lines.into()))
    }

    /// Text followed by a badge, for a verified account.
    pub fn verified(self, on: bool) -> Self {
        if on { self.extra(Extra::Flag("verified")) } else { self }
    }

    /// Several coloured badges after a name, when there are different kinds of verified accounts.
    pub fn badges(self, colors: impl IntoIterator<Item = Color>) -> Self {
        let colors: Vec<String> = colors.into_iter().map(Color::hex).collect();
        if colors.is_empty() { self } else { self.extra(Extra::Text("badges", colors.join(","))) }
    }

    /// The colour of a text, an icon or a tag.
    pub fn tint(self, color: Color) -> Self {
        self.extra(Extra::Text("tint", color.hex()))
    }

    /// Text or icon in the theme's accent colour, in light and dark mode.
    pub fn accent(self) -> Self {
        self.extra(Extra::Flag("accent"))
    }

    /// `card` chosen among several: border and background in the accent colour.
    pub fn chosen(self) -> Self {
        self.extra(Extra::Flag("chosen"))
    }

    /// What a missing photo shows: the first letter of this name.
    pub fn fallback(self, name: impl ToString) -> Self {
        self.extra(Extra::Text("fallback", name.to_string()))
    }

    /// A title and a detail written at the bottom of a photo.
    pub fn overlay(self, title: impl ToString, detail: impl ToString) -> Self {
        self.extra(Extra::Text("over", title.to_string())).extra(Extra::Text("over_detail", detail.to_string()))
    }

    /// A small "+" at the corner of a round photo, to add one.
    pub fn with_plus(self) -> Self {
        self.extra(Extra::Flag("plus"))
    }

    /// A small picture placed in the middle of a `picture`, on a white background.
    pub fn stamp(self, src: impl Into<String>) -> Self {
        self.extra(Extra::Text("stamp", src.into()))
    }

    /// The message a `bubble` replies to: its author and its beginning.
    pub fn quote(self, name: impl ToString, text: impl ToString) -> Self {
        self.extra(Extra::Text("quote_name", name.to_string())).extra(Extra::Text("quote", text.to_string()))
    }

    /// In a group, who wrote this `bubble`. The name shows on the first of a series,
    /// the photo beside the last one.
    pub fn from(self, name: impl ToString, photo: Option<&str>, first: bool, last: bool) -> Self {
        let bubble = self.extra(Extra::Text("sender", name.to_string()));
        let bubble = if first { bubble } else { bubble.extra(Extra::Flag("sender_hidden")) };
        let bubble = bubble.extra(Extra::Text("sender_photo", photo.unwrap_or_default().to_string()));
        if last { bubble.extra(Extra::Flag("sender_last")) } else { bubble }
    }

    /// A note before the time of a `bubble`, such as "edited".
    pub fn note(self, text: impl ToString) -> Self {
        self.extra(Extra::Text("note", text.to_string()))
    }

    /// `bubble` outlined in the accent colour: it contains the searched word.
    pub fn highlight(self, on: bool) -> Self {
        if on { self.extra(Extra::Flag("highlight")) } else { self }
    }

    /// `bubble` with pale italic text, for a deleted message.
    pub fn faded(self) -> Self {
        self.extra(Extra::Flag("faded"))
    }

    /// In a row, keeps the width of its content instead of filling the space.
    pub fn fit(self) -> Self {
        self.extra(Extra::Flag("fit"))
    }

    /// Number of columns of a `grid`.
    pub fn columns(self, count: u8) -> Self {
        self.extra(Extra::Number("columns", count.into()))
    }

    /// `grid` with images almost touching, like a gallery.
    pub fn tight(self) -> Self {
        self.extra(Extra::Flag("tight"))
    }

    /// The arrows of a `calendar`. Without a message, the arrow is off.
    pub fn arrows(self, previous: Option<M>, next: Option<M>) -> Self {
        let calendar = if let Some(p) = previous { self.extra(Extra::Send("previous", p)) } else { self };
        if let Some(n) = next { calendar.extra(Extra::Send("next", n)) } else { calendar }
    }

    /// `bubble` or photo: sends `msg` when it is pressed and held.
    pub fn on_long(self, msg: M) -> Self {
        self.extra(Extra::Send("long", msg))
    }

    /// Text in small spaced capitals, above a title.
    pub fn eyebrow(self) -> Self {
        self.extra(Extra::Flag("eyebrow"))
    }

    /// `row` whose components align at the top, like a comment beside its photo.
    pub fn top(self) -> Self {
        self.extra(Extra::Flag("top"))
    }

    /// Round photo inside a coloured ring, like a story not seen yet.
    pub fn ring(self, on: bool) -> Self {
        if on { self.extra(Extra::Flag("ring")) } else { self }
    }

    /// Photo or video: sends `msg` when it is tapped twice in a row.
    pub fn on_double(self, msg: M) -> Self {
        self.extra(Extra::Send("double", msg))
    }

    /// `loading`: sends `msg` when it appears on screen, to load more of a list.
    pub fn on_seen(self, msg: M) -> Self {
        self.extra(Extra::Send("seen", msg))
    }

    /// Screen: sends `msg` when the page is pulled down, to refresh it.
    pub fn on_refresh(self, msg: M) -> Self {
        self.extra(Extra::Send("refresh", msg))
    }

    /// Short message that floats at the bottom of the screen. Remove it with `ctx.after`.
    pub fn notice(self, text: impl ToString) -> Self {
        self.extra(Extra::Text("notice", text.to_string()))
    }

    /// A thin bar under the title of a screen that stays in place, such as « Call in progress ».
    /// Touching it sends `msg`.
    pub fn ribbon(self, icon: Icon, text: impl ToString, msg: M) -> Self {
        self.extra(Extra::Text("ribbon", text.to_string()))
            .extra(Extra::Text("ribbon_icon", icon.path().into()))
            .extra(Extra::Send("ribbon_click", msg))
    }

    /// Shape of a photo, width then height: `ratio(4.0, 5.0)` for a poster.
    pub fn ratio(self, width: f64, height: f64) -> Self {
        self.extra(Extra::Number("ratio", width / height))
    }

    /// Small label placed on a photo.
    pub fn label(self, text: impl ToString) -> Self {
        self.extra(Extra::Text("badge", text.to_string()))
    }

    /// Heart placed on a photo.
    pub fn favorite(self, on: bool, msg: M) -> Self {
        let heart = self.extra(Extra::Send("heart", msg));
        if on { heart.extra(Extra::Flag("loved")) } else { heart }
    }

    /// Card whose photos and videos touch the edges, like a post.
    pub fn flush(self) -> Self {
        self.extra(Extra::Flag("flush"))
    }

    /// Card without background or frame: it can still be tapped, and lies flat on the page.
    pub fn flat(self) -> Self {
        self.extra(Extra::Flag("flat"))
    }

    /// `chips` as tabs, with a line under the selected one. Placed first in a screen, they stay at the top.
    pub fn lines(self) -> Self {
        self.extra(Extra::Flag("lines"))
    }

    /// `chips` that also change with a left or right swipe on the page. One per screen.
    /// Scrolling rows, maps and image pagers keep their own gesture.
    pub fn swipe(self) -> Self {
        self.extra(Extra::Flag("swipe"))
    }

    /// `strip` whose components each take the full width, with a "1/3" counter.
    pub fn paged(self) -> Self {
        self.extra(Extra::Flag("paged"))
    }

    /// Video that starts by itself, without sound.
    pub fn quiet(self) -> Self {
        self.extra(Extra::Flag("quiet"))
    }

    /// Text written beside an `icon_button`, such as a number of likes.
    pub fn count(self, text: impl ToString) -> Self {
        self.extra(Extra::Text("count", text.to_string()))
    }

    /// A dot with a number, in the colour of the buttons, on an `icon_button`. Zero: nothing.
    pub fn dot(self, count: u64) -> Self {
        if count == 0 { self } else { self.extra(Extra::Text("dot", count.to_string())) }
    }

    /// Colours an `icon_button`, for a heart already tapped for example.
    pub fn active(self, on: bool) -> Self {
        if on { self.extra(Extra::Flag("active")) } else { self }
    }

    /// Round button that floats at the bottom right of a screen.
    pub fn floating(self, icon: Icon, label: impl ToString, msg: M) -> Self {
        self.extra(Extra::Nodes("floating", vec![icon_button(icon, label).primary().on_click(msg)]))
    }

    /// Panel that slides up from the bottom. `close` is sent when the user taps outside.
    pub fn sheet(self, children: impl Into<Vec<Widget<M>>>, close: M) -> Self {
        self.extra(Extra::Nodes("sheet", children.into())).extra(Extra::Send("sheet_close", close))
    }

    /// On a screen of `reels`: hides the title and the tabs above the videos.
    /// Only the back button stays, over the video. A `swipe` still changes tabs.
    pub fn bare(self) -> Self {
        self.extra(Extra::Flag("bare"))
    }

    /// Replaces the title of a screen with a row of components: a logo and buttons, for example.
    pub fn header(self, children: impl Into<Vec<Widget<M>>>) -> Self {
        self.extra(Extra::Nodes("header", children.into()))
    }
}

impl<M> Widget<M> {
    /// The component itself, under its settings: the order of the methods does not matter.
    fn inner(&mut self) -> &mut Self {
        match self {
            Widget::With { child, .. } | Widget::Animated { child, .. } => child.inner(),
            widget => widget,
        }
    }

    /// Makes this component arrive with an animation.
    pub fn animate(self, animation: Animation) -> Self {
        Widget::Animated { animation, child: Box::new(self) }
    }

    /// Gap between two values of a slider.
    pub fn step(mut self, new: f64) -> Self {
        if let Widget::Slider { step, .. } = self.inner() {
            *step = new;
        }
        self
    }

    /// Unit shown after the value of a slider.
    pub fn unit(mut self, new: impl ToString) -> Self {
        if let Widget::Slider { unit, .. } = self.inner() {
            *unit = new.to_string();
        }
        self
    }

    /// Receives the new value of a slider.
    pub fn on_change(mut self, make: fn(f64) -> M) -> Self {
        if let Widget::Slider { on_change, .. } = self.inner() {
            *on_change = Some(make);
        }
        self
    }

    /// Receives the number of the choice in a `select`.
    pub fn on_select(mut self, make: fn(usize) -> M) -> Self {
        if let Widget::Select { on_select, .. } = self.inner() {
            *on_select = Some(make);
        }
        self
    }

    /// Changes the style of a text (no effect on other components).
    pub fn style(mut self, new: Style) -> Self {
        if let Widget::Text { style, .. } = self.inner() {
            *style = new;
        }
        self
    }

    /// Centres a text.
    pub fn center(mut self) -> Self {
        if let Widget::Text { center, .. } = self.inner() {
            *center = true;
        }
        self
    }

    /// Hides what is typed in a text field.
    pub fn password(mut self) -> Self {
        if let Widget::TextField { password, .. } = self.inner() {
            *password = true;
        }
        self
    }

    /// Text shown in an empty field.
    pub fn placeholder(mut self, text: impl ToString) -> Self {
        if let Widget::TextField { placeholder, .. }
        | Widget::Select { placeholder, .. }
        | Widget::DateField { placeholder, .. } = self.inner()
        {
            *placeholder = text.to_string();
        }
        self
    }

    /// Icon at the start of a text field, a button, a text or a tag.
    pub fn icon(mut self, new: Icon) -> Self {
        if let Widget::TextField { icon, .. } = self.inner() {
            *icon = Some(new);
            return self;
        }
        self.extra(Extra::Text("icon", new.path().into()))
    }

    /// Background of an illustration.
    pub fn background(mut self, color: Color) -> Self {
        if let Widget::Picture { background, .. } = self.inner() {
            *background = Some(color);
        }
        self
    }

    /// Height of an illustration that takes the full width.
    pub fn height(mut self, new: u16) -> Self {
        if let Widget::Picture { height, .. }
        | Widget::Photo { height, .. }
        | Widget::Video { height, .. }
        | Widget::Map { height, .. }
        | Widget::PinMap { height, .. } = self.inner()
        {
            *height = new;
        }
        self
    }

    /// Square illustration of a fixed size, for example in a row.
    pub fn size(mut self, new: u16) -> Self {
        if let Widget::Picture { size, .. } | Widget::Photo { size, .. } = self.inner() {
            *size = Some(new);
        }
        self
    }

    /// A tap on an empty place of `pin_map` gives its latitude and longitude, to choose an address.
    pub fn on_pick(mut self, make: fn(f64, f64) -> M) -> Self {
        if let Widget::PinMap { on_pick, .. } = self.inner() {
            *on_pick = Some(make);
        }
        self
    }

    pub fn on_less(mut self, msg: M) -> Self {
        if let Widget::Stepper { on_less, .. } = self.inner() {
            *on_less = Some(msg);
        }
        self
    }

    pub fn on_more(mut self, msg: M) -> Self {
        if let Widget::Stepper { on_more, .. } = self.inner() {
            *on_more = Some(msg);
        }
        self
    }

    /// Makes a `pair` row bold.
    pub fn strong(mut self) -> Self {
        if let Widget::Pair { strong, .. } = self.inner() {
            *strong = true;
        }
        self
    }

    /// Sentence under the title of a screen.
    pub fn subtitle(mut self, text: impl ToString) -> Self {
        if let Widget::Screen { subtitle, .. } = self.inner() {
            *subtitle = text.to_string();
        }
        self
    }

    /// Large illustrated cover instead of the title bar.
    pub fn cover(mut self, art: Art) -> Self {
        if let Widget::Screen { cover, .. } = self.inner() {
            *cover = Some(art);
        }
        self
    }

    /// Button on the right of a screen's title. `label` is for screen readers.
    pub fn action(mut self, icon: Icon, label: impl ToString, msg: M) -> Self {
        if let Widget::Screen { action, .. } = self.inner() {
            *action = Some(Action { icon, label: label.to_string(), on_click: msg });
        }
        self
    }

    /// Area that stays visible at the bottom of a screen.
    pub fn footer(mut self, new: impl Into<Vec<Widget<M>>>) -> Self {
        if let Widget::Screen { footer, .. } = self.inner() {
            *footer = new.into();
        }
        self
    }

    /// Time of a message (seconds since 1970).
    pub fn at(mut self, time: i64) -> Self {
        if let Widget::Bubble { at, .. } = self.inner() {
            *at = Some(time);
        }
        self
    }

    /// Adds a photo, a sound or anything else to a message.
    pub fn with(mut self, new: impl Into<Vec<Widget<M>>>) -> Self {
        if let Widget::Bubble { children, .. } = self.inner() {
            *children = new.into();
        }
        self
    }

    /// Ticks of a message: 1 sent, 2 received, 3 read.
    pub fn status(mut self, new: u8) -> Self {
        if let Widget::Bubble { status, .. } = self.inner() {
            *status = new;
        }
        self
    }

    /// Shows the whole photo, without cropping it.
    pub fn whole(mut self) -> Self {
        if let Widget::Photo { whole, .. } = self.inner() {
            *whole = true;
        }
        self
    }

    /// The screen opens at the bottom and follows new items, like a conversation.
    pub fn stick_to_bottom(mut self) -> Self {
        if let Widget::Screen { stick, .. } = self.inner() {
            *stick = true;
        }
        self
    }

    /// Asks a question on top of the screen.
    pub fn dialog(mut self, new: Dialog<M>) -> Self {
        if let Widget::Screen { dialog, .. } = self.inner() {
            *dialog = Some(new);
        }
        self
    }

    /// Navigation bar at the bottom of a screen.
    pub fn tabs(mut self, new: impl Into<Vec<Tab<M>>>) -> Self {
        if let Widget::Screen { tabs, .. } = self.inner() {
            *tabs = new.into();
        }
        self
    }

    /// Highlights a button or a card.
    pub fn primary(mut self) -> Self {
        if let Widget::Button { primary, .. } | Widget::Card { primary, .. }
        | Widget::IconButton { primary, .. } = self.inner()
        {
            *primary = true;
        }
        self
    }

    /// Message sent on tap, for a button, a card or a list row.
    /// A button without a message is disabled.
    pub fn on_click(mut self, msg: M) -> Self {
        if let Widget::Button { on_click, .. } | Widget::Item { on_click, .. }
        | Widget::Card { on_click, .. }
        | Widget::MenuItem { on_click, .. }
        | Widget::Photo { on_click, .. }
        | Widget::Map { on_click, .. }
        | Widget::SearchBar { on_click, .. }
        | Widget::IconButton { on_click, .. } = self.inner() {
            *on_click = Some(msg);
            return self;
        }
        self.extra(Extra::Send("click", msg))
    }

    /// Message sent when a checkbox or a switch is tapped.
    pub fn on_toggle(mut self, msg: M) -> Self {
        if let Widget::Item { on_toggle, .. }
        | Widget::Switch { on_toggle, .. }
        | Widget::Checkbox { on_toggle, .. } = self.inner()
        {
            *on_toggle = Some(msg);
        }
        self
    }

    /// Makes a message from the typed text or the chosen date, for example `Msg::Write`.
    pub fn on_input(mut self, make: fn(String) -> M) -> Self {
        if let Widget::TextField { on_input, .. } | Widget::DateField { on_input, .. } = self.inner() {
            *on_input = Some(make);
        }
        self
    }

    /// Message sent with the Enter key of the keyboard.
    pub fn on_submit(mut self, msg: M) -> Self {
        if let Widget::TextField { on_submit, .. } = self.inner() {
            *on_submit = Some(msg);
        }
        self
    }

    /// Text field with several lines.
    pub fn multiline(mut self) -> Self {
        if let Widget::TextField { multiline, .. } = self.inner() {
            *multiline = true;
        }
        self
    }

    /// Shows the back button of a screen.
    pub fn on_back(mut self, msg: M) -> Self {
        if let Widget::Screen { on_back, .. } = self.inner() {
            *on_back = Some(msg);
        }
        self
    }
}

enum Handler<M> {
    Send(M),
    Input(fn(String) -> M),
    Number(fn(f64) -> M),
    Index(fn(usize) -> M),
    Place(fn(f64, f64) -> M),
}

/// Runs an app and talks to the renderer in JSON.
pub struct Runtime<A: App> {
    app: A,
    handlers: Vec<Handler<A::Msg>>,
    json: String,
    input: Vec<u8>,
    saved: String,
    ctx: Ctx<A::Msg>,
    requests: String,
    waiting: HashMap<u32, Reply<A::Msg>>,
    /// The name of each open connection, by request number.
    connections: HashMap<u32, String>,
    next_request: u32,
}

impl<A: App> Default for Runtime<A> {
    fn default() -> Self {
        let mut rt = Runtime { app: A::default(), handlers: Vec::new(), json: String::new(), input: Vec::new(),
            saved: String::new(),
            ctx: Ctx::default(),
            requests: String::new(),
            waiting: HashMap::new(),
            connections: HashMap::new(),
            next_request: 0,
        };
        rt.render();
        rt
    }
}

impl<A: App> Runtime<A> {
    /// The current screen, in JSON.
    pub fn json(&self) -> &str {
        &self.json
    }

    /// The data to store. Empty: nothing to keep.
    pub fn saved(&self) -> &str {
        &self.saved
    }

    /// The renderer gives back the stored data, written in `input_buffer`.
    pub fn load(&mut self) {
        let saved = String::from_utf8_lossy(&self.input).into_owned();
        self.app.load(&saved);
        self.render();
    }

    /// The renderer reports a tap. An unknown identifier is ignored.
    pub fn click(&mut self, id: usize) {
        if let Some(Handler::Send(msg)) = self.handlers.get(id) {
            let msg = msg.clone();
            self.update(msg);
        }
    }

    /// Prepares the space where the renderer writes the typed text, in UTF-8.
    pub fn input_buffer(&mut self, len: usize) -> &mut [u8] {
        self.input.clear();
        self.input.resize(len, 0);
        &mut self.input
    }

    /// The renderer says the typed text is ready.
    pub fn input(&mut self, id: usize) {
        let text = String::from_utf8_lossy(&self.input).into_owned();
        let msg = match self.handlers.get(id) {
            Some(Handler::Input(make)) => Some(make(text)),
            Some(Handler::Number(make)) => text.parse().ok().map(make),
            Some(Handler::Index(make)) => text.parse().ok().map(make),
            Some(Handler::Place(make)) => text.split_once(',').and_then(|(a, b)| Some(make(a.parse().ok()?, b.parse().ok()?))),
            _ => None,
        };
        if let Some(msg) = msg {
            self.update(msg);
        }
    }

    /// The renderer is ready: the app can make its first requests.
    pub fn start(&mut self) {
        self.app.start(&mut self.ctx);
        self.render();
    }

    /// Where the user is, to keep in case the phone closes the app.
    pub fn place(&self) -> String {
        self.app.place().unwrap_or_default()
    }

    /// The phone had closed the app: `input_buffer` holds what `place` gave.
    pub fn restore(&mut self) {
        let place = String::from_utf8_lossy(&self.input).into_owned();
        self.app.restore(&place, &mut self.ctx);
        self.render();
    }

    /// A file asked for before the phone closed the app, described in `input_buffer`.
    pub fn picked(&mut self) {
        let Some(file) = Picked::read(&self.input) else { return };
        if let Some(msg) = self.app.picked(file) {
            self.update(msg);
        }
    }

    /// Someone opened a link of the app, written in `input_buffer`.
    pub fn link(&mut self) {
        let url = String::from_utf8_lossy(&self.input).into_owned();
        if let Some(msg) = self.app.link(&url) {
            self.update(msg);
        }
    }

    /// The renderer says the app is hidden or back.
    pub fn visible(&mut self, visible: bool) {
        self.app.visible(visible, &mut self.ctx);
        self.render();
    }

    /// Prepares the new requests, in JSON. Each one is given only once.
    pub fn take_requests(&mut self) {
        self.requests.clear();
        self.requests.push('[');
        for (i, (call, reply)) in self.ctx.calls.drain(..).enumerate() {
            if i > 0 {
                self.requests.push(',');
            }
            if let Call::Device(Device::Connect { name, .. }) = &call {
                self.connections.insert(self.next_request, name.clone());
            }
            if let Call::Device(Device::Call { .. }) = &call {
                self.connections.insert(self.next_request, CALL.to_string());
            }
            self.requests.push_str(&match call {
                Call::Http(request) => request.to_json(self.next_request),
                Call::Device(device) => device.to_json(self.next_request),
            });
            if let Some(reply) = reply {
                self.waiting.insert(self.next_request, reply);
            }
            self.next_request = self.next_request.wrapping_add(1);
        }
        self.requests.push(']');
    }

    pub fn requests(&self) -> &str {
        &self.requests
    }

    /// The renderer gives an answer, whose body is in `input_buffer`.
    /// Status 0 means the server could not be reached.
    pub fn response(&mut self, id: u32, status: u16) {
        if let Some(reply) = self.waiting.remove(&id) {
            let body = String::from_utf8_lossy(&self.input).into_owned();
            self.update(reply(Response { status, body }));
            return;
        }
        // Seule la dernière connexion de chaque nom compte : les anciennes se taisent.
        let Some(name) = self.connections.get(&id).cloned() else { return };
        let latest = self.connections.iter().filter(|(_, n)| **n == name).map(|(i, _)| *i).max();
        if latest != Some(id) {
            self.connections.remove(&id);
            return;
        }
        let body = String::from_utf8_lossy(&self.input).into_owned();
        let event = live::Event::from(Response { status, body });
        if event == live::Event::Closed {
            self.connections.remove(&id);
        }
        if let Some(listener) = self.ctx.listeners.get(&name).cloned() {
            self.update(listener(event));
        }
    }

    fn update(&mut self, msg: A::Msg) {
        self.app.update(msg, &mut self.ctx);
        self.render();
    }

    fn render(&mut self) {
        self.handlers.clear();
        self.json.clear();
        self.json.push_str("{\"theme\":");
        write_theme(&self.app.theme(), &self.app.look(), &mut self.json);
        self.json.push_str(",\"root\":");
        write_widget(self.app.view(), &mut self.json, &mut self.handlers);
        self.json.push('}');
        self.saved = self.app.save().unwrap_or_default();
    }
}

impl<M> Widget<M> {
    /// What the renderer receives, handy in the tests of an app: `app.view().to_json().contains("Hello")`.
    pub fn to_json(self) -> String {
        let mut json = String::new();
        write_widget(self, &mut json, &mut Vec::new());
        json
    }
}

/// The value of a slider, with as many decimals as its step.
fn slider_text(value: f64, step: f64, unit: &str) -> String {
    let decimals = (0..4).find(|d| (step * 10f64.powi(*d)).fract().abs() < 1e-6).unwrap_or(4) as usize;
    let space = if unit.is_empty() { "" } else { " " };
    format!("{value:.decimals$}{space}{unit}")
}

fn write_number(key: &str, value: f64, out: &mut String) {
    write_key(key, out);
    // Le JSON ne connaît ni l'infini ni NaN.
    out.push_str(&if value.is_finite() { value } else { 0.0 }.to_string());
}

fn write_widget<M>(widget: Widget<M>, out: &mut String, handlers: &mut Vec<Handler<M>>) {
    if let Widget::With { extra, child } = widget {
        write_widget(*child, out, handlers);
        out.pop();
        match extra {
            Extra::Flag(key) => write_bool(key, true, out),
            Extra::Number(key, value) => write_number(key, value, out),
            Extra::Text(key, value) => write_text(key, &value, out),
            Extra::Send(key, msg) => write_handler(key, Some(Handler::Send(msg)), out, handlers),
            Extra::Nodes(key, nodes) => write_nodes(key, nodes, out, handlers),
        }
        out.push('}');
        return;
    }
    if let Widget::Animated { animation, child } = widget {
        write_widget(*child, out, handlers);
        out.pop();
        let name = match animation {
            Animation::Fade => "fade",
            Animation::Rise => "rise",
            Animation::Zoom => "zoom",
        };
        write_text("enter", name, out);
        out.push('}');
        return;
    }
    out.push('{');
    match widget {
        Widget::Column(children) => {
            write_type("column", out);
            write_children(children, out, handlers);
        }
        Widget::Row(children) => {
            write_type("row", out);
            write_children(children, out, handlers);
        }
        Widget::List(children) => {
            write_type("list", out);
            write_children(children, out, handlers);
        }
        Widget::Text { value, style, center } => {
            write_type("text", out);
            let style = match style {
                Style::Body => "body",
                Style::Title => "title",
                Style::Display => "display",
                Style::Heading => "heading",
                Style::Caption => "caption",
                Style::Error => "error",
            };
            write_text("style", style, out);
            write_text("value", &value, out);
            write_bool("center", center, out);
        }
        Widget::Button { label, primary, on_click } => {
            write_type("button", out);
            write_text("label", &label, out);
            write_bool("primary", primary, out);
            write_handler("click", on_click.map(Handler::Send), out, handlers);
        }
        Widget::TextField { label, value, placeholder, icon, multiline, password, on_input, on_submit } => {
            write_type("text_field", out);
            write_text("label", &label, out);
            write_text("value", &value, out);
            write_text("placeholder", &placeholder, out);
            write_text("icon", icon.map_or("", Icon::path), out);
            write_bool("multiline", multiline, out);
            write_bool("password", password, out);
            write_handler("input", on_input.map(Handler::Input), out, handlers);
            write_handler("submit", on_submit.map(Handler::Send), out, handlers);
        }
        Widget::Item { title, checked, on_toggle, on_click } => {
            write_type("item", out);
            write_text("title", &title, out);
            write_bool("checked", checked, out);
            write_handler("toggle", on_toggle.map(Handler::Send), out, handlers);
            write_handler("click", on_click.map(Handler::Send), out, handlers);
        }
        Widget::Screen { title, subtitle, cover, on_back, action, body, footer, tabs, dialog, stick } => {
            write_type("screen", out);
            write_text("title", &title, out);
            write_text("subtitle", &subtitle, out);
            if let Some(art) = &cover {
                write_key("cover", out);
                write_art(art, out);
            }
            write_handler("back", on_back.map(Handler::Send), out, handlers);
            if let Some(action) = action {
                write_key("action", out);
                out.push('{');
                write_type("action", out);
                write_text("icon", action.icon.path(), out);
                write_text("label", &action.label, out);
                write_handler("click", Some(Handler::Send(action.on_click)), out, handlers);
                out.push('}');
            }
            write_children(body, out, handlers);
            write_bool("stick", stick, out);
            write_nodes("footer", footer, out, handlers);
            if let Some(d) = dialog {
                write_key("dialog", out);
                out.push('{');
                write_type("dialog", out);
                write_text("title", &d.title, out);
                write_text("text", &d.text, out);
                write_text("confirm", &d.confirm.0, out);
                write_handler("yes", Some(Handler::Send(d.confirm.1)), out, handlers);
                write_text("cancel", &d.cancel.0, out);
                write_handler("no", Some(Handler::Send(d.cancel.1)), out, handlers);
                out.push('}');
            }
            write_key("tabs", out);
            out.push('[');
            for (i, tab) in tabs.into_iter().enumerate() {
                out.push_str(if i > 0 { ",{" } else { "{" });
                write_type("tab", out);
                write_text("label", &tab.label, out);
                write_text("icon", tab.icon.path(), out);
                write_bool("selected", tab.selected, out);
                write_key("badge", out);
                out.push_str(&tab.badge.to_string());
                write_handler("click", Some(Handler::Send(tab.on_click)), out, handlers);
                out.push('}');
            }
            out.push(']');
        }
        Widget::Card { children, primary, on_click } => {
            write_type("card", out);
            write_bool("primary", primary, out);
            write_handler("click", on_click.map(Handler::Send), out, handlers);
            write_children(children, out, handlers);
        }
        Widget::Grid(children) => {
            write_type("grid", out);
            write_children(children, out, handlers);
        }
        Widget::Picture { art, background, height, size } => {
            write_type("picture", out);
            write_key("art", out);
            write_art(&art, out);
            write_text("background", &background.map_or(String::new(), |c| format!("#{:06x}", c.0)), out);
            write_key("height", out);
            out.push_str(&height.to_string());
            write_key("size", out);
            out.push_str(&size.unwrap_or(0).to_string());
        }
        Widget::Audio { src, seconds } => {
            write_type("audio", out);
            write_text("src", &src, out);
            write_key("seconds", out);
            out.push_str(&seconds.to_string());
        }
        Widget::Video { src, height } => {
            write_type("video", out);
            write_text("src", &src, out);
            write_key("height", out);
            out.push_str(&height.to_string());
        }
        Widget::Map { latitude, longitude, height, on_click } => {
            write_type("map", out);
            for (key, value) in [("latitude", latitude), ("longitude", longitude), ("height", height as f64)] {
                write_key(key, out);
                // JSON ne connaît pas NaN.
                out.push_str(&if value.is_finite() { value } else { 0.0 }.to_string());
            }
            write_handler("click", on_click.map(Handler::Send), out, handlers);
        }
        Widget::PinMap { pins, height, on_pick } => {
            write_type("pin_map", out);
            write_handler("pick", on_pick.map(Handler::Place), out, handlers);
            write_number("height", height.into(), out);
            write_key("pins", out);
            out.push('[');
            for (i, pin) in pins.into_iter().enumerate() {
                out.push_str(if i > 0 { ",{" } else { "{" });
                write_type("pin", out);
                write_number("latitude", pin.latitude, out);
                write_number("longitude", pin.longitude, out);
                write_text("label", &pin.label, out);
                write_bool("selected", pin.selected, out);
                write_handler("click", Some(Handler::Send(pin.on_click)), out, handlers);
                out.push('}');
            }
            out.push(']');
        }
        Widget::Photo { id, height, size, whole, on_click } => {
            write_type("photo", out);
            write_bool("whole", whole, out);
            write_handler("click", on_click.map(Handler::Send), out, handlers);
            write_text("photo", &id, out);
            write_key("height", out);
            out.push_str(&height.to_string());
            write_key("size", out);
            out.push_str(&size.unwrap_or(0).to_string());
        }
        Widget::Chips(chips) => {
            write_type("chips", out);
            write_key("children", out);
            out.push('[');
            for (i, chip) in chips.into_iter().enumerate() {
                out.push_str(if i > 0 { ",{" } else { "{" });
                write_type("chip", out);
                write_text("label", &chip.label, out);
                write_bool("selected", chip.selected, out);
                write_text("icon", chip.icon.map_or("", Icon::path), out);
                write_handler("click", Some(Handler::Send(chip.on_click)), out, handlers);
                out.push('}');
            }
            out.push(']');
        }
        Widget::Stepper { value, on_less, on_more } => {
            write_type("stepper", out);
            write_text("value", &value.to_string(), out);
            write_handler("less", on_less.map(Handler::Send), out, handlers);
            write_handler("more", on_more.map(Handler::Send), out, handlers);
        }
        Widget::Pair { label, value, strong } => {
            write_type("pair", out);
            write_text("label", &label, out);
            write_text("value", &value, out);
            write_bool("strong", strong, out);
        }
        Widget::Divider => write_type("divider", out),
        Widget::Loading => write_type("loading", out),
        Widget::Tag(label) => {
            write_type("tag", out);
            write_text("label", &label, out);
        }
        Widget::IconButton { icon, label, primary, on_click } => {
            write_type("icon_button", out);
            write_text("icon", icon.path(), out);
            write_text("label", &label, out);
            write_bool("primary", primary, out);
            write_handler("click", on_click.map(Handler::Send), out, handlers);
        }
        Widget::Bubble { text, children, mine, at, status } => {
            write_type("bubble", out);
            write_children(children, out, handlers);
            write_key("status", out);
            out.push_str(&status.to_string());
            write_text("text", &text, out);
            write_bool("mine", mine, out);
            write_key("at", out);
            out.push_str(&at.unwrap_or(0).to_string());
        }
        Widget::Time(at) => {
            write_type("time", out);
            write_key("at", out);
            out.push_str(&at.to_string());
        }
        Widget::Avatar(initials) => {
            write_type("avatar", out);
            write_text("label", &initials, out);
        }
        Widget::MenuItem { icon, label, detail, on_click } => {
            write_type("menu_item", out);
            write_text("icon", icon.path(), out);
            write_text("label", &label, out);
            write_text("detail", &detail, out);
            write_handler("click", on_click.map(Handler::Send), out, handlers);
        }
        Widget::Switch { label, checked, on_toggle } => {
            write_type("switch", out);
            write_text("label", &label, out);
            write_bool("checked", checked, out);
            write_handler("toggle", on_toggle.map(Handler::Send), out, handlers);
        }
        Widget::Checkbox { label, checked, on_toggle } => {
            write_type("checkbox", out);
            write_text("label", &label, out);
            write_bool("checked", checked, out);
            write_handler("toggle", on_toggle.map(Handler::Send), out, handlers);
        }
        Widget::Slider { label, value, min, max, step, unit, on_change } => {
            let max = if max > min { max } else { min + 1.0 };
            let step = if step > 0.0 { step } else { 1.0 };
            let value = value.max(min).min(max);
            write_type("slider", out);
            write_text("label", &label, out);
            write_text("detail", &slider_text(value, step, &unit), out);
            for (key, number) in [("value", value), ("min", min), ("max", max), ("step", step)] {
                write_number(key, number, out);
            }
            write_handler("change", on_change.map(Handler::Number), out, handlers);
        }
        Widget::Select { label, options, selected, placeholder, on_select } => {
            write_type("select", out);
            write_text("label", &label, out);
            write_text("placeholder", &placeholder, out);
            write_text("value", selected.and_then(|i| options.get(i)).map_or("", String::as_str), out);
            write_key("options", out);
            out.push('[');
            for (i, option) in options.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(option, out);
            }
            out.push(']');
            write_key("selected", out);
            let known = selected.filter(|i| *i < options.len());
            out.push_str(&known.map_or("null".into(), |i| i.to_string()));
            write_handler("select", on_select.map(Handler::Index), out, handlers);
        }
        Widget::DateField { label, value, placeholder, clock, on_input } => {
            write_type("date_field", out);
            write_text("label", &label, out);
            write_text("value", &value, out);
            write_text("placeholder", &placeholder, out);
            write_bool("clock", clock, out);
            write_handler("input", on_input.map(Handler::Input), out, handlers);
        }
        Widget::Progress(done) => {
            write_type("progress", out);
            write_number("value", done.max(0.0).min(1.0), out);
        }
        Widget::Reveal { visible, children } => {
            write_type("reveal", out);
            write_bool("visible", visible, out);
            write_children(children, out, handlers);
        }
        Widget::Strip { width, children } => {
            write_type("strip", out);
            write_number("width", width as f64, out);
            write_children(children, out, handlers);
        }
        Widget::SearchBar { label, detail, on_click } => {
            write_type("search_bar", out);
            write_text("label", &label, out);
            write_text("detail", &detail, out);
            write_handler("click", on_click.map(Handler::Send), out, handlers);
        }
        Widget::Reels(items) => {
            write_type("reels", out);
            write_key("children", out);
            out.push('[');
            for (i, reel) in items.into_iter().enumerate() {
                out.push_str(if i > 0 { ",{" } else { "{" });
                write_type("reel", out);
                write_text("src", &reel.src, out);
                write_children(reel.children, out, handlers);
                write_handler("double", reel.double.map(Handler::Send), out, handlers);
                write_key("actions", out);
                out.push('[');
                for (i, (action, active)) in reel.actions.into_iter().enumerate() {
                    out.push_str(if i > 0 { ",{" } else { "{" });
                    write_type("action", out);
                    write_text("icon", action.icon.path(), out);
                    write_text("label", &action.label, out);
                    write_bool("active", active, out);
                    write_handler("click", Some(Handler::Send(action.on_click)), out, handlers);
                    out.push('}');
                }
                out.push_str("]}");
            }
            out.push(']');
        }
        Widget::Kind(kind) => write_type(kind, out),
        // Écrits au début de cette fonction.
        Widget::Animated { .. } | Widget::With { .. } => {}
    }
    out.push('}');
}

fn write_theme(theme: &Theme, look: &Look, out: &mut String) {
    let font = match theme.font {
        Font::Sans => "sans",
        Font::Serif => "serif",
        Font::Mono => "mono",
    };
    out.push_str(&format!("{{\"font\":\"{font}\",\"radius\":{}", theme.radius));
    let looks = [
        ("pill", look.pill),
        ("glass", look.glass),
        ("outline", look.outline),
        ("compact", look.compact),
        ("system_font", look.system_font),
    ];
    for (name, on) in looks {
        write_bool(name, on, out);
    }
    if let Some(dark) = look.dark {
        write_bool("night", dark, out);
    }
    if let Some((fill, on)) = look.button {
        out.push_str(&format!(",\"fill\":\"#{:06x}\",\"on_fill\":\"#{:06x}\"", fill.0, on.0));
    }
    for (name, p) in [("light", &theme.light), ("dark", &theme.dark)] {
        out.push_str(&format!(
            ",\"{name}\":{{\"background\":\"#{:06x}\",\"surface\":\"#{:06x}\",\"text\":\"#{:06x}\",\"accent\":\"#{:06x}\",\"on_accent\":\"#{:06x}\"}}",
            p.background.0, p.surface.0, p.text.0, p.accent.0, p.on_accent.0
        ));
    }
    out.push('}');
}

fn write_type(kind: &str, out: &mut String) {
    out.push_str("\"type\":\"");
    out.push_str(kind);
    out.push('"');
}

fn write_key(key: &str, out: &mut String) {
    out.push_str(",\"");
    out.push_str(key);
    out.push_str("\":");
}

fn write_text(key: &str, value: &str, out: &mut String) {
    write_key(key, out);
    write_string(value, out);
}

fn write_bool(key: &str, value: bool, out: &mut String) {
    write_key(key, out);
    out.push_str(if value { "true" } else { "false" });
}

fn write_handler<M>(
    key: &str,
    handler: Option<Handler<M>>,
    out: &mut String,
    handlers: &mut Vec<Handler<M>>,
) {
    write_key(key, out);
    match handler {
        Some(handler) => {
            out.push_str(&handlers.len().to_string());
            handlers.push(handler);
        }
        None => out.push_str("null"),
    }
}

fn write_children<M>(children: Vec<Widget<M>>, out: &mut String, handlers: &mut Vec<Handler<M>>) {
    write_nodes("children", children, out, handlers);
}

fn write_art(art: &Art, out: &mut String) {
    out.push_str(&format!("{{\"width\":{},\"height\":{},\"shapes\":[", art.width, art.height));
    for (i, s) in art.shapes.iter().enumerate() {
        out.push_str(if i > 0 { ",{\"path\":" } else { "{\"path\":" });
        write_string(&s.path, out);
        out.push_str(&format!(
            ",\"color\":\"#{:06x}\",\"x\":{},\"y\":{},\"scale\":{}}}",
            s.color.0, s.x, s.y, s.scale
        ));
    }
    out.push_str("]}");
}

fn write_nodes<M>(
    key: &str,
    children: Vec<Widget<M>>,
    out: &mut String,
    handlers: &mut Vec<Handler<M>>,
) {
    write_key(key, out);
    out.push('[');
    for (i, child) in children.into_iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write_widget(child, out, handlers);
    }
    out.push(']');
}

fn write_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Exposes the app to the renderers, through C functions.
#[macro_export]
macro_rules! export_app {
    ($app:ty) => {
        thread_local! {
            static RUNTIME: std::cell::RefCell<$crate::Runtime<$app>> = Default::default();
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_ptr() -> *const u8 {
            RUNTIME.with(|r| r.borrow().json().as_ptr())
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_len() -> usize {
            RUNTIME.with(|r| r.borrow().json().len())
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_clock(seconds: f64) {
            $crate::CLOCK.store(seconds as i64, std::sync::atomic::Ordering::Relaxed)
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_click(id: usize) {
            RUNTIME.with(|r| r.borrow_mut().click(id))
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_input_buffer(len: usize) -> *mut u8 {
            RUNTIME.with(|r| r.borrow_mut().input_buffer(len).as_mut_ptr())
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_input(id: usize) {
            RUNTIME.with(|r| r.borrow_mut().input(id))
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_saved_ptr() -> *const u8 {
            RUNTIME.with(|r| r.borrow().saved().as_ptr())
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_saved_len() -> usize {
            RUNTIME.with(|r| r.borrow().saved().len())
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_load() {
            RUNTIME.with(|r| r.borrow_mut().load())
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_start() {
            RUNTIME.with(|r| r.borrow_mut().start())
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_visible(visible: u32) {
            RUNTIME.with(|r| r.borrow_mut().visible(visible != 0))
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_take_requests() {
            RUNTIME.with(|r| r.borrow_mut().take_requests())
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_requests_ptr() -> *const u8 {
            RUNTIME.with(|r| r.borrow().requests().as_ptr())
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_requests_len() -> usize {
            RUNTIME.with(|r| r.borrow().requests().len())
        }
        #[unsafe(no_mangle)]
        pub extern "C" fn ui_response(id: u32, status: u32) {
            RUNTIME.with(|r| r.borrow_mut().response(id, status as u16))
        }
        #[cfg(not(target_arch = "wasm32"))]
        $crate::export_jni!();
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Form {
        distance: f64,
        city: Option<usize>,
        day: String,
    }

    #[derive(Clone)]
    enum Msg {
        Distance(f64),
        City(usize),
        Day(String),
    }

    impl App for Form {
        type Msg = Msg;

        fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
            match msg {
                Msg::Distance(d) => self.distance = d,
                Msg::City(i) => self.city = Some(i),
                Msg::Day(d) => self.day = d,
            }
        }

        fn view(&self) -> Widget<Msg> {
            column([
                slider("Distance", self.distance, 0.0..=10.0).step(0.5).unit("km").on_change(Msg::Distance),
                select("Ville", ["Goma", "Matadi"], self.city).on_select(Msg::City),
                date_field("Jour", &self.day).on_input(Msg::Day).animate(Animation::Rise),
                progress(f64::NAN),
                reveal(self.city.is_some(), [text("Ouvert")]),
            ])
        }
    }

    fn send(rt: &mut Runtime<Form>, id: usize, text: &str) -> serde_json::Value {
        rt.input_buffer(text.len()).copy_from_slice(text.as_bytes());
        rt.input(id);
        serde_json::from_str::<serde_json::Value>(rt.json()).unwrap()["root"]["children"].clone()
    }

    /// Notes : ce qui est ouvert revient, et le fichier choisi arrive au bon endroit.
    #[derive(Default)]
    struct Notes(String);

    impl App for Notes {
        type Msg = String;
        fn update(&mut self, msg: String, _: &mut Ctx<String>) {
            self.0 += &msg;
        }
        fn view(&self) -> Widget<String> {
            text(&self.0)
        }
        fn place(&self) -> Option<String> {
            Some(self.0.clone())
        }
        fn restore(&mut self, place: &str, _: &mut Ctx<String>) {
            self.0 = place.into();
        }
        fn picked(&self, file: Picked) -> Option<String> {
            Some(match file {
                Picked::Photo(p) => format!(" photo {}", p.id),
                Picked::Media(m) => format!(" {}", m.name),
            })
        }
    }

    #[test]
    fn a_closed_app_goes_back_to_its_place() {
        let mut rt = Runtime::<Notes>::default();
        let give = |rt: &mut Runtime<Notes>, text: &str, then: fn(&mut Runtime<Notes>)| {
            rt.input_buffer(text.len()).copy_from_slice(text.as_bytes());
            then(rt);
        };
        give(&mut rt, "chat 4", Runtime::restore);
        give(&mut rt, r#"{"id":"a.pdf","mime":"application/pdf","name":"devis.pdf"}"#, Runtime::picked);
        give(&mut rt, r#"{"id":"b"}"#, Runtime::picked);
        give(&mut rt, "?", Runtime::picked);
        assert_eq!(rt.place(), "chat 4 devis.pdf photo b");
    }

    #[derive(Default)]
    struct Places(String);

    impl App for Places {
        type Msg = String;
        fn update(&mut self, msg: String, _: &mut Ctx<String>) {
            self.0 = msg;
        }
        fn view(&self) -> Widget<String> {
            column([pin_map([]).on_pick(|a, b| format!("{a} {b}")), text(&self.0)])
        }
        fn link(&self, url: &str) -> Option<String> {
            url.strip_prefix("https://example.com/").map(String::from)
        }
    }

    #[test]
    fn a_place_and_a_link_reach_the_app() {
        let mut rt = Runtime::<Places>::default();
        let mut tell = |act: fn(&mut Runtime<Places>), text: &str| {
            rt.input_buffer(text.len()).copy_from_slice(text.as_bytes());
            act(&mut rt);
            rt.app.0.clone()
        };
        assert_eq!(tell(|r| r.input(0), "-4.32,15.31"), "-4.32 15.31");
        assert_eq!(tell(|r| r.input(0), "-4.32"), "-4.32 15.31");
        assert_eq!(tell(Runtime::link, "https://example.com/p/1"), "p/1");
        assert_eq!(tell(Runtime::link, "https://other.com/"), "p/1");
    }

    #[test]
    fn form_values_reach_the_app() {
        let mut rt = Runtime::<Form>::default();
        let w = send(&mut rt, 0, "2.5");
        assert_eq!((w[0]["value"].as_f64(), w[0]["detail"].as_str()), (Some(2.5), Some("2.5 km")));
        assert_eq!((w[1]["selected"].is_null(), w[4]["visible"].as_bool()), (true, Some(false)));
        let w = send(&mut rt, 1, "1");
        assert_eq!((w[1]["value"].as_str(), w[4]["visible"].as_bool()), (Some("Matadi"), Some(true)));
        let w = send(&mut rt, 2, "2026-12-25");
        assert_eq!((w[2]["value"].as_str(), w[2]["enter"].as_str()), (Some("2026-12-25"), Some("rise")));
        // Une valeur illisible ne change rien.
        assert_eq!(send(&mut rt, 0, "abc")[0]["value"].as_f64(), Some(2.5));
    }
}
