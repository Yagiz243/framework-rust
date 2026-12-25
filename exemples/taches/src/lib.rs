use serde::{Deserialize, Serialize};
use p_rust::*;

#[derive(Clone, Serialize, Deserialize)]
struct Tache {
    id: u32,
    titre: String,
    note: String,
    faite: bool,
}

/// L'écran affiché : la navigation est un simple état.
#[derive(Clone, Copy)]
enum Ecran {
    Liste,
    Detail(u32),
    Apparence,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Ambiance {
    Soleil,
    Ocean,
    Corail,
    Foret,
}

/// Ce qui reste enregistré sur le téléphone.
#[derive(Serialize, Deserialize)]
struct Donnees {
    taches: Vec<Tache>,
    prochain_id: u32,
    ambiance: Ambiance,
}

pub struct Taches {
    donnees: Donnees,
    saisie: String,
    ecran: Ecran,
}

#[derive(Clone)]
pub enum Msg {
    Saisir(String),
    Ajouter,
    Cocher(u32),
    Ouvrir(u32),
    ChangerTitre(String),
    ChangerNote(String),
    Supprimer(u32),
    ReglerApparence,
    ChoisirAmbiance(Ambiance),
    Retour,
}

impl Default for Taches {
    fn default() -> Self {
        let mut app = Taches {
            donnees: Donnees { taches: Vec::new(), prochain_id: 0, ambiance: Ambiance::Soleil },
            saisie: String::new(),
            ecran: Ecran::Liste,
        };
        app.creer("Faire marcher le compteur");
        app.creer("Essayer la liste de tâches");
        app.donnees.taches[0].faite = true;
        app
    }
}

impl Taches {
    fn creer(&mut self, titre: &str) {
        self.donnees.taches.push(Tache {
            id: self.donnees.prochain_id,
            titre: titre.to_string(),
            note: String::new(),
            faite: false,
        });
        self.donnees.prochain_id += 1;
    }

    fn ouverte(&mut self) -> Option<&mut Tache> {
        match self.ecran {
            Ecran::Detail(id) => self.donnees.taches.iter_mut().find(|t| t.id == id),
            _ => None,
        }
    }

    fn vue_liste(&self) -> Widget<Msg> {
        let taches = &self.donnees.taches;
        let reste = taches.iter().filter(|t| !t.faite).count();
        let resume = match (taches.len(), reste) {
            (0, _) => "Aucune tâche. Écris la première.".to_string(),
            (_, 0) => "Tout est fait.".to_string(),
            (_, n) => format!("{n} à faire"),
        };
        let mut ajouter = button("Ajouter").primary();
        if !self.saisie.trim().is_empty() {
            ajouter = ajouter.on_click(Msg::Ajouter);
        }
        let lignes: Vec<_> = taches
            .iter()
            .map(|t| {
                let titre = if t.titre.trim().is_empty() { "Sans titre" } else { &t.titre };
                item(titre, t.faite)
                    .on_toggle(Msg::Cocher(t.id))
                    .on_click(Msg::Ouvrir(t.id))
            })
            .collect();
        screen("Mes tâches", [
            text(resume),
            text_field("Nouvelle tâche", &self.saisie)
                .on_input(Msg::Saisir)
                .on_submit(Msg::Ajouter),
            ajouter,
            list(lignes),
            button("Apparence").on_click(Msg::ReglerApparence),
        ])
    }

    fn vue_apparence(&self) -> Widget<Msg> {
        let choix = [
            ("Soleil", Ambiance::Soleil),
            ("Océan", Ambiance::Ocean),
            ("Corail", Ambiance::Corail),
            ("Forêt", Ambiance::Foret),
        ];
        let lignes: Vec<_> = choix
            .into_iter()
            .map(|(nom, ambiance)| {
                item(nom, self.donnees.ambiance == ambiance)
                    .on_toggle(Msg::ChoisirAmbiance(ambiance))
                    .on_click(Msg::ChoisirAmbiance(ambiance))
            })
            .collect();
        screen("Apparence", [list(lignes)]).on_back(Msg::Retour)
    }

    fn vue_detail(&self, t: &Tache) -> Widget<Msg> {
        screen("Détail", [
            text_field("Titre", &t.titre).on_input(Msg::ChangerTitre),
            text_field("Note", &t.note).multiline().on_input(Msg::ChangerNote),
            button(if t.faite { "Marquer à faire" } else { "Marquer comme faite" })
                .primary()
                .on_click(Msg::Cocher(t.id)),
            button("Supprimer").on_click(Msg::Supprimer(t.id)),
        ])
        .on_back(Msg::Retour)
    }
}

impl App for Taches {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _: &mut Ctx<Msg>) {
        match msg {
            Msg::Saisir(texte) => self.saisie = texte,
            Msg::Ajouter => {
                let titre = std::mem::take(&mut self.saisie);
                if !titre.trim().is_empty() {
                    self.creer(titre.trim());
                }
            }
            Msg::Cocher(id) => {
                if let Some(t) = self.donnees.taches.iter_mut().find(|t| t.id == id) {
                    t.faite = !t.faite;
                }
            }
            Msg::Ouvrir(id) => self.ecran = Ecran::Detail(id),
            Msg::ChangerTitre(texte) => {
                if let Some(t) = self.ouverte() {
                    t.titre = texte;
                }
            }
            Msg::ChangerNote(texte) => {
                if let Some(t) = self.ouverte() {
                    t.note = texte;
                }
            }
            Msg::Supprimer(id) => {
                self.donnees.taches.retain(|t| t.id != id);
                self.ecran = Ecran::Liste;
            }
            Msg::ReglerApparence => self.ecran = Ecran::Apparence,
            Msg::ChoisirAmbiance(ambiance) => self.donnees.ambiance = ambiance,
            Msg::Retour => self.ecran = Ecran::Liste,
        }
    }

    fn view(&self) -> Widget<Msg> {
        match self.ecran {
            Ecran::Apparence => self.vue_apparence(),
            Ecran::Detail(id) => match self.donnees.taches.iter().find(|t| t.id == id) {
                Some(t) => self.vue_detail(t),
                None => self.vue_liste(),
            },
            Ecran::Liste => self.vue_liste(),
        }
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&self.donnees).ok()
    }

    fn load(&mut self, saved: &str) {
        if let Ok(donnees) = serde_json::from_str(saved) {
            self.donnees = donnees;
        }
    }

    fn theme(&self) -> Theme {
        // fond, surface, texte, bouton, texte du bouton
        let palette = |c: [u32; 5]| Palette {
            background: Color(c[0]),
            surface: Color(c[1]),
            text: Color(c[2]),
            accent: Color(c[3]),
            on_accent: Color(c[4]),
        };
        match self.donnees.ambiance {
            Ambiance::Soleil => Theme::default(),
            Ambiance::Ocean => Theme {
                light: palette([0x8fd6ee, 0xffffff, 0x06283d, 0x06407a, 0xffffff]),
                dark: palette([0x06283d, 0x041b2a, 0xeef8fc, 0x8fd6ee, 0x06283d]),
                radius: 14,
                font: Font::Sans,
            },
            Ambiance::Corail => Theme {
                light: palette([0xff9a80, 0xfff6f3, 0x2b1015, 0x7a1030, 0xffffff]),
                dark: palette([0x35121c, 0x220a11, 0xfff1ed, 0xff9a80, 0x2b1015]),
                radius: 30,
                font: Font::Serif,
            },
            Ambiance::Foret => Theme {
                light: palette([0x9bd48b, 0xffffff, 0x10291a, 0x14532d, 0xffffff]),
                dark: palette([0x10291a, 0x0a1c11, 0xf0f8ee, 0x9bd48b, 0x10291a]),
                radius: 6,
                font: Font::Sans,
            },
        }
    }
}

export_app!(Taches);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ajoute_ouvre_et_supprime() {
        let mut app = Taches::default();
        app.update(Msg::Saisir("  ".into()), &mut Ctx::default());
        app.update(Msg::Ajouter, &mut Ctx::default());
        assert_eq!(app.donnees.taches.len(), 2);
        app.update(Msg::Saisir("Acheter du pain".into()), &mut Ctx::default());
        app.update(Msg::Ajouter, &mut Ctx::default());
        assert_eq!(app.donnees.taches[2].titre, "Acheter du pain");
        assert!(app.saisie.is_empty());
        app.update(Msg::Ouvrir(2), &mut Ctx::default());
        app.update(Msg::ChangerNote("Deux baguettes".into()), &mut Ctx::default());
        assert_eq!(app.donnees.taches[2].note, "Deux baguettes");
        app.update(Msg::Supprimer(2), &mut Ctx::default());
        assert_eq!(app.donnees.taches.len(), 2);
        assert!(matches!(app.ecran, Ecran::Liste));
    }

    #[test]
    fn enregistre_et_recharge() {
        let mut app = Taches::default();
        app.creer("Été à Kinshasa");
        app.update(Msg::ChoisirAmbiance(Ambiance::Foret), &mut Ctx::default());
        let garde = app.save().unwrap();
        let mut neuve = Taches::default();
        neuve.load(&garde);
        assert_eq!(neuve.donnees.taches[2].titre, "Été à Kinshasa");
        assert_eq!(neuve.donnees.ambiance, Ambiance::Foret);
        neuve.load("données abîmées");
        assert_eq!(neuve.donnees.taches.len(), 3);
    }

    #[test]
    fn la_saisie_passe_par_le_runtime() {
        let mut rt = Runtime::<Taches>::default();
        let texte = "Été \"à\" Kinshasa";
        rt.input_buffer(texte.len()).copy_from_slice(texte.as_bytes());
        rt.input(0);
        rt.click(1);
        assert!(rt.json().contains("Été \\\"à\\\" Kinshasa"));
        rt.click(0); // identifiant d'une saisie : ignoré comme clic
    }
}
