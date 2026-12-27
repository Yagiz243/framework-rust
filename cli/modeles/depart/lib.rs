use p_rust::*;

/// What the app remembers.
#[derive(Default)]
pub struct MyApp {
    section: Section,
    name: String,
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Section {
    #[default]
    Home,
    Profile,
}

/// What the user can do.
#[derive(Clone)]
pub enum Msg {
    GoTo(Section),
    ChangeName(String),
}

impl App for MyApp {
    type Msg = Msg;

    /// An action arrives: change the state.
    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::GoTo(section) => self.section = section,
            Msg::ChangeName(name) => self.name = name,
        }
    }

    /// Describe the screen. P-Rust shows it again after each action.
    fn view(&self) -> Widget<Msg> {
        let page = match self.section {
            Section::Home => {
                let hello = if self.name.is_empty() {
                    "Hello!".to_string()
                } else {
                    format!("Hello, {}!", self.name)
                };
                screen("Home", [
                    card([
                        text(hello).style(Style::Title),
                        text("Your app works. Change this text in src/lib.rs."),
                    ])
                    .primary(),
                    button("Go to the profile").on_click(Msg::GoTo(Section::Profile)),
                ])
            }
            Section::Profile => screen("Profile", [
                text_field("Your name", &self.name).on_input(Msg::ChangeName),
            ]),
        };
        page.tabs([
            tab("Home", Icon::Home, self.section == Section::Home, Msg::GoTo(Section::Home)),
            tab("Profile", Icon::Person, self.section == Section::Profile, Msg::GoTo(Section::Profile)),
        ])
    }

    /// The colours, the corners and the font.
    fn theme(&self) -> Theme {
        Theme {
            light: Palette {
                background: Color(0xf4f5f8),
                surface: Color(0xffffff),
                text: Color(0x161a24),
                accent: Color(0x2447d6),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x0e1118),
                surface: Color(0x1a1f2b),
                text: Color(0xf0f2f7),
                accent: Color(0xa9bbff),
                on_accent: Color(0x0b1a5c),
            },
            radius: 18,
            font: Font::Sans,
        }
    }
}

export_app!(MyApp);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_the_name() {
        let mut app = MyApp::default();
        app.update(Msg::ChangeName("Awa".into()), &mut Ctx::default());
        assert_eq!(app.name, "Awa");
    }
}
