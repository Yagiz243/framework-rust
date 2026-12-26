//! Vitrine : les composants d'un réseau social. Le fil se balaie, les vidéos se lancent seules,
//! les stories avancent, les messages se citent.
use p_rust::*;

/// Où sont les images. `VITRINE=http://localhost:3088` les prend sur ta machine.
const IMAGES: &str = match option_env!("VITRINE") {
    Some(adresse) => adresse,
    None => "https://raw.githubusercontent.com/Yagiz243/framework-rust/main/exemples/vitrine/images",
};

const COEUR: Icon = Icon::Path("~M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5");
const POINTS: Icon = Icon::Path("M5 10a2 2 0 1 0 0 4 2 2 0 0 0 0-4zm7 0a2 2 0 1 0 0 4 2 2 0 0 0 0-4zm7 0a2 2 0 1 0 0 4 2 2 0 0 0 0-4z");
const GENS: [&str; 5] = ["Awa Décor", "Studio Baobab", "Naïma Photo", "Chez Tonton", "DJ Kasaï"];
const LIEUX: [(f64, f64); 5] = [(-4.325, 15.322), (-4.35, 15.27), (-4.31, 15.29), (-4.39, 15.31), (-4.34, 15.35)];

#[derive(Default)]
pub struct Vitrine {
    page: usize,
    onglet: usize,
    aimes: Vec<usize>,
    ouvert: Option<Ouvert>,
    options: bool,
    avis: String,
    jour: Option<usize>,
    repere: usize,
    texte: String,
    cite: bool,
    envoyes: Vec<String>,
    fichier: String,
    suppression: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Ouvert {
    Story(usize),
    Discussion,
    Post(usize),
}

#[derive(Clone)]
pub enum Msg {
    Page(usize),
    Onglet(usize),
    Aimer(usize),
    Story(Option<usize>),
    Post(usize),
    Discussion,
    Retour,
    Options(bool),
    Avis(&'static str),
    Effacer,
    Jour(usize),
    Repere(usize),
    Texte(String),
    Citer(bool),
    Envoyer,
    Document,
    Choisi(Result<device::Media, device::Error>),
    Supprimer(bool),
    Rafraichir,
}

fn image(n: usize) -> String {
    format!("{IMAGES}/{}.jpg", n % 6 + 1)
}

impl App for Vitrine {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Page(n) => self.page = n,
            Msg::Onglet(n) => self.onglet = n,
            Msg::Aimer(n) => match self.aimes.iter().position(|a| *a == n) {
                Some(i) => {
                    self.aimes.remove(i);
                }
                None => self.aimes.push(n),
            },
            Msg::Story(n) => self.ouvert = n.filter(|n| *n < GENS.len()).map(Ouvert::Story),
            Msg::Post(n) => self.ouvert = Some(Ouvert::Post(n)),
            Msg::Discussion => self.ouvert = Some(Ouvert::Discussion),
            Msg::Retour => self.ouvert = None,
            Msg::Options(oui) => self.options = oui,
            Msg::Avis(texte) => {
                self.options = false;
                self.avis = texte.into();
                ctx.after(2500, Msg::Effacer);
            }
            Msg::Effacer => self.avis.clear(),
            Msg::Jour(n) => self.jour = Some(n),
            Msg::Repere(n) => self.repere = n,
            Msg::Texte(texte) => self.texte = texte,
            Msg::Citer(oui) => {
                self.cite = oui;
                self.options = false;
            }
            Msg::Envoyer => {
                if !self.texte.trim().is_empty() {
                    self.envoyes.push(std::mem::take(&mut self.texte));
                }
            }
            Msg::Document => {
                self.options = false;
                ctx.pick_file(Msg::Choisi);
            }
            Msg::Choisi(Ok(document)) => self.fichier = document.name,
            Msg::Choisi(Err(_)) => {}
            Msg::Supprimer(oui) => self.suppression = oui,
            Msg::Rafraichir => {}
        }
    }

    fn view(&self) -> Widget<Msg> {
        let ecran = match self.ouvert {
            Some(Ouvert::Story(n)) => return self.story(n),
            Some(Ouvert::Discussion) => return self.discussion(),
            Some(Ouvert::Post(n)) => screen("Publication", [self.publication(n)]).on_back(Msg::Retour),
            None => match self.page {
                0 => self.fil(),
                1 => self.carte(),
                2 => self.messages(),
                _ => self.profil(),
            },
        };
        let noms = [("Accueil", Icon::Home), ("Carte", Icon::Place), ("Messages", Icon::Chat), ("Profil", Icon::Person)];
        let onglets = noms.into_iter().enumerate().map(|(i, (nom, icone))| {
            let t = tab(nom, icone, self.page == i && self.ouvert.is_none(), Msg::Page(i));
            if i == 2 { t.badge(2) } else { t }
        });
        let ecran = ecran.tabs(onglets.collect::<Vec<_>>());
        let ecran = if self.avis.is_empty() { ecran } else { ecran.notice(&self.avis) };
        if self.options { ecran.sheet(self.menu(), Msg::Options(false)) } else { ecran }
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette { background: Color(0xf4f6f3), surface: Color(0xffffff), text: Color(0x18231f), accent: Color(0x2f5d50), on_accent: Color(0xffffff) },
            dark: Palette { background: Color(0x101614), surface: Color(0x19211e), text: Color(0xf1f5f2), accent: Color(0x8fd0b8), on_accent: Color(0x10211b) },
            radius: 20,
            font: Font::Sans,
        }
    }

    fn look(&self) -> Look {
        Look { pill: true, glass: true, outline: true, compact: true, button: Some((Color(0x2f7a65), Color(0xffffff))), ..Default::default() }
    }
}

impl Vitrine {
    fn fil(&self) -> Widget<Msg> {
        let noms = ["Fil", "Vidéos", "Galerie", "Agenda"];
        // Un seul mot, `swipe`, et la page se balaie d'un onglet à l'autre.
        let onglets = chips(noms.iter().enumerate().map(|(i, n)| chip(n, self.onglet == i, Msg::Onglet(i))).collect::<Vec<_>>()).lines().swipe();
        let mut corps = vec![onglets];
        match self.onglet {
            0 => {
                let rond = |(i, nom): (usize, &&str)| {
                    let photo = photo_at(if i == 3 { String::new() } else { image(i) }).size(60).round().fallback(nom).ring(i != 2);
                    column([photo.on_click(Msg::Story(Some(i))), text(nom).style(Style::Caption).center().small().one_line()])
                };
                corps.push(strip(74, GENS.iter().enumerate().map(rond).collect::<Vec<_>>()));
                for n in 0..5 {
                    corps.push(self.publication(n));
                    corps.push(divider());
                }
            }
            1 => {
                let film = |(n, src): (usize, &str)| {
                    reel(format!("{IMAGES}/{src}.mp4"))
                        .with([text(GENS[n]).style(Style::Heading).verified(true), text("Une vidéo par écran, le son en haut à droite.").max_lines(2)])
                        .on_double(Msg::Aimer(10 + n))
                        .action(COEUR, "128", self.aimes.contains(&(10 + n)), Msg::Aimer(10 + n))
                        .action(POINTS, "Plus", false, Msg::Options(true))
                };
                corps.push(reels(["un", "deux"].into_iter().enumerate().map(film).collect::<Vec<_>>()));
            }
            2 => corps.push(grid((0..9).map(|n| photo_at(image(n)).ratio(1.0, 1.0).on_click(Msg::Post(n % 5))).collect::<Vec<_>>()).columns(3).tight()),
            _ => {
                let jours = (0..31).map(|n| match n {
                    n if self.jour == Some(n) => (DayLook::Selected, Some(Msg::Jour(n))),
                    0..=8 => (DayLook::Past, None),
                    12 | 13 | 20 => (DayLook::Closed, None),
                    n if n % 3 == 0 => (DayLook::Free, Some(Msg::Jour(n))),
                    _ => (DayLook::Plain, Some(Msg::Jour(n))),
                });
                corps.push(card([calendar("Janvier 2027", 4, jours).arrows(None, Some(Msg::Avis("Mois suivant")))]));
                corps.push(card([
                    text("Vues de la page").style(Style::Heading),
                    curve([3.0, 5.0, 4.0, 9.0, 12.0, 10.0, 18.0, 16.0, 24.0], "1 déc.", "31 déc."),
                ]));
            }
        }
        let tete = vec![text("Vitrine"), icon_button(Icon::Bell, "Notifications").plain().dot(3).on_click(Msg::Avis("Rien de neuf"))];
        let ecran = screen("Accueil", corps).header(tete).on_refresh(Msg::Rafraichir);
        // Dans les vidéos, le bouton rond cacherait les actions.
        if self.onglet == 1 { ecran } else { ecran.floating(Icon::Add, "Créer", Msg::Options(true)) }
    }

    fn publication(&self, n: usize) -> Widget<Msg> {
        let aime = self.aimes.contains(&n);
        let badges = [Color(0xb8892a), Color(0x1d8fe0), Color(0x7a4fd0)].into_iter().take(n % 4);
        let tete = row([
            photo_at(image(n)).size(40).round().fallback(GENS[n]),
            column([text(GENS[n]).style(Style::Heading).one_line().badges(badges), text("Kinshasa · il y a 2 h").style(Style::Caption)]),
            button("Suivre").small().plain().accent().on_click(Msg::Avis("Tu suis cette page")),
            icon_button(POINTS, "Plus").small().plain().on_click(Msg::Options(true)),
        ]);
        let vue = match n {
            1 => video(format!("{IMAGES}/un.mp4")).ratio(4.0, 5.0).quiet().on_click(Msg::Onglet(1)).on_double(Msg::Aimer(n)),
            2 => strip(0, (0..3).map(|i| photo_at(image(n + i)).ratio(4.0, 5.0)).collect::<Vec<_>>()).paged(),
            _ => photo_at(image(n + 2)).ratio(4.0, 5.0).on_click(Msg::Post(n)).on_double(Msg::Aimer(n)),
        };
        card([
            tete,
            vue,
            row([
                icon_button(COEUR, "J'aime").plain().small().count(if aime { "129" } else { "128" }).active(aime).on_click(Msg::Aimer(n)),
                icon_button(Icon::Chat, "Commenter").plain().small().count("12").on_click(Msg::Post(n)),
            ]),
            text("Une journée de préparation, et la salle est prête.").max_lines(2).on_click(Msg::Post(n)),
            people((0..3).map(|i| (Some(image(i)), GENS[i].to_string())), "avec Awa, Studio Baobab et 1 autre").on_click(Msg::Avis("Trois personnes")),
        ])
        .flat()
    }

    fn story(&self, n: usize) -> Widget<Msg> {
        let precedente = Msg::Story(Some(n.saturating_sub(1)));
        let page = StoryPage {
            count: GENS.len(),
            index: n,
            seconds: 5.0,
            photo: (n != 2).then(|| image(n)),
            video: None,
            text: if n == 2 { "Une story avec seulement du texte.".into() } else { "Les coulisses du jour".into() },
            background: Color(0x2f5d50),
            next: Msg::Story(Some(n + 1)),
            previous: precedente,
            top: vec![row([
                photo_at(image(n)).size(36).round().fallback(GENS[n]),
                text(GENS[n]).style(Style::Heading).one_line(),
                icon_button(Icon::Close, "Fermer").plain().on_click(Msg::Retour),
            ])],
            bottom: vec![],
        };
        screen("Story", [story(page)]).on_back(Msg::Retour)
    }

    fn carte(&self) -> Widget<Msg> {
        let points = GENS.iter().zip(LIEUX).enumerate().map(|(i, (nom, (lat, lon)))| pin(lat, lon, nom, self.repere == i, Msg::Repere(i)));
        let filtres = ["Tous", "Photo", "Musique", "Décoration", "Cuisine"].iter().enumerate();
        screen(
            "Carte",
            [
                search_bar("Que cherches-tu ?", "Kinshasa · toutes dates").on_click(Msg::Avis("Recherche")),
                chips(filtres.map(|(i, n)| chip(n, i == 0, Msg::Avis("Filtre"))).collect::<Vec<_>>()),
                pin_map(points.collect::<Vec<_>>()).height(360),
                text(GENS[self.repere]).style(Style::Heading).verified(true),
            ],
        )
    }

    fn messages(&self) -> Widget<Msg> {
        let ligne = |(i, nom): (usize, &&str)| {
            card([row([
                photo_at(image(i)).size(48).round().fallback(nom),
                column([text(nom).style(Style::Heading).one_line(), text("Vous : à samedi !").style(Style::Caption).one_line()]),
                tag(if i == 0 { "2" } else { "lu" }),
            ])])
            .flat()
            .on_click(Msg::Discussion)
        };
        screen("Messages", GENS.iter().enumerate().map(ligne).collect::<Vec<_>>())
    }

    fn discussion(&self) -> Widget<Msg> {
        let heure = now() - 3600;
        let mut corps = vec![
            bubble("Bonjour à tous, on se retrouve où ?", false).at(heure).from("Awa", Some(&image(0)), true, false),
            bubble("Devant la salle, à 14 h.", false).at(heure).from("Awa", Some(&image(0)), false, true),
            bubble("Parfait, j'apporte les fleurs.", true).at(heure).status(3).quote("Awa", "Devant la salle, à 14 h.").note("modifié").on_long(Msg::Options(true)),
            bubble("Message supprimé", false).at(heure).from("Kasaï", None, true, true).faded(),
            bubble("Et la musique ?", true).at(heure).status(2).highlight(true).on_long(Msg::Options(true)),
        ];
        corps.extend(self.envoyes.iter().map(|t| bubble(t, true).at(now()).status(1)));
        let mut pied = Vec::new();
        if self.cite {
            pied.push(row([text("Réponse à Awa").style(Style::Caption), icon_button(Icon::Close, "Annuler").small().plain().on_click(Msg::Citer(false))]));
        }
        pied.push(row([
            icon_button(Icon::Add, "Joindre").on_click(Msg::Options(true)),
            text_field("", &self.texte).placeholder("Message").on_input(Msg::Texte).on_submit(Msg::Envoyer),
            icon_button(Icon::Send, "Envoyer").primary().on_click(Msg::Envoyer),
        ]));
        let ecran = screen("Équipe du samedi", corps).subtitle("Awa écrit…").on_back(Msg::Retour).footer(pied).stick_to_bottom();
        if self.options { ecran.sheet(self.menu(), Msg::Options(false)) } else { ecran }
    }

    fn profil(&self) -> Widget<Msg> {
        let mut corps = vec![
            banner(Some(&image(3)), Some(&image(0)), GENS[0]),
            text(GENS[0]).style(Style::Title).badges([Color(0xb8892a), Color(0x1d8fe0)]),
            text("Décoration et fleurs").style(Style::Caption).eyebrow(),
            wrap([
                tag("Certifiée").tint(Color(0xb8892a)),
                tag("Identité vérifiée").tint(Color(0x1d8fe0)),
                tag("Répond en 1 h"),
                button("Partager").small().on_click(Msg::Avis("Lien copié")),
                button("Avis").small().solid().on_click(Msg::Avis("4,8 sur 5")),
            ]),
            button("Réserver").primary().icon(Icon::Receipt).on_click(Msg::Avis("Demande envoyée")),
            grid([
                card([text("128").style(Style::Heading), text("abonnés").style(Style::Caption)]).chosen(),
                card([text("42").style(Style::Heading), text("événements réussis depuis 2019").style(Style::Caption)]),
            ]),
            grid((0..4).map(|n| photo_at(image(n + 1)).ratio(3.0, 4.0).overlay("Mariage", "12 photos").label("Album").favorite(self.aimes.contains(&(20 + n)), Msg::Aimer(20 + n))).collect::<Vec<_>>()),
            menu_item(Icon::Settings, "Réglages", "").on_click(Msg::Avis("Réglages")),
            menu_item(Icon::Delete, "Supprimer la page", "").on_click(Msg::Supprimer(true)),
        ];
        if !self.fichier.is_empty() {
            corps.push(pair("Document", &self.fichier));
        }
        let ecran = screen("Profil", corps);
        if !self.suppression {
            return ecran;
        }
        ecran.dialog(dialog("Supprimer la page ?", "Elle ne reviendra pas.", ("Supprimer", Msg::Supprimer(false)), ("Annuler", Msg::Supprimer(false))))
    }

    fn menu(&self) -> Vec<Widget<Msg>> {
        vec![
            menu_item(Icon::Send, "Répondre", "").on_click(Msg::Citer(true)),
            menu_item(Icon::Receipt, "Choisir un document", "").on_click(Msg::Document),
            menu_item(Icon::Delete, "Signaler", "").on_click(Msg::Avis("Merci, c'est signalé")),
        ]
    }
}

export_app!(Vitrine);
