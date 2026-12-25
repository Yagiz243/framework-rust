//! Le coeur du framework : l'application décrit son écran en Rust,
//! et un afficheur (web aujourd'hui, Jetpack Compose ensuite) le dessine.

/// Une application : un état, des messages, et une vue.
pub trait App: Default {
    type Msg: Clone;
    fn update(&mut self, msg: Self::Msg);
    fn view(&self) -> Widget<Self::Msg>;
}

pub enum Widget<M> {
    Column(Vec<Widget<M>>),
    Row(Vec<Widget<M>>),
    Text { value: String, style: Style },
    Button { label: String, primary: bool, on_click: Option<M> },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    Body,
    Title,
    Display,
}

pub fn column<M>(children: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Column(children.into())
}

pub fn row<M>(children: impl Into<Vec<Widget<M>>>) -> Widget<M> {
    Widget::Row(children.into())
}

pub fn text<M>(value: impl ToString) -> Widget<M> {
    Widget::Text { value: value.to_string(), style: Style::Body }
}

pub fn button<M>(label: impl ToString) -> Widget<M> {
    Widget::Button { label: label.to_string(), primary: false, on_click: None }
}

impl<M> Widget<M> {
    /// Change le style d'un texte (sans effet sur les autres composants).
    pub fn style(mut self, new: Style) -> Self {
        if let Widget::Text { style, .. } = &mut self {
            *style = new;
        }
        self
    }

    /// Met un bouton en avant (sans effet sur les autres composants).
    pub fn primary(mut self) -> Self {
        if let Widget::Button { primary, .. } = &mut self {
            *primary = true;
        }
        self
    }

    /// Message envoyé au clic. Un bouton sans message est désactivé.
    pub fn on_click(mut self, msg: M) -> Self {
        if let Widget::Button { on_click, .. } = &mut self {
            *on_click = Some(msg);
        }
        self
    }
}

/// Fait tourner une application et parle à l'afficheur en JSON.
pub struct Runtime<A: App> {
    app: A,
    handlers: Vec<A::Msg>,
    json: String,
}

impl<A: App> Default for Runtime<A> {
    fn default() -> Self {
        let mut rt = Runtime { app: A::default(), handlers: Vec::new(), json: String::new() };
        rt.render();
        rt
    }
}

impl<A: App> Runtime<A> {
    /// L'écran actuel, en JSON.
    pub fn json(&self) -> &str {
        &self.json
    }

    /// L'afficheur signale un clic. Un identifiant inconnu est ignoré.
    pub fn click(&mut self, id: usize) {
        if let Some(msg) = self.handlers.get(id).cloned() {
            self.app.update(msg);
            self.render();
        }
    }

    fn render(&mut self) {
        self.handlers.clear();
        self.json.clear();
        write_widget(self.app.view(), &mut self.json, &mut self.handlers);
    }
}

fn write_widget<M>(widget: Widget<M>, out: &mut String, handlers: &mut Vec<M>) {
    match widget {
        Widget::Column(children) => write_group("column", children, out, handlers),
        Widget::Row(children) => write_group("row", children, out, handlers),
        Widget::Text { value, style } => {
            let style = match style {
                Style::Body => "body",
                Style::Title => "title",
                Style::Display => "display",
            };
            out.push_str("{\"type\":\"text\",\"style\":\"");
            out.push_str(style);
            out.push_str("\",\"value\":");
            write_string(&value, out);
            out.push('}');
        }
        Widget::Button { label, primary, on_click } => {
            out.push_str("{\"type\":\"button\",\"label\":");
            write_string(&label, out);
            out.push_str(if primary { ",\"primary\":true" } else { ",\"primary\":false" });
            out.push_str(",\"click\":");
            match on_click {
                Some(msg) => {
                    out.push_str(&handlers.len().to_string());
                    handlers.push(msg);
                }
                None => out.push_str("null"),
            }
            out.push('}');
        }
    }
}

fn write_group<M>(kind: &str, children: Vec<Widget<M>>, out: &mut String, handlers: &mut Vec<M>) {
    out.push_str("{\"type\":\"");
    out.push_str(kind);
    out.push_str("\",\"children\":[");
    for (i, child) in children.into_iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write_widget(child, out, handlers);
    }
    out.push_str("]}");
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

/// Expose l'application aux afficheurs, par trois fonctions C.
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
    };
}
