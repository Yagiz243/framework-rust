//! Palabre : une messagerie par numéro de téléphone.
use discussion_types::*;
use p_rust::device::{self, Media, Notification, Photo, Position};
use p_rust::http::{Error, Request, Response};
use p_rust::live::Event;
use p_rust::*;
use serde::{Deserialize, Serialize};

const WEB: bool = cfg!(target_arch = "wasm32");

/// Adresse du serveur. Sur le web, c'est le serveur lui-même qui donne la page : rien à préciser.
const SERVEUR: &str = match option_env!("PALABRE_SERVEUR") {
    Some(adresse) => adresse,
    None if cfg!(target_arch = "wasm32") => "",
    None if cfg!(target_os = "android") => "http://10.0.2.2:3002",
    None => "http://localhost:3002",
};

#[derive(Default)]
struct Fil {
    avec: Option<Profil>,
    messages: Vec<Message>,
    saisie: String,
    /// Montre les boutons Photo, Vidéo, Position.
    joindre: bool,
    /// Durée du message vocal en cours.
    enregistre: Option<u32>,
    /// Nombre de fichiers en cours d'envoi.
    envois: u32,
    /// Photo regardée en grand.
    photo: Option<String>,
}

#[derive(Default)]
pub struct Palabre {
    session: Option<Session>,
    inscription: bool,
    numero: String,
    nom: String,
    mot_de_passe: String,
    attente: bool,
    erreur: Option<String>,
    /// Ce que dit le téléphone quand le serveur est injoignable.
    cause: String,
    en_ligne: bool,
    /// Palabre n'est pas à l'écran.
    cachee: bool,
    conversations: Vec<Conversation>,
    /// Page d'ajout par numéro.
    ajout: bool,
    recherche: String,
    trouve: Option<Profil>,
    fil: Option<Fil>,
    /// Qui écrit en ce moment, et combien d'attentes sont en cours pour l'effacer.
    ecrit: Vec<(String, u32)>,
    signale: bool,
    /// Messages à envoyer dès que la connexion revient.
    en_attente: Vec<(String, Contenu)>,
    push: Push,
    cle_push: Option<String>,
    /// Le navigateur prépare les notifications.
    activation: bool,
    /// L'inscription ou la connexion part dès que le serveur répond.
    a_valider: bool,
    /// On attend la réponse du serveur à « tu es là ? ».
    sonde: bool,
    essais: u32,
    /// L'inscription ou la connexion envoyée sans réponse : elle est peut-être arrivée quand même.
    sans_reponse: u32,
    /// Le serveur met du temps : on l'explique.
    lent: bool,
}

/// Les notifications quand Palabre est fermée.
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Push {
    #[default]
    Proposer,
    Actif,
    Refuse,
}

/// Ce qui reste sur le téléphone.
#[derive(Serialize, Deserialize)]
struct Sauvegarde {
    session: Option<Session>,
    push: Push,
}

#[derive(Clone)]
pub enum Msg {
    Numero(String),
    Nom(String),
    MotDePasse(String),
    Recherche(String),
    Texte(String),
    Basculer,
    Valider,
    Sonder,
    Soumettre,
    Sante(Result<String, Error>),
    Cause(String, Box<Msg>),
    Lent,
    Connecte(Result<Session, Error>),
    Quitter,
    Direct(Event),
    Reprendre,
    Conversations(Result<Vec<Conversation>, Error>),
    Ajouter,
    Chercher,
    Trouve(Result<Profil, Error>),
    Ouvrir(Profil),
    Messages(String, Result<Vec<Message>, Error>),
    Retour,
    Envoyer,
    Joindre,
    PrendrePhoto,
    ChoisirPhoto,
    ChoisirVideo,
    PhotoPrete(Result<Photo, device::Error>),
    VideoPrete(Result<Media, device::Error>),
    DonnerPosition,
    Localise(Result<Position, device::Error>),
    Enregistrer,
    EnregistrementLance(Result<(), device::Error>),
    Seconde,
    FinirVocal,
    AnnulerVocal,
    VocalPret(Result<Media, device::Error>),
    Depose { a: String, genre: Genre, resultat: Result<Depot, Error> },
    Voir(String),
    Carte(f64, f64),
    PlusEcrit(String),
    PeutSignaler,
    ClePush(Result<Option<String>, Error>),
    ActiverPush,
    PasDePush,
    Abonne(Result<String, device::Error>),
    AbonnementGarde(Result<String, Error>),
    Notifie,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Genre {
    Photo,
    Video,
    Audio(u32),
}

fn adresse_media(media: &str) -> String {
    format!("{SERVEUR}/media/{media}")
}

/// +243812345678 devient « +243 812 345 678 ».
fn lisible(numero: &str) -> String {
    let coupe = if numero.starts_with("+243") { 4 } else { 3.min(numero.len()) };
    let (indicatif, reste) = numero.split_at(coupe);
    let groupes: Vec<_> = reste.as_bytes().chunks(3).map(|g| String::from_utf8_lossy(g).into_owned()).collect();
    format!("{indicatif} {}", groupes.join(" "))
}

fn resume(contenu: &Contenu) -> String {
    match contenu {
        Contenu::Texte(t) => {
            let ligne = t.lines().next().unwrap_or_default();
            let court: String = ligne.chars().take(34).collect();
            if court.len() < t.len() { court + "…" } else { court }
        }
        Contenu::Photo { .. } => "📷 Photo".into(),
        Contenu::Audio { .. } => "🎤 Message vocal".into(),
        Contenu::Video { .. } => "🎬 Vidéo".into(),
        Contenu::Position { .. } => "📍 Position".into(),
    }
}

/// Deux bulles qui se répondent.
fn logo() -> Art {
    let point = |x: f32| Shape::ellipse(x, 47.0, 5.0, 5.0, 0x1c7fc0);
    Art {
        width: 180.0,
        height: 120.0,
        shapes: vec![
            Shape::path("M88 44 L150 44 C161 44 170 53 170 64 L170 82 C170 93 161 102 150 102 L148 102 L148 116 L130 102 L88 102 C77 102 68 93 68 82 L68 64 C68 53 77 44 88 44 Z", 0xffc94a),
            Shape::path("M34 12 L100 12 C113 12 122 21 122 34 L122 60 C122 73 113 82 100 82 L56 82 L36 98 L36 82 L34 82 C21 82 12 73 12 60 L12 34 C12 21 21 12 34 12 Z", 0xffffff),
            point(46.0),
            point(67.0),
            point(88.0),
        ],
    }
}

/// Sans réponse du serveur, le corps contient la raison donnée par le téléphone.
fn avec_cause(r: Response, suite: fn(Response) -> Msg) -> Msg {
    let cause = if r.status == 0 { r.body.clone() } else { String::new() };
    Msg::Cause(cause, Box::new(suite(r)))
}

impl Palabre {
    fn moi(&self) -> &str {
        self.session.as_ref().map_or("", |s| &s.moi.numero)
    }

    /// Le numéro de la personne dont la conversation est ouverte.
    fn ouvert(&self) -> Option<&str> {
        self.fil.as_ref()?.avec.as_ref().map(|p| p.numero.as_str())
    }

    fn rejoindre(&self, ctx: &mut Ctx<Msg>) {
        if self.session.is_some() {
            ctx.connect("direct", format!("{}/direct", SERVEUR.replacen("http", "ws", 1)), Msg::Direct);
        }
    }

    /// Un hébergement gratuit s'endort : cette petite demande le réveille.
    fn sonder(&mut self, ctx: &mut Ctx<Msg>) {
        self.sonde = true;
        ctx.send(Request::get(format!("{SERVEUR}/sante")), |r| avec_cause(r, |r| Msg::Sante(r.text())));
    }

    fn soumettre(&self, ctx: &mut Ctx<Msg>) {
        let (numero, mot_de_passe) = (self.numero.clone(), self.mot_de_passe.clone());
        let requete = if self.inscription {
            Request::post(format!("{SERVEUR}/inscription"))
                .json(&Inscription { numero, nom: self.nom.clone(), mot_de_passe })
        } else {
            Request::post(format!("{SERVEUR}/connexion")).json(&Connexion { numero, mot_de_passe })
        };
        ctx.send(requete, |r| avec_cause(r, |r| Msg::Connecte(r.json())));
    }

    fn requete(&self, r: Request) -> Request {
        r.bearer(self.session.as_ref().map_or("", |s| &s.jeton))
    }

    /// Tout recharger : on a pu manquer des messages pendant une coupure.
    fn charger(&self, ctx: &mut Ctx<Msg>) {
        ctx.send(self.requete(Request::get(format!("{SERVEUR}/conversations"))), |r| Msg::Conversations(r.json()));
        if let Some(numero) = self.ouvert().map(String::from) {
            let requete = self.requete(Request::get(format!("{SERVEUR}/messages/{numero}")));
            ctx.send(requete, |r| Msg::Messages(numero, r.json()));
        }
    }

    fn dire(&self, message: VersServeur, ctx: &mut Ctx<Msg>) {
        ctx.emit("direct", &message);
    }

    fn quitter(&mut self, raison: Option<String>, ctx: &mut Ctx<Msg>) {
        ctx.disconnect("direct");
        *self = Palabre { erreur: raison, push: self.push, ..Palabre::default() };
    }

    fn echec(&mut self, erreur: Error, ctx: &mut Ctx<Msg>) {
        self.erreur = Some(match erreur {
            Error::Status(401, _) if self.session.is_some() => {
                return self.quitter(Some("Ta session est terminée. Reconnecte-toi.".into()), ctx);
            }
            Error::Unreachable => "Serveur injoignable. Essaie un autre réseau : Wi-Fi ou données mobiles.".into(),
            Error::Status(413, _) => "Ce fichier est trop lourd : 16 Mo au plus.".into(),
            Error::Status(500.., _) | Error::Invalid(_) => "Le serveur a eu un problème.".into(),
            Error::Status(_, message) => message,
        });
    }

    fn refus(&mut self, erreur: device::Error) {
        self.erreur = match erreur {
            device::Error::Cancelled => None,
            device::Error::Denied => Some("Autorise l'accès dans les réglages pour continuer.".into()),
            _ => Some("Ton appareil ne peut pas le faire pour le moment.".into()),
        };
    }

    /// Envoie un fichier au serveur, puis le message qui le contient.
    fn deposer(&mut self, requete: Request, genre: Genre, ctx: &mut Ctx<Msg>) {
        if let Some(a) = self.ouvert().map(String::from) {
            if let Some(fil) = &mut self.fil {
                fil.envois += 1;
                fil.joindre = false;
            }
            self.erreur = None;
            ctx.send(self.requete(requete), move |r| Msg::Depose { a, genre, resultat: r.json() });
        }
    }

    fn envoyer(&mut self, a: String, contenu: Contenu, ctx: &mut Ctx<Msg>) {
        if self.en_ligne {
            self.dire(VersServeur::Envoyer { a, contenu }, ctx);
        } else {
            self.en_attente.push((a, contenu));
        }
    }

    fn abonner(&self, ctx: &mut Ctx<Msg>) {
        if let Some(cle) = &self.cle_push {
            ctx.subscribe_push(cle, Msg::Abonne);
        }
    }

    fn recevoir(&mut self, avec: Profil, m: Message, ctx: &mut Ctx<Msg>) {
        let ouvert = self.ouvert() == Some(&avec.numero);
        let de_lui = m.de == avec.numero && m.de != self.moi();
        self.ecrit.retain(|(n, _)| *n != m.de);
        if de_lui && ouvert {
            self.dire(VersServeur::Lu { de: avec.numero.clone() }, ctx);
        } else if de_lui {
            // Un numéro par personne : un nouveau message remplace l'ancien.
            let id = avec.numero.bytes().fold(7u32, |n, b| n.wrapping_mul(31).wrapping_add(b as u32)) & 0x7fff_ffff;
            // Sur le web, si on reçoit ceci, la page est à l'écran : pas besoin de notification.
            if !WEB {
                ctx.notify(Notification::new(id, &avec.nom, resume(&m.contenu)), |_| Msg::Notifie);
            }
            ctx.vibrate();
        }
        let ancienne = self.conversations.iter().position(|c| c.avec.numero == avec.numero);
        let ancienne = ancienne.map(|i| self.conversations.remove(i));
        let non_lus = if ouvert || !de_lui { 0 } else { ancienne.as_ref().map_or(0, |c| c.non_lus) + 1 };
        let en_ligne = de_lui || ancienne.is_some_and(|c| c.en_ligne) || m.etat >= Etat::Recu;
        if let (true, Some(fil)) = (ouvert, &mut self.fil) {
            if fil.messages.last().is_none_or(|d| d.id < m.id) {
                fil.messages.push(m.clone());
            }
        }
        self.conversations.insert(0, Conversation { avec, en_ligne, dernier: m, non_lus });
    }

    fn direct(&mut self, message: VersApp, ctx: &mut Ctx<Msg>) {
        match message {
            VersApp::Bienvenue => {
                self.en_ligne = true;
                self.erreur = None;
                for (a, contenu) in std::mem::take(&mut self.en_attente) {
                    self.envoyer(a, contenu, ctx);
                }
                self.charger(ctx);
                if WEB && self.cle_push.is_none() && self.push != Push::Refuse {
                    ctx.send(Request::get(format!("{SERVEUR}/push")), |r| Msg::ClePush(r.json()));
                }
            }
            VersApp::Message { avec, message } => self.recevoir(avec, message, ctx),
            VersApp::Etat { avec, etat } => {
                let moi = self.moi().to_string();
                let dernier = self.conversations.iter_mut().filter(|c| c.avec.numero == avec).map(|c| &mut c.dernier);
                let fil = self.fil.iter_mut().filter(|f| f.avec.as_ref().is_some_and(|p| p.numero == avec));
                for m in dernier.chain(fil.flat_map(|f| &mut f.messages)) {
                    if m.de == moi && m.etat < etat {
                        m.etat = etat;
                    }
                }
            }
            VersApp::Ecrit { de } => {
                match self.ecrit.iter_mut().find(|(n, _)| *n == de) {
                    Some((_, attentes)) => *attentes += 1,
                    None => self.ecrit.push((de.clone(), 1)),
                }
                ctx.after(4000, Msg::PlusEcrit(de));
            }
            VersApp::Present { numero, en_ligne } => {
                for c in self.conversations.iter_mut().filter(|c| c.avec.numero == numero) {
                    c.en_ligne = en_ligne;
                }
            }
            VersApp::Refuse(raison) if !self.en_ligne => self.quitter(Some(raison), ctx),
            VersApp::Refuse(raison) => self.erreur = Some(raison),
        }
    }

    fn montrer_erreur(&self, corps: &mut Vec<Widget<Msg>>) {
        corps.extend(self.erreur.as_ref().map(|e| text(e).style(Style::Error)));
    }

    fn vue_entree(&self) -> Widget<Msg> {
        let (titre, action, question, autre) = if self.inscription {
            ("Créer mon compte", "M'inscrire", "J'ai déjà un compte", "Choisis un mot de passe")
        } else {
            ("Me connecter", "Me connecter", "Créer un compte", "Ton mot de passe")
        };
        let mut corps = vec![
            text(titre).style(Style::Title),
            text_field("Numéro de téléphone", &self.numero)
                .placeholder("+243 812 345 678")
                .on_input(Msg::Numero),
        ];
        if self.inscription {
            corps.push(text_field("Nom", &self.nom).placeholder("Le nom que tes amis verront").on_input(Msg::Nom));
        }
        corps.push(
            text_field("Mot de passe", &self.mot_de_passe)
                .password()
                .placeholder(autre)
                .on_input(Msg::MotDePasse)
                .on_submit(Msg::Valider),
        );
        self.montrer_erreur(&mut corps);
        if self.erreur.is_some() && !self.cause.is_empty() {
            corps.push(text(format!("Détail : {}", self.cause)).style(Style::Caption));
        }
        if self.attente {
            corps.push(loading());
            if self.lent {
                let texte = "Le serveur met du temps à répondre. Garde Palabre ouverte, on réessaie.";
                corps.push(text(texte).center().animate(Animation::Fade));
            }
        } else {
            corps.push(button(action).primary().on_click(Msg::Valider));
            corps.push(button(question).on_click(Msg::Basculer));
        }
        screen("Palabre", corps).subtitle("Écris, parle et partage.").cover(logo())
    }

    fn vue_liste(&self, session: &Session) -> Widget<Msg> {
        let mut corps = Vec::new();
        self.montrer_erreur(&mut corps);
        if self.push == Push::Proposer && self.cle_push.is_some() {
            corps.push(card([
                text("Ne rate aucun message").style(Style::Heading),
                text("Reçois une notification même quand Palabre est fermée."),
                if self.activation {
                    loading()
                } else {
                    row([
                        button("Plus tard").on_click(Msg::PasDePush),
                        button("Activer").primary().on_click(Msg::ActiverPush),
                    ])
                },
            ]));
        }
        if self.conversations.is_empty() {
            corps.push(picture(logo()).height(150));
            corps.push(text("Aucune discussion").style(Style::Heading).center());
            corps.push(text("Ajoute un ami avec son numéro pour lui écrire.").center());
        }
        corps.extend(self.conversations.iter().map(|c| {
            let extrait = if self.ecrit.iter().any(|(n, _)| *n == c.avec.numero) {
                "écrit…".to_string()
            } else if c.dernier.de == self.moi() {
                format!("Toi : {}", resume(&c.dernier.contenu))
            } else {
                resume(&c.dernier.contenu)
            };
            let mut ligne = vec![
                avatar(&c.avec.nom),
                column([text(&c.avec.nom).style(Style::Heading), text(extrait).style(Style::Caption)]),
            ];
            if c.non_lus > 0 {
                ligne.push(tag(c.non_lus));
            }
            ligne.push(time(c.dernier.date));
            card([row(ligne)]).on_click(Msg::Ouvrir(c.avec.clone()))
        }));
        let etat = if self.en_ligne { format!("{}, en ligne", session.moi.nom) } else { "Connexion…".into() };
        screen("Discussions", corps)
            .subtitle(etat)
            .action(Icon::Logout, "Se déconnecter", Msg::Quitter)
            .footer([button("Ajouter un numéro").primary().on_click(Msg::Ajouter)])
    }

    fn vue_ajout(&self) -> Widget<Msg> {
        let mut chercher = button("Chercher").primary();
        if !self.recherche.trim().is_empty() && !self.attente {
            chercher = chercher.on_click(Msg::Chercher);
        }
        let mut corps = vec![
            text_field("Numéro de ton ami", &self.recherche)
                .placeholder("+243 812 345 678")
                .on_input(Msg::Recherche)
                .on_submit(Msg::Chercher),
            chercher,
        ];
        self.montrer_erreur(&mut corps);
        if self.attente {
            corps.push(loading());
        }
        if let Some(p) = &self.trouve {
            corps.push(card([
                row([
                    avatar(&p.nom),
                    column([text(&p.nom).style(Style::Heading), text(lisible(&p.numero)).style(Style::Caption)]),
                ]),
                button(format!("Écrire à {}", p.nom)).primary().on_click(Msg::Ouvrir(p.clone())),
            ]));
        }
        screen("Ajouter un ami", corps).on_back(Msg::Retour)
    }

    fn bulle(&self, m: &Message) -> Widget<Msg> {
        let mien = m.de == self.moi();
        let bulle = match &m.contenu {
            Contenu::Texte(t) => bubble(t, mien),
            Contenu::Photo { media } => bubble("", mien)
                .with([photo_at(adresse_media(media)).height(230).on_click(Msg::Voir(media.clone()))]),
            Contenu::Audio { media, secondes } => bubble("", mien).with([audio(adresse_media(media), *secondes)]),
            Contenu::Video { media } => bubble("", mien).with([video(adresse_media(media)).height(230)]),
            Contenu::Position { latitude, longitude } => bubble("", mien)
                .with([map(*latitude, *longitude).height(170).on_click(Msg::Carte(*latitude, *longitude))]),
        };
        bulle.at(m.date).status(if mien { m.etat as u8 } else { 0 })
    }

    fn vue_fil(&self, fil: &Fil, avec: &Profil) -> Widget<Msg> {
        if let Some(media) = &fil.photo {
            return screen("Photo", [photo_at(adresse_media(media)).height(560).whole()]).on_back(Msg::Retour);
        }
        let mut corps = Vec::new();
        if self.attente {
            corps.push(loading());
        } else if fil.messages.is_empty() {
            corps.push(text(format!("Dis bonjour à {} !", avec.nom)).center());
        }
        corps.extend(fil.messages.iter().map(|m| self.bulle(m)));
        if fil.envois > 0 {
            corps.push(text("Envoi du fichier…").style(Style::Caption).center());
        }
        self.montrer_erreur(&mut corps);

        let mut pied = Vec::new();
        if fil.joindre {
            pied.push(row([
                button("Photo").on_click(Msg::ChoisirPhoto),
                button("Appareil").on_click(Msg::PrendrePhoto),
            ]));
            pied.push(row([
                button("Vidéo").on_click(Msg::ChoisirVideo),
                button("Position").on_click(Msg::DonnerPosition),
            ]));
        }
        pied.push(match fil.enregistre {
            Some(s) => row([
                icon_button(Icon::Delete, "Annuler le message vocal").on_click(Msg::AnnulerVocal),
                text(format!("Enregistrement {}:{:02}", s / 60, s % 60)).style(Style::Heading).center(),
                icon_button(Icon::Send, "Envoyer le message vocal").primary().on_click(Msg::FinirVocal),
            ]),
            None => {
                let vide = fil.saisie.trim().is_empty();
                let mut droite = if vide {
                    icon_button(Icon::Mic, "Enregistrer un message vocal").primary()
                } else {
                    icon_button(Icon::Send, "Envoyer").primary()
                };
                if self.en_ligne {
                    droite = droite.on_click(if vide { Msg::Enregistrer } else { Msg::Envoyer });
                }
                let (icone, nom) =
                    if fil.joindre { (Icon::Close, "Fermer") } else { (Icon::Add, "Joindre un fichier") };
                row([
                    icon_button(icone, nom).on_click(Msg::Joindre),
                    text_field("", &fil.saisie)
                        .placeholder("Message")
                        .on_input(Msg::Texte)
                        .on_submit(Msg::Envoyer),
                    droite,
                ])
            }
        });
        let present = self.conversations.iter().any(|c| c.avec.numero == avec.numero && c.en_ligne);
        let etat = if !self.en_ligne {
            "Connexion…".to_string()
        } else if self.ecrit.iter().any(|(n, _)| *n == avec.numero) {
            "écrit…".to_string()
        } else if present {
            "en ligne".to_string()
        } else {
            lisible(&avec.numero)
        };
        screen(&avec.nom, corps).subtitle(etat).on_back(Msg::Retour).stick_to_bottom().footer(pied)
    }
}

impl App for Palabre {
    type Msg = Msg;

    fn start(&mut self, ctx: &mut Ctx<Msg>) {
        self.inscription = self.session.is_none();
        if self.inscription {
            self.sonder(ctx);
        }
        self.rejoindre(ctx);
    }

    /// Hors de l'écran, on se déconnecte : le serveur sait alors qu'il doit envoyer une notification.
    fn visible(&mut self, visible: bool, ctx: &mut Ctx<Msg>) {
        self.cachee = !visible;
        if visible {
            self.rejoindre(ctx);
        } else {
            ctx.disconnect("direct");
            self.en_ligne = false;
        }
    }

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Notifie => {}
            Msg::Numero(t) => self.numero = t,
            Msg::Nom(t) => self.nom = t,
            Msg::MotDePasse(t) => self.mot_de_passe = t,
            Msg::Recherche(t) => {
                self.recherche = t;
                self.trouve = None;
                self.erreur = None;
            }
            Msg::Basculer => {
                self.inscription = !self.inscription;
                self.erreur = None;
            }
            Msg::Valider => {
                if self.attente {
                    return;
                }
                if numero(&self.numero).is_none() {
                    self.erreur = Some("Vérifie le numéro, par exemple +243 812 345 678.".into());
                    return;
                }
                self.attente = true;
                self.erreur = None;
                self.a_valider = true;
                self.essais = 0;
                self.sans_reponse = 0;
                ctx.after(2500, Msg::Lent);
                if !self.sonde {
                    self.sonder(ctx);
                }
            }
            Msg::Cause(cause, suite) => {
                self.cause = cause;
                self.update(*suite, ctx);
            }
            Msg::Sonder => self.sonder(ctx),
            Msg::Soumettre => self.soumettre(ctx),
            Msg::Lent => self.lent = self.a_valider,
            // L'hébergeur peut répondre à la place du serveur : on attend bien « ok ».
            Msg::Sante(Ok(reponse)) if reponse.trim() == "ok" => {
                self.sonde = false;
                self.lent = false;
                if std::mem::take(&mut self.a_valider) {
                    self.soumettre(ctx);
                }
            }
            Msg::Sante(_) => {
                self.essais += 1;
                if self.essais < 8 {
                    ctx.after(3000, Msg::Sonder);
                    return;
                }
                self.sonde = false;
                self.lent = false;
                if std::mem::take(&mut self.a_valider) {
                    self.attente = false;
                    self.echec(Error::Unreachable, ctx);
                }
            }
            // Un réseau qui coupe : on renvoie, sans rien demander.
            Msg::Connecte(Err(Error::Unreachable)) if self.sans_reponse < 5 => {
                self.sans_reponse += 1;
                self.lent = true;
                ctx.after(2000, Msg::Soumettre);
            }
            // La première inscription était passée : il reste à se connecter.
            Msg::Connecte(Err(Error::Status(409, _))) if self.inscription && self.sans_reponse > 0 => {
                self.inscription = false;
                self.soumettre(ctx);
            }
            Msg::Connecte(Ok(session)) => {
                *self = Palabre { session: Some(session), push: self.push, ..Palabre::default() };
                self.rejoindre(ctx);
            }
            Msg::Quitter => {
                let requete = self.requete(Request::post(format!("{SERVEUR}/deconnexion")));
                ctx.send(requete, |_| Msg::Notifie);
                self.quitter(None, ctx);
            }
            Msg::Direct(Event::Open) => {
                if let Some(s) = &self.session {
                    self.dire(VersServeur::Entrer { jeton: s.jeton.clone() }, ctx);
                }
            }
            Msg::Direct(Event::Closed) => {
                self.en_ligne = false;
                ctx.after(3000, Msg::Reprendre);
            }
            Msg::Direct(evenement) => {
                if let Some(message) = evenement.json() {
                    self.direct(message, ctx);
                }
            }
            Msg::Reprendre => {
                if !self.en_ligne && !self.cachee {
                    self.rejoindre(ctx);
                }
            }
            Msg::ClePush(cle) => {
                self.cle_push = cle.ok().flatten();
                // L'abonnement peut changer avec le temps : on le redonne au serveur à chaque ouverture.
                if self.push == Push::Actif {
                    self.abonner(ctx);
                }
            }
            Msg::ActiverPush => {
                self.erreur = None;
                self.activation = true;
                self.abonner(ctx);
            }
            Msg::PasDePush => self.push = Push::Refuse,
            Msg::Abonne(Ok(abonnement)) => {
                let requete = Request { body: Some(abonnement), ..Request::post(format!("{SERVEUR}/push")) };
                let requete = self.requete(requete.header("Content-Type", "application/json"));
                ctx.send(requete, |r| Msg::AbonnementGarde(r.text()));
            }
            Msg::Abonne(Err(e)) => {
                self.push = Push::Proposer;
                self.activation = false;
                self.erreur = Some(match e {
                    device::Error::Denied => "Notifications bloquées. Autorise-les pour ce site dans les réglages du navigateur.",
                    _ => "Sur iPhone : touche Partager, puis « Sur l'écran d'accueil ». Ouvre Palabre avec sa nouvelle icône, connecte-toi et réessaie.",
                }.into());
            }
            Msg::AbonnementGarde(Ok(_)) => {
                self.push = Push::Actif;
                self.activation = false;
            }
            Msg::Conversations(Ok(liste)) => self.conversations = liste,
            Msg::Ajouter => {
                self.ajout = true;
                self.recherche.clear();
                self.trouve = None;
                self.erreur = None;
            }
            Msg::Chercher => match numero(&self.recherche) {
                Some(numero) => {
                    self.attente = true;
                    self.erreur = None;
                    let requete = self.requete(Request::get(format!("{SERVEUR}/profils/{numero}")));
                    ctx.send(requete, |r| Msg::Trouve(r.json()));
                }
                None => self.erreur = Some("Vérifie le numéro, par exemple +243 812 345 678.".into()),
            },
            Msg::Trouve(Ok(profil)) => {
                self.attente = false;
                self.trouve = Some(profil);
            }
            Msg::AbonnementGarde(Err(e)) | Msg::Connecte(Err(e)) | Msg::Trouve(Err(e)) | Msg::Conversations(Err(e)) => {
                self.attente = false;
                self.activation = false;
                self.lent = false;
                self.echec(e, ctx);
            }
            Msg::Ouvrir(profil) => {
                self.ajout = false;
                self.erreur = None;
                self.attente = true;
                for c in self.conversations.iter_mut().filter(|c| c.avec == profil) {
                    c.non_lus = 0;
                }
                self.dire(VersServeur::Lu { de: profil.numero.clone() }, ctx);
                self.fil = Some(Fil { avec: Some(profil), ..Fil::default() });
                self.charger(ctx);
            }
            Msg::Messages(numero, resultat) => {
                if self.ouvert() != Some(&numero) {
                    return;
                }
                self.attente = false;
                match (resultat, &mut self.fil) {
                    (Ok(mut messages), Some(fil)) => {
                        // Garde ce qui est arrivé en direct pendant le chargement.
                        let dernier = messages.last().map_or(0, |m| m.id);
                        messages.extend(fil.messages.drain(..).filter(|m| m.id > dernier));
                        fil.messages = messages;
                        self.dire(VersServeur::Lu { de: numero }, ctx);
                    }
                    (Err(e), _) => self.echec(e, ctx),
                    _ => {}
                }
            }
            Msg::Retour => {
                self.erreur = None;
                if let Some(fil) = &mut self.fil {
                    if fil.photo.take().is_some() {
                        return;
                    }
                    if fil.enregistre.is_some() {
                        ctx.cancel_recording();
                    }
                }
                self.fil = None;
                self.ajout = false;
                self.attente = false;
            }
            Msg::Texte(t) => {
                if let Some(fil) = &mut self.fil {
                    fil.saisie = t;
                }
                // Prévient l'autre personne, au plus une fois toutes les trois secondes.
                if let (false, Some(a)) = (self.signale, self.ouvert().map(String::from)) {
                    self.signale = true;
                    self.dire(VersServeur::Ecrit { a }, ctx);
                    ctx.after(3000, Msg::PeutSignaler);
                }
            }
            Msg::PeutSignaler => self.signale = false,
            Msg::PlusEcrit(numero) => {
                for (_, attentes) in self.ecrit.iter_mut().filter(|(n, _)| *n == numero) {
                    *attentes = attentes.saturating_sub(1);
                }
                self.ecrit.retain(|(_, attentes)| *attentes > 0);
            }
            Msg::Envoyer => {
                if !self.en_ligne {
                    return;
                }
                if let (Some(a), Some(fil)) = (self.ouvert().map(String::from), &mut self.fil) {
                    let texte = std::mem::take(&mut fil.saisie).trim().to_string();
                    if !texte.is_empty() {
                        self.erreur = None;
                        self.envoyer(a, Contenu::Texte(texte), ctx);
                    }
                }
            }
            Msg::Joindre => {
                if let Some(fil) = &mut self.fil {
                    fil.joindre = !fil.joindre;
                }
            }
            Msg::PrendrePhoto => ctx.take_photo(Msg::PhotoPrete),
            Msg::ChoisirPhoto => ctx.pick_photo(Msg::PhotoPrete),
            Msg::ChoisirVideo => ctx.pick_video(Msg::VideoPrete),
            Msg::PhotoPrete(Ok(p)) => {
                self.deposer(Request::post(format!("{SERVEUR}/media")).photo(&p), Genre::Photo, ctx);
            }
            Msg::VideoPrete(Ok(m)) => {
                self.deposer(Request::post(format!("{SERVEUR}/media")).media(&m), Genre::Video, ctx);
            }
            Msg::VocalPret(Ok(m)) => {
                let genre = Genre::Audio(m.seconds);
                self.deposer(Request::post(format!("{SERVEUR}/media")).media(&m), genre, ctx);
            }
            Msg::Depose { a, genre, resultat } => {
                if let Some(fil) = self.fil.as_mut() {
                    fil.envois = fil.envois.saturating_sub(1);
                }
                match resultat {
                    Ok(Depot { media }) => {
                        let contenu = match genre {
                            Genre::Photo => Contenu::Photo { media },
                            Genre::Video => Contenu::Video { media },
                            Genre::Audio(secondes) => Contenu::Audio { media, secondes },
                        };
                        self.envoyer(a, contenu, ctx);
                    }
                    Err(e) => self.echec(e, ctx),
                }
            }
            Msg::DonnerPosition => ctx.locate(Msg::Localise),
            Msg::Localise(Ok(p)) => {
                if let Some(a) = self.ouvert().map(String::from) {
                    self.envoyer(a, Contenu::Position { latitude: p.latitude, longitude: p.longitude }, ctx);
                }
                if let Some(fil) = &mut self.fil {
                    fil.joindre = false;
                }
            }
            Msg::Enregistrer => ctx.record(Msg::EnregistrementLance),
            Msg::EnregistrementLance(Ok(())) => match &mut self.fil {
                Some(fil) => {
                    fil.enregistre = Some(0);
                    ctx.after(1000, Msg::Seconde);
                }
                None => ctx.cancel_recording(),
            },
            Msg::Seconde => {
                if let Some(s) = self.fil.as_mut().and_then(|f| f.enregistre.as_mut()) {
                    *s += 1;
                    if *s >= 300 {
                        self.update(Msg::FinirVocal, ctx);
                    } else {
                        ctx.after(1000, Msg::Seconde);
                    }
                }
            }
            Msg::FinirVocal => {
                if self.fil.as_mut().and_then(|f| f.enregistre.take()).is_some() {
                    ctx.stop_recording(Msg::VocalPret);
                }
            }
            Msg::AnnulerVocal => {
                if self.fil.as_mut().and_then(|f| f.enregistre.take()).is_some() {
                    ctx.cancel_recording();
                }
            }
            Msg::PhotoPrete(Err(e))
            | Msg::VideoPrete(Err(e))
            | Msg::VocalPret(Err(e))
            | Msg::Localise(Err(e))
            | Msg::EnregistrementLance(Err(e)) => self.refus(e),
            Msg::Voir(media) => {
                if let Some(fil) = &mut self.fil {
                    fil.photo = Some(media);
                }
            }
            Msg::Carte(latitude, longitude) => {
                ctx.open(format!("geo:{latitude},{longitude}?q={latitude},{longitude}"));
            }
        }
    }

    fn view(&self) -> Widget<Msg> {
        let Some(session) = &self.session else { return self.vue_entree() };
        match &self.fil {
            Some(Fil { avec: Some(avec), .. }) => self.vue_fil(self.fil.as_ref().unwrap(), avec),
            _ if self.ajout => self.vue_ajout(),
            _ => self.vue_liste(session),
        }
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&Sauvegarde { session: self.session.clone(), push: self.push }).ok()
    }

    fn load(&mut self, saved: &str) {
        match serde_json::from_str::<Sauvegarde>(saved) {
            Ok(s) => (self.session, self.push) = (s.session, s.push),
            // La première version ne gardait que la session.
            Err(_) => self.session = serde_json::from_str(saved).unwrap_or_default(),
        }
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette {
                background: Color(0xedf7fe),
                surface: Color(0xffffff),
                text: Color(0x0b2233),
                accent: Color(0x62c0f7),
                on_accent: Color(0x05233a),
            },
            dark: Palette {
                background: Color(0x08131c),
                surface: Color(0x142433),
                text: Color(0xeaf5fc),
                accent: Color(0x7ccbff),
                on_accent: Color(0x05233a),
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

    const AWA: &str = "+243810000001";

    fn ben() -> Profil {
        Profil { numero: "+243810000002".into(), nom: "Ben".into() }
    }

    fn vide(ctx: &mut Ctx<Msg>) -> Device {
        ctx.answer_device(Response::new(0, "")).0
    }

    fn arrive(app: &mut Palabre, ctx: &mut Ctx<Msg>, message: VersApp) {
        let msg = ctx.event("direct", Event::Message(serde_json::to_string(&message).unwrap()));
        app.update(msg, ctx);
    }

    fn message(id: u64, de: &str, a: &str) -> VersApp {
        let contenu = Contenu::Texte(format!("n° {id}"));
        let message = Message { id, de: de.into(), a: a.into(), contenu, date: 0, etat: Etat::Envoye };
        VersApp::Message { avec: ben(), message }
    }

    fn en_ligne() -> (Palabre, Ctx<Msg>) {
        let (mut app, mut ctx) = (Palabre::default(), Ctx::default());
        app.load(&format!(r#"{{"moi":{{"numero":"{AWA}","nom":"Awa"}},"jeton":"abc"}}"#));
        app.start(&mut ctx);
        assert!(matches!(vide(&mut ctx), Device::Connect { .. }));
        app.update(ctx.event("direct", Event::Open), &mut ctx);
        assert!(matches!(vide(&mut ctx), Device::Emit { text, .. } if text.contains("abc")));
        arrive(&mut app, &mut ctx, VersApp::Bienvenue);
        assert!(app.en_ligne);
        ctx.answer(Response::new(200, "[]"));
        (app, ctx)
    }

    #[test]
    fn attend_le_reveil_du_serveur() {
        let (mut app, mut ctx) = (Palabre::default(), Ctx::default());
        app.start(&mut ctx);
        app.numero = "0810000001".into();
        app.update(Msg::Valider, &mut ctx);
        // Le serveur dort, puis l'hébergeur montre sa page d'attente, puis Palabre répond.
        let (_, msg) = ctx.answer(Response::new(0, ""));
        assert_eq!(vide(&mut ctx), Device::Wait(2500));
        app.update(msg, &mut ctx);
        app.update(Msg::Lent, &mut ctx);
        assert!(app.attente && app.lent && app.erreur.is_none());
        for (statut, corps) in [(200, "<html>"), (200, "ok")] {
            assert_eq!(vide(&mut ctx), Device::Wait(3000));
            app.update(Msg::Sonder, &mut ctx);
            let (_, msg) = ctx.answer(Response::new(statut, corps));
            app.update(msg, &mut ctx);
        }
        let (requete, msg) = ctx.answer(Response::new(409, "Ce numéro a déjà un compte."));
        assert!(requete.url.ends_with("/inscription"));
        app.update(msg, &mut ctx);
        assert!(!app.attente && app.erreur.is_some());
    }

    #[test]
    fn insiste_quand_le_reseau_coupe() {
        let (mut app, mut ctx) = (Palabre::default(), Ctx::default());
        app.start(&mut ctx);
        app.numero = "0810000001".into();
        app.update(Msg::Valider, &mut ctx);
        let (_, msg) = ctx.answer(Response::new(200, "ok"));
        vide(&mut ctx);
        app.update(msg, &mut ctx);
        // L'inscription arrive au serveur, mais sa réponse se perd.
        let (_, msg) = ctx.answer(Response::new(0, ""));
        app.update(msg, &mut ctx);
        assert!(app.attente && app.erreur.is_none());
        assert_eq!(vide(&mut ctx), Device::Wait(2000));
        app.update(Msg::Soumettre, &mut ctx);
        let (_, msg) = ctx.answer(Response::new(409, "déjà inscrit"));
        app.update(msg, &mut ctx);
        let (requete, _) = ctx.answer(Response::new(200, ""));
        assert!(requete.url.ends_with("/connexion"));
    }

    #[test]
    fn compte_les_messages_non_lus() {
        let (mut app, mut ctx) = en_ligne();
        for id in [1, 2] {
            arrive(&mut app, &mut ctx, message(id, &ben().numero, AWA));
            assert!(matches!(vide(&mut ctx), Device::Notify(n) if n.title == "Ben"));
            assert_eq!(vide(&mut ctx), Device::Vibrate);
        }
        assert_eq!(app.conversations[0].non_lus, 2);
        app.update(Msg::Ouvrir(ben()), &mut ctx);
        assert_eq!(app.conversations[0].non_lus, 0);
        assert!(matches!(vide(&mut ctx), Device::Emit { text, .. } if text.contains("Lu")));
        arrive(&mut app, &mut ctx, message(3, AWA, &ben().numero));
        arrive(&mut app, &mut ctx, VersApp::Etat { avec: ben().numero, etat: Etat::Lu });
        assert_eq!(app.fil.as_ref().unwrap().messages[0].etat, Etat::Lu);
    }

    #[test]
    fn envoie_un_message_vocal() {
        let (mut app, mut ctx) = en_ligne();
        app.update(Msg::Ouvrir(ben()), &mut ctx);
        vide(&mut ctx);
        ctx.answer(Response::new(200, "[]"));
        ctx.answer(Response::new(200, "[]"));
        app.update(Msg::Enregistrer, &mut ctx);
        let (_, msg) = ctx.answer_device(Response::new(200, "null"));
        app.update(msg.unwrap(), &mut ctx);
        app.update(Msg::FinirVocal, &mut ctx);
        assert_eq!(vide(&mut ctx), Device::Wait(1000));
        let (demande, msg) = ctx.answer_device(Response::new(200, r#"{"id":"a.m4a","mime":"audio/mp4","seconds":4}"#));
        assert_eq!(demande, Device::StopRecord);
        app.update(msg.unwrap(), &mut ctx);
        let (requete, msg) = ctx.answer(Response::new(200, r#"{"media":"x.m4a"}"#));
        assert!(requete.headers.iter().any(|(_, v)| v == "audio/mp4"));
        app.update(msg, &mut ctx);
        assert!(matches!(vide(&mut ctx), Device::Emit { text, .. } if text.contains(r#""secondes":4"#)));
    }

    #[test]
    fn envoie_plus_tard_ce_qui_n_a_pas_pu_partir() {
        let (mut app, mut ctx) = en_ligne();
        app.visible(false, &mut ctx);
        assert!(matches!(vide(&mut ctx), Device::Disconnect(_)));
        app.envoyer(ben().numero, Contenu::Texte("Plus tard".into()), &mut ctx);
        app.visible(true, &mut ctx);
        assert!(matches!(vide(&mut ctx), Device::Connect { .. }));
        arrive(&mut app, &mut ctx, VersApp::Bienvenue);
        assert!(matches!(vide(&mut ctx), Device::Emit { text, .. } if text.contains("Plus tard")));
    }

    #[test]
    fn ecrit_les_numeros() {
        assert_eq!(lisible("+243812345678"), "+243 812 345 678");
        assert_eq!(lisible("+33612345678"), "+33 612 345 678");
    }
}
