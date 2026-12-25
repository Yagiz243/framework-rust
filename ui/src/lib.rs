//! Le coeur du framework : l'application décrit son écran en Rust,
//! et un afficheur (web aujourd'hui, Jetpack Compose ensuite) le dessine.

#[cfg(not(target_arch = "wasm32"))]
pub mod jni;

/// Une application : un état, des messages, et une vue.
pub trait App: Default {
    type Msg: Clone;
    fn update(&mut self, msg: Self::Msg);
    fn view(&self) -> Widget<Self::Msg>;

    /// Couleurs, arrondis et police de l'application.
    fn theme(&self) -> Theme {
        Theme::default()
    }

    /// Données à garder sur le téléphone. Appelé après chaque message.
    fn save(&self) -> Option<String> {
        None
    }

    /// Reçoit au démarrage ce que `save` avait rendu.
    fn load(&mut self, _saved: &str) {}
}

/// Une couleur, écrite comme sur le web : `Color(0xffc91f)`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color(pub u32);

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Palette {
    pub background: Color,
    /// Fond des champs et des lignes de liste.
    pub surface: Color,
    pub text: Color,
    /// Fond des boutons mis en avant.
    pub accent: Color,
    pub on_accent: Color,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Font {
    Sans,
    Serif,
    Mono,
}

/// Le téléphone choisit `light` ou `dark` selon son réglage.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub light: Palette,
    pub dark: Palette,
    /// Arrondi des boutons, de 0 (carré) à 30 (pilule).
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
    /// Champ de saisie : `on_input` reçoit tout le texte à chaque frappe.
    TextField {
        label: String,
        value: String,
        multiline: bool,
        password: bool,
        on_input: Option<fn(String) -> M>,
        on_submit: Option<M>,
    },
    /// Liste d'éléments, faits avec `item`.
    List(Vec<Widget<M>>),
    /// Ligne de liste : une case à cocher et un titre qu'on peut toucher.
    Item { title: String, checked: bool, on_toggle: Option<M>, on_click: Option<M> },
    /// Écran avec une barre de titre et, si besoin, un bouton de retour.
    Screen { title: String, on_back: Option<M>, body: Vec<Widget<M>>, tabs: Vec<Tab<M>> },
    /// Bloc sur fond coloré, qu'on peut rendre cliquable.
    Card { children: Vec<Widget<M>>, primary: bool, on_click: Option<M> },
    /// Grille à deux colonnes.
    Grid(Vec<Widget<M>>),
    /// Grande image faite d'un emoji sur un fond de couleur.
    Tile { emoji: String, color: Color },
    /// Réglage avec un interrupteur.
    Switch { label: String, checked: bool, on_toggle: Option<M> },
}

/// Un onglet de la barre de navigation, en bas d'un écran.
pub struct Tab<M> {
    label: String,
    icon: Icon,
    selected: bool,
    badge: u32,
    on_click: M,
}

impl<M> Tab<M> {
    /// Petit nombre affiché sur l'icône. Zéro : rien.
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
    Widget::Screen { title: title.to_string(), on_back: None, body: body.into(), tabs: Vec::new() }
}

pub fn card<M>(children: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Card { children: children.into(), primary: false, on_click: None }
}

pub fn grid<M>(children: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Grid(children.into())
}

pub fn tile<M>(emoji: impl ToString, color: Color) -> Widget<M> {
    Widget::Tile { emoji: emoji.to_string(), color }
}

pub fn switch<M>(label: impl ToString, checked: bool) -> Widget<M> {
    Widget::Switch { label: label.to_string(), checked, on_toggle: None }
}

impl<M> Widget<M> {
    /// Change le style d'un texte (sans effet sur les autres composants).
    pub fn style(mut self, new: Style) -> Self {
        if let Widget::Text { style, .. } = &mut self {
            *style = new;
        }
        self
    }

    /// Centre un texte.
    pub fn center(mut self) -> Self {
        if let Widget::Text { center, .. } = &mut self {
            *center = true;
        }
        self
    }

    /// Cache le texte d'un champ de saisie.
    pub fn password(mut self) -> Self {
        if let Widget::TextField { password, .. } = &mut self {
            *password = true;
        }
        self
    }

    /// Barre de navigation en bas d'un écran.
    pub fn tabs(mut self, new: impl Into<Vec<Tab<M>>>) -> Self {
        if let Widget::Screen { tabs, .. } = &mut self {
            *tabs = new.into();
        }
        self
    }

    /// Met un bouton ou une carte en avant.
    pub fn primary(mut self) -> Self {
        if let Widget::Button { primary, .. } | Widget::Card { primary, .. } = &mut self {
            *primary = true;
        }
        self
    }

    /// Message envoyé au clic, pour un bouton, une carte ou une ligne de liste.
    /// Un bouton sans message est désactivé.
    pub fn on_click(mut self, msg: M) -> Self {
        if let Widget::Button { on_click, .. } | Widget::Item { on_click, .. }
        | Widget::Card { on_click, .. } = &mut self {
            *on_click = Some(msg);
        }
        self
    }

    /// Message envoyé quand on touche une case à cocher ou un interrupteur.
    pub fn on_toggle(mut self, msg: M) -> Self {
        if let Widget::Item { on_toggle, .. } | Widget::Switch { on_toggle, .. } = &mut self {
            *on_toggle = Some(msg);
        }
        self
    }

    /// Fabrique un message avec le texte saisi, par exemple `Msg::Saisir`.
    pub fn on_input(mut self, make: fn(String) -> M) -> Self {
        if let Widget::TextField { on_input, .. } = &mut self {
            *on_input = Some(make);
        }
        self
    }

    /// Message envoyé avec la touche Entrée du clavier.
    pub fn on_submit(mut self, msg: M) -> Self {
        if let Widget::TextField { on_submit, .. } = &mut self {
            *on_submit = Some(msg);
        }
        self
    }

    /// Champ de saisie sur plusieurs lignes.
    pub fn multiline(mut self) -> Self {
        if let Widget::TextField { multiline, .. } = &mut self {
            *multiline = true;
        }
        self
    }

    /// Affiche le bouton de retour d'un écran.
    pub fn on_back(mut self, msg: M) -> Self {
        if let Widget::Screen { on_back, .. } = &mut self {
            *on_back = Some(msg);
        }
        self
    }
}

enum Handler<M> {
    Send(M),
    Input(fn(String) -> M),
}

/// Fait tourner une application et parle à l'afficheur en JSON.
pub struct Runtime<A: App> {
    app: A,
    handlers: Vec<Handler<A::Msg>>,
    json: String,
    input: Vec<u8>,
    saved: String,
}

impl<A: App> Default for Runtime<A> {
    fn default() -> Self {
        let mut rt = Runtime { app: A::default(), handlers: Vec::new(), json: String::new(), input: Vec::new(), saved: String::new() };
        rt.render();
        rt
    }
}

impl<A: App> Runtime<A> {
    /// L'écran actuel, en JSON.
    pub fn json(&self) -> &str {
        &self.json
    }

    /// Les données à enregistrer. Vide : rien à garder.
    pub fn saved(&self) -> &str {
        &self.saved
    }

    /// L'afficheur rend les données enregistrées, écrites dans `input_buffer`.
    pub fn load(&mut self) {
        let saved = String::from_utf8_lossy(&self.input).into_owned();
        self.app.load(&saved);
        self.render();
    }

    /// L'afficheur signale un clic. Un identifiant inconnu est ignoré.
    pub fn click(&mut self, id: usize) {
        if let Some(Handler::Send(msg)) = self.handlers.get(id) {
            let msg = msg.clone();
            self.app.update(msg);
            self.render();
        }
    }

    /// Prépare la place où l'afficheur écrit le texte saisi, en UTF-8.
    pub fn input_buffer(&mut self, len: usize) -> &mut [u8] {
        self.input.clear();
        self.input.resize(len, 0);
        &mut self.input
    }

    /// L'afficheur signale que le texte saisi est prêt.
    pub fn input(&mut self, id: usize) {
        if let Some(Handler::Input(make)) = self.handlers.get(id) {
            let msg = make(String::from_utf8_lossy(&self.input).into_owned());
            self.app.update(msg);
            self.render();
        }
    }

    fn render(&mut self) {
        self.handlers.clear();
        self.json.clear();
        self.json.push_str("{\"theme\":");
        write_theme(&self.app.theme(), &mut self.json);
        self.json.push_str(",\"root\":");
        write_widget(self.app.view(), &mut self.json, &mut self.handlers);
        self.json.push('}');
        self.saved = self.app.save().unwrap_or_default();
    }
}

fn write_widget<M>(widget: Widget<M>, out: &mut String, handlers: &mut Vec<Handler<M>>) {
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
        Widget::TextField { label, value, multiline, password, on_input, on_submit } => {
            write_type("text_field", out);
            write_text("label", &label, out);
            write_text("value", &value, out);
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
        Widget::Screen { title, on_back, body, tabs } => {
            write_type("screen", out);
            write_text("title", &title, out);
            write_handler("back", on_back.map(Handler::Send), out, handlers);
            write_children(body, out, handlers);
            write_key("tabs", out);
            out.push('[');
            for (i, tab) in tabs.into_iter().enumerate() {
                out.push_str(if i > 0 { ",{" } else { "{" });
                write_type("tab", out);
                write_text("label", &tab.label, out);
                let icon = match tab.icon {
                    Icon::Home => "home",
                    Icon::Search => "search",
                    Icon::Cart => "cart",
                    Icon::Person => "person",
                    Icon::Settings => "settings",
                    Icon::Favorite => "favorite",
                };
                write_text("icon", icon, out);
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
        Widget::Tile { emoji, color } => {
            write_type("tile", out);
            write_text("emoji", &emoji, out);
            write_text("color", &format!("#{:06x}", color.0), out);
        }
        Widget::Switch { label, checked, on_toggle } => {
            write_type("switch", out);
            write_text("label", &label, out);
            write_bool("checked", checked, out);
            write_handler("toggle", on_toggle.map(Handler::Send), out, handlers);
        }
    }
    out.push('}');
}

fn write_theme(theme: &Theme, out: &mut String) {
    let font = match theme.font {
        Font::Sans => "sans",
        Font::Serif => "serif",
        Font::Mono => "mono",
    };
    out.push_str(&format!("{{\"font\":\"{font}\",\"radius\":{}", theme.radius));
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
    write_key("children", out);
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

/// Expose l'application aux afficheurs, par huit fonctions C.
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
        #[cfg(not(target_arch = "wasm32"))]
        $crate::export_jni!();
    };
}
