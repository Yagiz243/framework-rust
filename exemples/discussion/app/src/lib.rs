//! Palabre : une discussion en temps réel.
use comptes_types::{Identifiants, Session};
use discussion_types::{Message, VersApp, VersServeur};
use p_rust::device::{self, Notification};
use p_rust::http::{Error, Request};
use p_rust::live::Event;
use p_rust::*;

/// Adresse du serveur, sans `http` : la connexion en temps réel l'utilise aussi.
const SERVEUR: &str = match option_env!("DISCUSSION_SERVEUR") {
    Some(adresse) => adresse,
    None if cfg!(target_os = "android") => "http://10.0.2.2:3002",
    None => "http://localhost:3002",
};

#[derive(Default)]
pub struct Palabre {
    session: Option<Session>,
    nom: String,
    mot_de_passe: String,
    attente: bool,
    erreur: Option<String>,
    en_ligne: bool,
    /// Le dernier message de chaque conversation.
    conversations: Vec<Message>,
    recherche: String,
    /// La personne avec qui on parle, et les messages échangés.
    ouverte: Option<String>,
    messages: Vec<Message>,
    saisie: String,
}

#[derive(Clone)]
pub enum Msg {
    Nom(String),
    MotDePasse(String),
    SeConnecter,
    CreerCompte,
    Connecte(Result<Session, Error>),
    SeDeconnecter,
    Direct(Event),
    Reprendre,
    Conversations(Result<Vec<Message>, Error>),
    Recherche(String),
    Chercher,
    Trouve(Result<String, Error>),
    Ouvrir(String),
    Messages(String, Result<Vec<Message>, Error>),
    Fermer,
    Saisir(String),
    Envoyer,
    Notifie(Result<(), device::Error>),
    Ignorer,
}

/// Code un nom pour le mettre dans une adresse.
fn coder(nom: &str) -> String {
    nom.bytes()
        .map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

impl Palabre {
    fn moi(&self) -> &str {
        self.session.as_ref().map_or("", |s| &s.nom)
    }

    /// L'autre personne d'un message.
    fn autre<'a>(&self, m: &'a Message) -> &'a str {
        if m.de == self.moi() { &m.a } else { &m.de }
    }

    fn identifier(&mut self, chemin: &str, ctx: &mut Ctx<Msg>) {
        if self.attente {
            return;
        }
        self.attente = true;
        self.erreur = None;
        let identifiants =
            Identifiants { nom: self.nom.trim().to_string(), mot_de_passe: self.mot_de_passe.clone() };
        ctx.send(Request::post(format!("{SERVEUR}{chemin}")).json(&identifiants), |r| Msg::Connecte(r.json()));
    }

    fn rejoindre(&mut self, ctx: &mut Ctx<Msg>) {
        if self.session.is_some() {
            ctx.connect("direct", format!("{}/direct", SERVEUR.replacen("http", "ws", 1)), Msg::Direct);
        }
    }

    fn lire<T: serde::de::DeserializeOwned>(
        &self,
        chemin: String,
        ctx: &mut Ctx<Msg>,
        suite: impl FnOnce(Result<T, Error>) -> Msg + 'static,
    ) {
        if let Some(session) = &self.session {
            ctx.send(Request::get(format!("{SERVEUR}{chemin}")).bearer(&session.jeton), |r| suite(r.json()));
        }
    }

    fn charger_messages(&self, ctx: &mut Ctx<Msg>) {
        if let Some(nom) = self.ouverte.clone() {
            self.lire(format!("/messages/{}", coder(&nom)), ctx, |r| Msg::Messages(nom, r));
        }
    }

    /// Tout recharger : on a pu manquer des messages pendant une coupure.
    fn charger(&self, ctx: &mut Ctx<Msg>) {
        self.lire("/conversations".into(), ctx, Msg::Conversations);
        self.charger_messages(ctx);
    }

    fn quitter(&mut self, raison: &str, ctx: &mut Ctx<Msg>) {
        ctx.disconnect("direct");
        *self = Palabre { erreur: (!raison.is_empty()).then(|| raison.to_string()), ..Palabre::default() };
    }

    fn echec(&mut self, erreur: Error, ctx: &mut Ctx<Msg>) {
        self.erreur = Some(match erreur {
            Error::Status(401, _) if self.session.is_some() => {
                return self.quitter("Ta session est terminée. Reconnecte-toi.", ctx);
            }
            Error::Unreachable => "Serveur injoignable. Vérifie ta connexion.".into(),
            Error::Status(500.., _) | Error::Invalid(_) => "Le serveur a eu un problème.".into(),
            Error::Status(_, message) => message,
        });
    }

    fn recevoir(&mut self, m: Message, ctx: &mut Ctx<Msg>) {
        let autre = self.autre(&m).to_string();
        let ouverte = self.ouverte.as_ref() == Some(&autre);
        if m.de != self.moi() && !ouverte {
            // Un numéro par personne : un nouveau message remplace l'ancien.
            let numero = autre.bytes().fold(7u32, |n, b| n.wrapping_mul(31).wrapping_add(b as u32)) & 0x7fff_ffff;
            ctx.notify(Notification::new(numero, &autre, &m.texte), Msg::Notifie);
        }
        if ouverte && self.messages.last().is_none_or(|d| d.id < m.id) {
            self.messages.push(m.clone());
        }
        let anciennes = std::mem::take(&mut self.conversations);
        self.conversations = std::iter::once(m)
            .chain(anciennes.into_iter().filter(|c| self.autre(c) != autre))
            .collect();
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
        screen("Palabre", corps).subtitle("Parle avec tes amis.")
    }

    fn vue_liste(&self) -> Widget<Msg> {
        let mut chercher = icon_button(Icon::Add, "Commencer la discussion").primary();
        if !self.recherche.trim().is_empty() {
            chercher = chercher.on_click(Msg::Chercher);
        }
        let mut corps = vec![row([
            text_field("", &self.recherche)
                .icon(Icon::Search)
                .placeholder("Nom d'un ami")
                .on_input(Msg::Recherche)
                .on_submit(Msg::Chercher),
            chercher,
        ])];
        corps.extend(self.erreur.as_ref().map(|e| text(e).style(Style::Error)));
        if self.conversations.is_empty() {
            corps.push(text("Aucune discussion. Écris le nom d'un ami qui a un compte.").center());
        }
        corps.extend(self.conversations.iter().map(|m| {
            let autre = self.autre(m);
            let mut extrait: String = m.texte.lines().next().unwrap_or_default().chars().take(40).collect();
            if extrait.len() < m.texte.len() {
                extrait.push('…');
            }
            if m.de == self.moi() {
                extrait = format!("Toi : {extrait}");
            }
            card([row([
                avatar(autre),
                column([text(autre).style(Style::Heading), text(extrait).style(Style::Caption)]),
                time(m.date),
            ])])
            .on_click(Msg::Ouvrir(autre.to_string()))
        }));
        screen("Discussions", corps)
            .subtitle(self.etat_du_lien())
            .action(Icon::Logout, "Se déconnecter", Msg::SeDeconnecter)
    }

    fn etat_du_lien(&self) -> String {
        if self.en_ligne { format!("{}, en ligne", self.moi()) } else { "Connexion…".into() }
    }

    fn vue_discussion(&self, nom: &str) -> Widget<Msg> {
        let mut corps = Vec::new();
        if self.attente {
            corps.push(loading());
        } else if self.messages.is_empty() {
            corps.push(text(format!("Dis bonjour à {nom} !")).center());
        }
        corps.extend(self.messages.iter().map(|m| bubble(&m.texte, m.de == self.moi()).at(m.date)));
        corps.extend(self.erreur.as_ref().map(|e| text(e).style(Style::Error)));
        let mut envoyer = icon_button(Icon::Send, "Envoyer").primary();
        if self.en_ligne && !self.saisie.trim().is_empty() {
            envoyer = envoyer.on_click(Msg::Envoyer);
        }
        let ecran = screen(nom, corps)
            .on_back(Msg::Fermer)
            .stick_to_bottom()
            .footer([row([
                text_field("", &self.saisie)
                    .placeholder("Message")
                    .on_input(Msg::Saisir)
                    .on_submit(Msg::Envoyer),
                envoyer,
            ])]);
        if self.en_ligne { ecran } else { ecran.subtitle("Connexion…") }
    }
}

impl App for Palabre {
    type Msg = Msg;

    fn start(&mut self, ctx: &mut Ctx<Msg>) {
        self.rejoindre(ctx);
    }

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Nom(texte) => self.nom = texte,
            Msg::MotDePasse(texte) => self.mot_de_passe = texte,
            Msg::SeConnecter => self.identifier("/connexion", ctx),
            Msg::CreerCompte => self.identifier("/inscription", ctx),
            Msg::Connecte(Ok(session)) => {
                *self = Palabre { session: Some(session), ..Palabre::default() };
                self.rejoindre(ctx);
            }
            Msg::Connecte(Err(e)) => {
                self.attente = false;
                self.echec(e, ctx);
            }
            Msg::SeDeconnecter => {
                if let Some(session) = &self.session {
                    let requete = Request::post(format!("{SERVEUR}/deconnexion")).bearer(&session.jeton);
                    ctx.send(requete, |_| Msg::Ignorer);
                }
                self.quitter("", ctx);
            }
            Msg::Direct(Event::Open) => {
                if let Some(session) = &self.session {
                    ctx.emit("direct", &VersServeur::Entrer { jeton: session.jeton.clone() });
                }
            }
            Msg::Direct(Event::Closed) => {
                self.en_ligne = false;
                ctx.after(3000, Msg::Reprendre);
            }
            Msg::Direct(evenement) => match evenement.json() {
                Some(VersApp::Bienvenue) => {
                    self.en_ligne = true;
                    self.erreur = None;
                    self.charger(ctx);
                }
                Some(VersApp::Message(m)) => self.recevoir(m, ctx),
                Some(VersApp::Refuse(raison)) if !self.en_ligne => self.quitter(&raison, ctx),
                Some(VersApp::Refuse(raison)) => self.erreur = Some(raison),
                None => {}
            },
            Msg::Reprendre => {
                if !self.en_ligne {
                    self.rejoindre(ctx);
                }
            }
            Msg::Conversations(Ok(conversations)) => self.conversations = conversations,
            Msg::Conversations(Err(e)) => self.echec(e, ctx),
            Msg::Recherche(texte) => self.recherche = texte,
            Msg::Chercher => {
                let nom = self.recherche.trim().to_string();
                if !nom.is_empty() {
                    self.erreur = None;
                    self.lire(format!("/comptes/{}", coder(&nom)), ctx, Msg::Trouve);
                }
            }
            Msg::Trouve(Ok(nom)) => {
                self.recherche.clear();
                self.update(Msg::Ouvrir(nom), ctx);
            }
            Msg::Trouve(Err(e)) => self.echec(e, ctx),
            Msg::Ouvrir(nom) => {
                self.ouverte = Some(nom);
                self.messages.clear();
                self.saisie.clear();
                self.erreur = None;
                self.attente = true;
                self.charger_messages(ctx);
            }
            Msg::Messages(nom, resultat) => {
                if self.ouverte.as_ref() == Some(&nom) {
                    self.attente = false;
                    match resultat {
                        Ok(mut messages) => {
                            // Garde ce qui est arrivé en direct pendant le chargement.
                            let dernier = messages.last().map_or(0, |m| m.id);
                            messages.extend(self.messages.drain(..).filter(|m| m.id > dernier));
                            self.messages = messages;
                        }
                        Err(e) => self.echec(e, ctx),
                    }
                }
            }
            Msg::Fermer => {
                self.ouverte = None;
                self.attente = false;
                self.erreur = None;
            }
            Msg::Saisir(texte) => self.saisie = texte,
            Msg::Envoyer => {
                let texte = self.saisie.trim().to_string();
                if let (Some(a), true, false) = (&self.ouverte, self.en_ligne, texte.is_empty()) {
                    ctx.emit("direct", &VersServeur::Envoyer { a: a.clone(), texte });
                    self.saisie.clear();
                    self.erreur = None;
                }
            }
            // Un refus des notifications n'empêche pas de discuter.
            Msg::Notifie(_) | Msg::Ignorer => {}
        }
    }

    fn view(&self) -> Widget<Msg> {
        match (&self.session, &self.ouverte) {
            (None, _) => self.vue_connexion(),
            (_, Some(nom)) => self.vue_discussion(nom),
            _ => self.vue_liste(),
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
                background: Color(0xeef5f1),
                surface: Color(0xffffff),
                text: Color(0x10241c),
                accent: Color(0x0b6e4f),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x0b1512),
                surface: Color(0x18261f),
                text: Color(0xebf5f0),
                accent: Color(0x7fdcb8),
                on_accent: Color(0x05291d),
            },
            radius: 20,
            font: Font::Sans,
        }
    }
}

export_app!(Palabre);

#[cfg(test)]
mod tests {
    use super::*;
    use p_rust::device::Device;
    use p_rust::http::Response;

    fn message(id: i64, de: &str, a: &str) -> Event {
        let m = Message { id, de: de.into(), a: a.into(), texte: format!("n° {id}"), date: 0 };
        Event::Message(serde_json::to_string(&VersApp::Message(m)).unwrap())
    }

    fn en_ligne() -> (Palabre, Ctx<Msg>) {
        let (mut app, mut ctx) = (Palabre::default(), Ctx::default());
        app.load(r#"{"nom":"Awa","jeton":"abc"}"#);
        app.start(&mut ctx);
        assert!(matches!(ctx.answer_device(Response::new(0, "")).0, Device::Connect { .. }));
        app.update(ctx.event("direct", Event::Open), &mut ctx);
        assert!(matches!(ctx.answer_device(Response::new(0, "")).0, Device::Emit { text, .. } if text.contains("abc")));
        app.update(ctx.event("direct", Event::Message(r#""Bienvenue""#.into())), &mut ctx);
        assert!(app.en_ligne);
        (app, ctx)
    }

    #[test]
    fn range_les_messages_recus() {
        let (mut app, mut ctx) = en_ligne();
        app.update(ctx.event("direct", message(1, "Ben", "Awa")), &mut ctx);
        assert!(matches!(ctx.answer_device(Response::new(200, "null")).0, Device::Notify(n) if n.title == "Ben"));
        app.update(Msg::Ouvrir("Ben".into()), &mut ctx);
        app.update(ctx.event("direct", message(2, "Awa", "Ben")), &mut ctx);
        app.update(ctx.event("direct", message(3, "Zoé", "Awa")), &mut ctx);
        assert_eq!(app.messages.iter().map(|m| m.id).collect::<Vec<_>>(), [2]);
        assert_eq!(app.conversations.iter().map(|m| m.id).collect::<Vec<_>>(), [3, 2]);
    }

    #[test]
    fn reprend_apres_une_coupure() {
        let (mut app, mut ctx) = en_ligne();
        app.update(ctx.event("direct", Event::Closed), &mut ctx);
        assert!(!app.en_ligne);
        let (demande, msg) = ctx.answer_device(Response::new(200, ""));
        assert_eq!(demande, Device::Wait(3000));
        app.update(msg.unwrap(), &mut ctx);
        assert!(matches!(ctx.answer_device(Response::new(0, "")).0, Device::Connect { .. }));
    }
}
