//! Carnet : une vraie connexion et des notes gardées sur un serveur.
use carnet_types::{Note, NouvelleNote};
use comptes_types::{Identifiants, Session};
use p_rust::http::{Error, Request, Response};
use p_rust::*;

/// Adresse du serveur. Pour un vrai serveur : `CARNET_SERVEUR=https://… p-rust build android`.
const SERVEUR: &str = match option_env!("CARNET_SERVEUR") {
    Some(adresse) => adresse,
    // L'émulateur Android voit l'ordinateur à l'adresse 10.0.2.2.
    None if cfg!(target_os = "android") => "http://10.0.2.2:3000",
    None => "http://localhost:3000",
};

#[derive(Default)]
pub struct Carnet {
    session: Option<Session>,
    nom: String,
    mot_de_passe: String,
    notes: Vec<Note>,
    saisie: String,
    attente: bool,
    erreur: Option<String>,
}

#[derive(Clone)]
pub enum Msg {
    Nom(String),
    MotDePasse(String),
    SeConnecter,
    CreerCompte,
    Connecte(Result<Session, Error>),
    SeDeconnecter,
    Actualiser,
    Notes(Result<Vec<Note>, Error>),
    Saisir(String),
    Ajouter,
    Ajoutee(Result<Note, Error>),
    Supprimer(i64),
    Supprimee(i64, Result<String, Error>),
    Ignorer,
}

impl Carnet {
    fn identifier(&mut self, chemin: &str, ctx: &mut Ctx<Msg>) {
        if self.attente {
            return;
        }
        self.attente = true;
        self.erreur = None;
        let identifiants = Identifiants {
            nom: self.nom.trim().to_string(),
            mot_de_passe: self.mot_de_passe.clone(),
        };
        ctx.send(Request::post(format!("{SERVEUR}{chemin}")).json(&identifiants), |r| {
            Msg::Connecte(r.json())
        });
    }

    fn charger(&mut self, ctx: &mut Ctx<Msg>) {
        if let Some(session) = &self.session {
            self.attente = true;
            let requete = Request::get(format!("{SERVEUR}/notes")).bearer(&session.jeton);
            ctx.send(requete, |r| Msg::Notes(r.json()));
        }
    }

    fn echec(&mut self, erreur: Error) {
        self.erreur = Some(match erreur {
            Error::Unreachable => "Serveur injoignable. Vérifie ta connexion.".into(),
            // Le jeton n'est plus valable : retour à la connexion.
            Error::Status(401, _) if self.session.is_some() => {
                *self = Carnet::default();
                "Ta session est terminée. Reconnecte-toi.".into()
            }
            Error::Status(500.., _) | Error::Invalid(_) => "Le serveur a eu un problème.".into(),
            Error::Status(_, message) => message,
        });
    }

    fn vue_connexion(&self) -> Widget<Msg> {
        let mut corps = vec![
            text("Connecte-toi, ou crée un compte avec le même formulaire."),
            text_field("Nom", &self.nom).placeholder("Ton nom").on_input(Msg::Nom),
            text_field("Mot de passe", &self.mot_de_passe)
                .password()
                .placeholder("8 caractères ou plus")
                .on_input(Msg::MotDePasse)
                .on_submit(Msg::SeConnecter),
        ];
        corps.extend(self.erreur.as_ref().map(|e| text(e).style(Style::Error)));
        if self.attente {
            corps.push(loading());
        } else {
            corps.push(button("Se connecter").primary().on_click(Msg::SeConnecter));
            corps.push(button("Créer un compte").on_click(Msg::CreerCompte));
        }
        screen("Carnet", corps).subtitle("Tes notes, gardées sur le serveur.")
    }

    fn vue_notes(&self, session: &Session) -> Widget<Msg> {
        let mut ajouter = button("Ajouter").primary();
        if !self.saisie.trim().is_empty() && !self.attente {
            ajouter = ajouter.on_click(Msg::Ajouter);
        }
        let mut corps = vec![
            text_field("Nouvelle note", &self.saisie)
                .on_input(Msg::Saisir)
                .on_submit(Msg::Ajouter),
            ajouter,
        ];
        corps.extend(self.erreur.as_ref().map(|e| text(e).style(Style::Error)));
        if self.attente {
            corps.push(loading());
        } else if self.notes.is_empty() {
            corps.push(text("Aucune note pour le moment.").center());
        }
        corps.extend(self.notes.iter().map(|note| {
            card([text(&note.texte), button("Supprimer").on_click(Msg::Supprimer(note.id))])
        }));
        corps.push(button("Actualiser").on_click(Msg::Actualiser));
        screen("Mes notes", corps)
            .subtitle(format!("Compte : {}", session.nom))
            .action(Icon::Logout, "Se déconnecter", Msg::SeDeconnecter)
    }
}

impl App for Carnet {
    type Msg = Msg;

    fn start(&mut self, ctx: &mut Ctx<Msg>) {
        self.charger(ctx);
    }

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Nom(texte) => self.nom = texte,
            Msg::MotDePasse(texte) => self.mot_de_passe = texte,
            Msg::SeConnecter => self.identifier("/connexion", ctx),
            Msg::CreerCompte => self.identifier("/inscription", ctx),
            Msg::Connecte(resultat) => {
                self.attente = false;
                match resultat {
                    Ok(session) => {
                        *self = Carnet { session: Some(session), ..Carnet::default() };
                        self.charger(ctx);
                    }
                    Err(e) => self.echec(e),
                }
            }
            Msg::SeDeconnecter => {
                if let Some(session) = &self.session {
                    let requete = Request::post(format!("{SERVEUR}/deconnexion")).bearer(&session.jeton);
                    ctx.send(requete, |_| Msg::Ignorer);
                }
                *self = Carnet::default();
            }
            Msg::Actualiser => {
                self.erreur = None;
                self.charger(ctx);
            }
            Msg::Notes(resultat) => {
                self.attente = false;
                match resultat {
                    Ok(notes) => self.notes = notes,
                    Err(e) => self.echec(e),
                }
            }
            Msg::Saisir(texte) => self.saisie = texte,
            Msg::Ajouter => {
                let texte = self.saisie.trim().to_string();
                if let (Some(session), false, false) = (&self.session, texte.is_empty(), self.attente) {
                    let requete = Request::post(format!("{SERVEUR}/notes"))
                        .bearer(&session.jeton)
                        .json(&NouvelleNote { texte });
                    ctx.send(requete, |r| Msg::Ajoutee(r.json()));
                    self.attente = true;
                    self.erreur = None;
                }
            }
            Msg::Ajoutee(resultat) => {
                self.attente = false;
                match resultat {
                    Ok(note) => {
                        self.notes.insert(0, note);
                        self.saisie.clear();
                    }
                    Err(e) => self.echec(e),
                }
            }
            Msg::Supprimer(id) => {
                if let Some(session) = &self.session {
                    let requete = Request::delete(format!("{SERVEUR}/notes/{id}")).bearer(&session.jeton);
                    ctx.send(requete, move |r: Response| Msg::Supprimee(id, r.text()));
                }
            }
            Msg::Supprimee(id, resultat) => match resultat {
                Ok(_) => self.notes.retain(|n| n.id != id),
                Err(e) => self.echec(e),
            },
            Msg::Ignorer => {}
        }
    }

    fn view(&self) -> Widget<Msg> {
        match &self.session {
            Some(session) => self.vue_notes(session),
            None => self.vue_connexion(),
        }
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&self.session).ok()
    }

    fn load(&mut self, saved: &str) {
        self.session = serde_json::from_str(saved).unwrap_or_default();
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette {
                background: Color(0xf3f5fb),
                surface: Color(0xffffff),
                text: Color(0x131a2e),
                accent: Color(0x1d3a8a),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x0c1120),
                surface: Color(0x182036),
                text: Color(0xeef1fa),
                accent: Color(0xa3bcff),
                on_accent: Color(0x0a1b4d),
            },
            radius: 18,
            font: Font::Sans,
        }
    }
}

export_app!(Carnet);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_connecte_puis_perd_sa_session() {
        let (mut app, mut ctx) = (Carnet::default(), Ctx::default());
        app.update(Msg::Nom("Awa".into()), &mut ctx);
        app.update(Msg::MotDePasse("motdepasse".into()), &mut ctx);
        app.update(Msg::SeConnecter, &mut ctx);
        let (requete, msg) = ctx.answer(Response::new(200, r#"{"nom":"Awa","jeton":"abc"}"#));
        assert!(requete.url.ends_with("/connexion"));
        app.update(msg, &mut ctx);
        assert!(app.mot_de_passe.is_empty());
        let (requete, msg) = ctx.answer(Response::new(200, r#"[{"id":1,"texte":"Pain"}]"#));
        assert_eq!(requete.headers[0].1, "Bearer abc");
        app.update(msg, &mut ctx);
        assert_eq!(app.notes.len(), 1);
        app.update(Msg::Actualiser, &mut ctx);
        let (_, msg) = ctx.answer(Response::new(401, ""));
        app.update(msg, &mut ctx);
        assert!(app.session.is_none() && app.erreur.is_some());
    }
}
