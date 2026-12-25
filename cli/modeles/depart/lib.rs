use p_rust::*;

/// Ce que l'application retient.
#[derive(Default)]
pub struct MonApp {
    onglet: Onglet,
    nom: String,
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Onglet {
    #[default]
    Accueil,
    Profil,
}

/// Ce que l'utilisateur peut faire.
#[derive(Clone)]
pub enum Msg {
    Aller(Onglet),
    ChangerNom(String),
}

impl App for MonApp {
    type Msg = Msg;

    /// Une action arrive : on change l'état.
    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Aller(onglet) => self.onglet = onglet,
            Msg::ChangerNom(nom) => self.nom = nom,
        }
    }

    /// On décrit l'écran. P-Rust l'affiche à nouveau après chaque action.
    fn view(&self) -> Widget<Msg> {
        let page = match self.onglet {
            Onglet::Accueil => {
                let bonjour = if self.nom.is_empty() {
                    "Bonjour !".to_string()
                } else {
                    format!("Bonjour, {} !", self.nom)
                };
                screen("Accueil", [
                    card([
                        text(bonjour).style(Style::Title),
                        text("Ton application fonctionne. Change ce texte dans src/lib.rs."),
                    ])
                    .primary(),
                    button("Aller au profil").on_click(Msg::Aller(Onglet::Profil)),
                ])
            }
            Onglet::Profil => screen("Profil", [
                text_field("Ton nom", &self.nom).on_input(Msg::ChangerNom),
            ]),
        };
        page.tabs([
            tab("Accueil", Icon::Home, self.onglet == Onglet::Accueil, Msg::Aller(Onglet::Accueil)),
            tab("Profil", Icon::Person, self.onglet == Onglet::Profil, Msg::Aller(Onglet::Profil)),
        ])
    }

    /// Les couleurs, les arrondis et la police.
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

export_app!(MonApp);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn change_le_nom() {
        let mut app = MonApp::default();
        app.update(Msg::ChangerNom("Awa".into()), &mut Ctx::default());
        assert_eq!(app.nom, "Awa");
    }
}
