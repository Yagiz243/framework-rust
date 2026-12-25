//! Un formulaire de réservation : dates, choix, curseur, cases et animations.
use p_rust::*;
use serde::{Deserialize, Serialize};

const VILLES: [&str; 6] = ["Kinshasa", "Matadi", "Goma", "Lubumbashi", "Kisangani", "Bukavu"];

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Voyage {
    depart: Option<usize>,
    arrivee: Option<usize>,
    /// Comme `2026-12-25`.
    jour: String,
    /// Comme `14:30`.
    heure: String,
    bagages: f64,
    retour: bool,
    jour_retour: String,
    accepte: bool,
    envoye: bool,
}

#[derive(Clone)]
pub enum Msg {
    Depart(usize),
    Arrivee(usize),
    Jour(String),
    Heure(String),
    Bagages(f64),
    Retour,
    JourRetour(String),
    Accepter,
    Reserver,
    Recommencer,
}

impl Voyage {
    /// Ce qui est rempli, et ce qu'il faut remplir.
    fn avancement(&self) -> (usize, usize) {
        let mut champs = vec![
            self.depart.is_some(),
            self.arrivee.is_some(),
            !self.jour.is_empty(),
            !self.heure.is_empty(),
            self.accepte,
        ];
        if self.retour {
            champs.push(!self.jour_retour.is_empty());
        }
        (champs.iter().filter(|rempli| **rempli).count(), champs.len())
    }

    fn probleme(&self) -> Option<&'static str> {
        if self.depart.is_some() && self.depart == self.arrivee {
            return Some("Choisis deux villes différentes.");
        }
        // Écrites ainsi, les dates se comparent comme du texte.
        if self.retour && !self.jour_retour.is_empty() && self.jour_retour < self.jour {
            return Some("Le retour est avant le départ.");
        }
        None
    }

    fn pret(&self) -> bool {
        let (remplis, total) = self.avancement();
        remplis == total && self.probleme().is_none()
    }

    fn resume(&self) -> Widget<Msg> {
        let ville = |i: Option<usize>| i.and_then(|i| VILLES.get(i)).copied().unwrap_or_default();
        let mut lignes = vec![
            text("Demande prête").style(Style::Title),
            pair("Trajet", format!("{} → {}", ville(self.depart), ville(self.arrivee))),
            pair("Départ", format!("{} à {}", self.jour, self.heure)),
        ];
        if self.retour {
            lignes.push(pair("Retour", &self.jour_retour));
        }
        lignes.push(pair("Bagages", format!("{} kg", self.bagages)));
        card(lignes).primary().animate(Animation::Zoom)
    }
}

impl App for Voyage {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Depart(i) => self.depart = Some(i),
            Msg::Arrivee(i) => self.arrivee = Some(i),
            Msg::Jour(jour) => self.jour = jour,
            Msg::Heure(heure) => self.heure = heure,
            Msg::Bagages(kilos) => self.bagages = kilos,
            Msg::Retour => self.retour = !self.retour,
            Msg::JourRetour(jour) => self.jour_retour = jour,
            Msg::Accepter => self.accepte = !self.accepte,
            Msg::Reserver if self.pret() => {
                self.envoye = true;
                ctx.vibrate();
            }
            Msg::Reserver => {}
            Msg::Recommencer => *self = Voyage::default(),
        }
    }

    fn view(&self) -> Widget<Msg> {
        if self.envoye {
            return screen(
                "C'est noté",
                [
                    self.resume(),
                    text("Ceci est une démonstration : aucun billet n'est réservé.").style(Style::Caption),
                    button("Nouveau voyage").on_click(Msg::Recommencer),
                ],
            );
        }
        let (remplis, total) = self.avancement();
        let mut reserver = button("Préparer ma demande").primary();
        if self.pret() {
            reserver = reserver.on_click(Msg::Reserver);
        }
        let mut corps = vec![
            progress(remplis as f64 / total as f64),
            select("Départ", VILLES, self.depart).placeholder("Choisir une ville").on_select(Msg::Depart),
            select("Arrivée", VILLES, self.arrivee).placeholder("Choisir une ville").on_select(Msg::Arrivee),
            date_field("Jour du départ", &self.jour).on_input(Msg::Jour),
            time_field("Heure du départ", &self.heure).on_input(Msg::Heure),
            slider("Bagages", self.bagages, 0.0..=40.0).step(5.0).unit("kg").on_change(Msg::Bagages),
            switch("Aller-retour", self.retour).on_toggle(Msg::Retour),
            reveal(self.retour, [date_field("Jour du retour", &self.jour_retour).on_input(Msg::JourRetour)]),
            checkbox("J'accepte les conditions du voyage", self.accepte).on_toggle(Msg::Accepter),
        ];
        if let Some(probleme) = self.probleme() {
            corps.push(text(probleme).style(Style::Error).animate(Animation::Rise));
        }
        screen("Voyage", corps).subtitle("Remplis les champs pour partir.").footer([reserver])
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }

    fn load(&mut self, saved: &str) {
        *self = serde_json::from_str(saved).unwrap_or_default();
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette {
                background: Color(0xeff6f8),
                surface: Color(0xffffff),
                text: Color(0x0d2430),
                accent: Color(0x0b6e8f),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x0b171d),
                surface: Color(0x15262e),
                text: Color(0xe8f3f7),
                accent: Color(0x7cd0ee),
                on_accent: Color(0x04222d),
            },
            radius: 18,
            font: Font::Sans,
        }
    }
}

export_app!(Voyage);

#[cfg(test)]
mod tests {
    use super::*;

    fn remplir(app: &mut Voyage, messages: impl IntoIterator<Item = Msg>) {
        for msg in messages {
            app.update(msg, &mut Ctx::default());
        }
    }

    #[test]
    fn reserve_quand_tout_est_rempli() {
        let mut app = Voyage::default();
        remplir(&mut app, [Msg::Depart(0), Msg::Arrivee(1), Msg::Jour("2027-01-05".into()), Msg::Reserver]);
        assert!(!app.envoye);
        remplir(&mut app, [Msg::Heure("08:30".into()), Msg::Accepter, Msg::Reserver]);
        assert!(app.envoye);
    }

    #[test]
    fn refuse_un_retour_avant_le_depart() {
        let mut app = Voyage::default();
        remplir(&mut app, [Msg::Jour("2027-01-05".into()), Msg::Retour, Msg::JourRetour("2027-01-02".into())]);
        assert_eq!(app.probleme(), Some("Le retour est avant le départ."));
    }
}
