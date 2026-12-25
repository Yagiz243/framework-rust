//! Toutes les fonctions du téléphone, une par une.
use p_rust::device::{Error, Notification, Photo, Position};
use p_rust::*;

#[derive(Default)]
pub struct Telephone {
    photos: Vec<Photo>,
    /// La photo que l'utilisateur veut supprimer.
    a_supprimer: Option<Photo>,
    position: Option<Position>,
    recherche: bool,
    numero: String,
    message: Option<String>,
}

#[derive(Clone)]
pub enum Msg {
    PrendrePhoto,
    ChoisirPhoto,
    PhotoRecue(Result<Photo, Error>),
    Supprimer(Photo),
    Confirmer,
    Annuler,
    Notifier(u32),
    Notifie(u32, Result<(), Error>),
    Localiser,
    Localise(Result<Position, Error>),
    VoirCarte,
    Numero(String),
    Appeler,
    EcrireSms,
    Partager,
    Copier,
    Vibrer,
}

fn expliquer(erreur: Error) -> String {
    match erreur {
        Error::Denied => "Autorisation refusée. Tu peux la donner dans les réglages du téléphone.",
        Error::Cancelled => "Annulé.",
        Error::Unavailable => "Ce n'est pas possible sur cet appareil pour le moment.",
        Error::NotDeclared => "Ajoute cette autorisation dans permissions, dans Cargo.toml.",
    }
    .to_string()
}

impl App for Telephone {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        self.message = None;
        match msg {
            Msg::PrendrePhoto => ctx.take_photo(Msg::PhotoRecue),
            Msg::ChoisirPhoto => ctx.pick_photo(Msg::PhotoRecue),
            Msg::PhotoRecue(Ok(photo)) => self.photos.insert(0, photo),
            Msg::PhotoRecue(Err(e)) => self.message = Some(expliquer(e)),
            Msg::Supprimer(photo) => self.a_supprimer = Some(photo),
            Msg::Confirmer => {
                if let Some(photo) = self.a_supprimer.take() {
                    ctx.delete_photo(&photo);
                    self.photos.retain(|p| *p != photo);
                }
            }
            Msg::Annuler => self.a_supprimer = None,
            Msg::Notifier(secondes) => {
                let texte = if secondes == 0 { "Elle vient de partir." } else { "Elle était prévue." };
                let notification = Notification::new(1, "Bonjour de P-Rust", texte).after_seconds(secondes);
                ctx.notify(notification, move |r| Msg::Notifie(secondes, r));
            }
            Msg::Notifie(0, Ok(())) => self.message = Some("Notification envoyée.".into()),
            Msg::Notifie(n, Ok(())) => {
                self.message = Some(format!("Notification prévue dans {n} secondes. Tu peux quitter l'application."));
            }
            Msg::Notifie(_, Err(e)) => self.message = Some(expliquer(e)),
            Msg::Localiser => {
                self.recherche = true;
                ctx.locate(Msg::Localise);
            }
            Msg::Localise(resultat) => {
                self.recherche = false;
                match resultat {
                    Ok(position) => self.position = Some(position),
                    Err(e) => self.message = Some(expliquer(e)),
                }
            }
            Msg::VoirCarte => {
                if let Some(p) = self.position {
                    ctx.open(format!("geo:{0},{1}?q={0},{1}", p.latitude, p.longitude));
                }
            }
            Msg::Numero(texte) => self.numero = texte,
            Msg::Appeler => ctx.call(self.numero.trim()),
            Msg::EcrireSms => ctx.sms(self.numero.trim(), "Bonjour !"),
            Msg::Partager => ctx.share("Cette application est écrite en Rust, avec P-Rust."),
            Msg::Copier => {
                ctx.copy("Texte copié depuis P-Rust");
                self.message = Some("Texte copié.".into());
            }
            Msg::Vibrer => ctx.vibrate(),
        }
    }

    fn view(&self) -> Widget<Msg> {
        let mut corps = Vec::new();
        corps.extend(self.message.as_ref().map(|m| card([text(m)]).primary()));

        corps.push(text("Photos").style(Style::Heading));
        corps.push(row([
            button("Prendre").primary().on_click(Msg::PrendrePhoto),
            button("Choisir").on_click(Msg::ChoisirPhoto),
        ]));
        let vignettes: Vec<_> = self
            .photos
            .iter()
            .map(|p| card([photo(p).height(130), button("Supprimer").on_click(Msg::Supprimer(p.clone()))]))
            .collect();
        corps.push(grid(vignettes));

        corps.push(text("Notifications").style(Style::Heading));
        corps.push(row([
            button("Maintenant").on_click(Msg::Notifier(0)),
            button("Dans 10 s").on_click(Msg::Notifier(10)),
        ]));

        corps.push(text("Position").style(Style::Heading));
        if self.recherche {
            corps.push(loading());
        } else {
            corps.push(button("Où suis-je ?").on_click(Msg::Localiser));
        }
        if let Some(p) = self.position {
            corps.push(card([
                pair("Latitude", format!("{:.4}", p.latitude)),
                pair("Longitude", format!("{:.4}", p.longitude)),
                pair("Précision", format!("{:.0} m", p.accuracy)),
                button("Voir sur la carte").on_click(Msg::VoirCarte),
            ]));
        }

        corps.push(text("Contact").style(Style::Heading));
        corps.push(text_field("Numéro", &self.numero).placeholder("+243…").on_input(Msg::Numero));
        let (mut appeler, mut sms) = (button("Appeler"), button("SMS"));
        if !self.numero.trim().is_empty() {
            appeler = appeler.on_click(Msg::Appeler);
            sms = sms.on_click(Msg::EcrireSms);
        }
        corps.push(row([appeler, sms]));

        corps.push(text("Autres").style(Style::Heading));
        corps.push(button("Partager").on_click(Msg::Partager));
        corps.push(row([
            button("Copier").on_click(Msg::Copier),
            button("Vibrer").on_click(Msg::Vibrer),
        ]));

        let ecran = screen("Téléphone", corps).subtitle("Ce que P-Rust sait faire.");
        if self.a_supprimer.is_some() {
            ecran.dialog(dialog(
                "Supprimer la photo ?",
                "Elle sera effacée de cette application.",
                ("Supprimer", Msg::Confirmer),
                ("Garder", Msg::Annuler),
            ))
        } else {
            ecran
        }
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&self.photos).ok()
    }

    fn load(&mut self, saved: &str) {
        self.photos = serde_json::from_str(saved).unwrap_or_default();
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette {
                background: Color(0xf7f4fa),
                surface: Color(0xffffff),
                text: Color(0x1f1528),
                accent: Color(0x5b2a86),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x140e1a),
                surface: Color(0x241a2d),
                text: Color(0xf5effa),
                accent: Color(0xd3aef5),
                on_accent: Color(0x2f0f4d),
            },
            radius: 20,
            font: Font::Sans,
        }
    }
}

export_app!(Telephone);

#[cfg(test)]
mod tests {
    use super::*;
    use p_rust::device::Device;
    use p_rust::http::Response;

    #[test]
    fn prend_puis_supprime_une_photo() {
        let (mut app, mut ctx) = (Telephone::default(), Ctx::default());
        app.update(Msg::PrendrePhoto, &mut ctx);
        let (demande, msg) = ctx.answer_device(Response::new(200, r#"{"id":"a"}"#));
        assert_eq!(demande, Device::TakePhoto);
        app.update(msg.unwrap(), &mut ctx);
        app.update(Msg::Supprimer(app.photos[0].clone()), &mut ctx);
        app.update(Msg::Confirmer, &mut ctx);
        assert!(app.photos.is_empty());
        assert!(matches!(ctx.answer_device(Response::new(0, "")).0, Device::DeletePhoto(_)));
    }

    #[test]
    fn explique_un_refus() {
        let (mut app, mut ctx) = (Telephone::default(), Ctx::default());
        app.update(Msg::Localiser, &mut ctx);
        let (_, msg) = ctx.answer_device(Response::new(403, ""));
        app.update(msg.unwrap(), &mut ctx);
        assert!(!app.recherche && app.message.unwrap().contains("refusée"));
    }

    #[test]
    fn prepare_un_sms() {
        let (mut app, mut ctx) = (Telephone::default(), Ctx::default());
        app.update(Msg::Numero("+243 99".into()), &mut ctx);
        app.update(Msg::EcrireSms, &mut ctx);
        let (demande, _) = ctx.answer_device(Response::new(0, ""));
        assert_eq!(demande, Device::Open("sms:%2B243%2099?body=Bonjour%20%21".into()));
    }
}
