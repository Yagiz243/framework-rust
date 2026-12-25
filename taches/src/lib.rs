use ui::*;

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
}

pub struct Taches {
    taches: Vec<Tache>,
    saisie: String,
    prochain_id: u32,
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
    Retour,
}

impl Default for Taches {
    fn default() -> Self {
        let mut app = Taches {
            taches: Vec::new(),
            saisie: String::new(),
            prochain_id: 0,
            ecran: Ecran::Liste,
        };
        app.creer("Faire marcher le compteur");
        app.creer("Essayer la liste de tâches");
        app.taches[0].faite = true;
        app
    }
}

impl Taches {
    fn creer(&mut self, titre: &str) {
        self.taches.push(Tache {
            id: self.prochain_id,
            titre: titre.to_string(),
            note: String::new(),
            faite: false,
        });
        self.prochain_id += 1;
    }

    fn ouverte(&mut self) -> Option<&mut Tache> {
        match self.ecran {
            Ecran::Detail(id) => self.taches.iter_mut().find(|t| t.id == id),
            Ecran::Liste => None,
        }
    }

    fn vue_liste(&self) -> Widget<Msg> {
        let reste = self.taches.iter().filter(|t| !t.faite).count();
        let resume = match (self.taches.len(), reste) {
            (0, _) => "Aucune tâche. Écris la première.".to_string(),
            (_, 0) => "Tout est fait.".to_string(),
            (_, n) => format!("{n} à faire"),
        };
        let mut ajouter = button("Ajouter").primary();
        if !self.saisie.trim().is_empty() {
            ajouter = ajouter.on_click(Msg::Ajouter);
        }
        let lignes: Vec<_> = self
            .taches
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
        ])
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

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Saisir(texte) => self.saisie = texte,
            Msg::Ajouter => {
                let titre = std::mem::take(&mut self.saisie);
                if !titre.trim().is_empty() {
                    self.creer(titre.trim());
                }
            }
            Msg::Cocher(id) => {
                if let Some(t) = self.taches.iter_mut().find(|t| t.id == id) {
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
                self.taches.retain(|t| t.id != id);
                self.ecran = Ecran::Liste;
            }
            Msg::Retour => self.ecran = Ecran::Liste,
        }
    }

    fn view(&self) -> Widget<Msg> {
        if let Ecran::Detail(id) = self.ecran {
            if let Some(t) = self.taches.iter().find(|t| t.id == id) {
                return self.vue_detail(t);
            }
        }
        self.vue_liste()
    }
}

export_app!(Taches);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ajoute_ouvre_et_supprime() {
        let mut app = Taches::default();
        app.update(Msg::Saisir("  ".into()));
        app.update(Msg::Ajouter);
        assert_eq!(app.taches.len(), 2);
        app.update(Msg::Saisir("Acheter du pain".into()));
        app.update(Msg::Ajouter);
        assert_eq!(app.taches[2].titre, "Acheter du pain");
        assert!(app.saisie.is_empty());
        app.update(Msg::Ouvrir(2));
        app.update(Msg::ChangerNote("Deux baguettes".into()));
        assert_eq!(app.taches[2].note, "Deux baguettes");
        app.update(Msg::Supprimer(2));
        assert_eq!(app.taches.len(), 2);
        assert!(matches!(app.ecran, Ecran::Liste));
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
