//! Boutique de démonstration : connexion simulée, quatre onglets, un panier.
use serde::{Deserialize, Serialize};
use ui::*;

struct Produit {
    nom: &'static str,
    emoji: &'static str,
    fond: u32,
    prix: u32,
    description: &'static str,
}

// Produits et prix inventés pour la démonstration.
const PRODUITS: [Produit; 8] = [
    Produit { nom: "Mangue", emoji: "🥭", fond: 0xffd166, prix: 1500, description: "Mûre et sucrée, vendue à la pièce." },
    Produit { nom: "Ananas", emoji: "🍍", fond: 0xffe98a, prix: 3500, description: "Bien juteux, à découper en tranches." },
    Produit { nom: "Avocat", emoji: "🥑", fond: 0xb7e4a8, prix: 1000, description: "Fondant, parfait en salade." },
    Produit { nom: "Banane", emoji: "🍌", fond: 0xfff1a6, prix: 2000, description: "Un régime de six bananes." },
    Produit { nom: "Tomate", emoji: "🍅", fond: 0xffb3a7, prix: 2500, description: "Un petit panier pour la sauce." },
    Produit { nom: "Piment", emoji: "🌶️", fond: 0xffc2b0, prix: 800, description: "Très fort. Une poignée suffit." },
    Produit { nom: "Poisson", emoji: "🐟", fond: 0xa9dcf0, prix: 9000, description: "Du jour, vidé et nettoyé." },
    Produit { nom: "Pain", emoji: "🥖", fond: 0xf1d1a5, prix: 1200, description: "Croustillant, cuit le matin." },
];

#[derive(Clone, Copy, PartialEq)]
pub enum Onglet {
    Accueil,
    Catalogue,
    Panier,
    Profil,
}

#[derive(Serialize, Deserialize)]
struct Commande {
    numero: u32,
    articles: u32,
    total: u32,
}

/// Ce qui reste enregistré. Le mot de passe n'en fait jamais partie.
#[derive(Serialize, Deserialize)]
struct Donnees {
    utilisateur: Option<String>,
    /// Numéro du produit et quantité.
    panier: Vec<(usize, u32)>,
    commandes: Vec<Commande>,
    notifications: bool,
}

pub struct Boutique {
    donnees: Donnees,
    identifiant: String,
    mot_de_passe: String,
    erreur: Option<&'static str>,
    onglet: Onglet,
    produit: Option<usize>,
    recherche: String,
}

#[derive(Clone)]
pub enum Msg {
    Identifiant(String),
    MotDePasse(String),
    SeConnecter,
    SeDeconnecter,
    Aller(Onglet),
    Rechercher(String),
    Ouvrir(usize),
    Fermer,
    Ajouter(usize),
    Enlever(usize),
    Commander,
    Notifications,
}

impl Default for Boutique {
    fn default() -> Self {
        Boutique {
            donnees: Donnees {
                utilisateur: None,
                panier: Vec::new(),
                commandes: Vec::new(),
                notifications: true,
            },
            identifiant: String::new(),
            mot_de_passe: String::new(),
            erreur: None,
            onglet: Onglet::Accueil,
            produit: None,
            recherche: String::new(),
        }
    }
}

/// 12500 devient « 12 500 FC ».
fn prix(montant: u32) -> String {
    let chiffres = montant.to_string();
    let mut sortie = String::new();
    for (i, c) in chiffres.chars().enumerate() {
        if i > 0 && (chiffres.len() - i) % 3 == 0 {
            sortie.push('\u{a0}');
        }
        sortie.push(c);
    }
    sortie + "\u{a0}FC"
}

fn pluriel(n: u32, mot: &str) -> String {
    format!("{n} {mot}{}", if n > 1 { "s" } else { "" })
}

impl Boutique {
    fn articles(&self) -> u32 {
        self.donnees.panier.iter().map(|(_, n)| n).sum()
    }

    fn total(&self) -> u32 {
        self.donnees.panier.iter().map(|(i, n)| PRODUITS[*i].prix * n).sum()
    }

    fn page(&self, titre: &str, corps: Vec<Widget<Msg>>) -> Widget<Msg> {
        let onglet = |nom, icone, cible| tab(nom, icone, self.onglet == cible, Msg::Aller(cible));
        screen(titre, corps).tabs([
            onglet("Accueil", Icon::Home, Onglet::Accueil),
            onglet("Catalogue", Icon::Search, Onglet::Catalogue),
            onglet("Panier", Icon::Cart, Onglet::Panier).badge(self.articles()),
            onglet("Profil", Icon::Person, Onglet::Profil),
        ])
    }

    fn vue_connexion(&self) -> Widget<Msg> {
        let mut elements = vec![
            tile("🧺", Color(0xffc2d6)),
            text("Ma boutique").style(Style::Title).center(),
            text("Simulation : écris un nom et un faux mot de passe de 4 caractères ou plus.").center(),
            text_field("Identifiant", &self.identifiant).on_input(Msg::Identifiant),
            text_field("Mot de passe", &self.mot_de_passe)
                .password()
                .on_input(Msg::MotDePasse)
                .on_submit(Msg::SeConnecter),
        ];
        if let Some(erreur) = self.erreur {
            elements.push(text(erreur).style(Style::Error).center());
        }
        elements.push(button("Se connecter").primary().on_click(Msg::SeConnecter));
        column(elements)
    }

    fn vue_accueil(&self, nom: &str) -> Widget<Msg> {
        self.page("Ma boutique", vec![
            card([
                text(format!("Bonjour, {nom}")).style(Style::Title),
                text("Des produits frais, choisis pour toi."),
            ])
            .primary(),
            text("Populaires").style(Style::Heading),
            grid((0..4).map(vignette).collect::<Vec<_>>()),
        ])
    }

    fn vue_catalogue(&self) -> Widget<Msg> {
        let cherche = self.recherche.trim().to_lowercase();
        let trouves: Vec<_> = (0..PRODUITS.len())
            .filter(|i| PRODUITS[*i].nom.to_lowercase().contains(&cherche))
            .map(vignette)
            .collect();
        let resultat = if trouves.is_empty() {
            text("Aucun produit ne correspond à ta recherche.")
        } else {
            grid(trouves)
        };
        self.page("Catalogue", vec![
            text_field("Rechercher", &self.recherche).on_input(Msg::Rechercher),
            resultat,
        ])
    }

    fn vue_produit(&self, i: usize) -> Widget<Msg> {
        let p = &PRODUITS[i];
        let quantite = self.donnees.panier.iter().find(|(j, _)| *j == i).map_or(0, |(_, n)| *n);
        let mut corps = vec![
            tile(p.emoji, Color(p.fond)),
            text(prix(p.prix)).style(Style::Title),
            text(p.description),
            button("Ajouter au panier").primary().on_click(Msg::Ajouter(i)),
        ];
        if quantite > 0 {
            corps.push(text(format!("{quantite} dans ton panier")).center());
        }
        screen(p.nom, corps).on_back(Msg::Fermer)
    }

    fn vue_panier(&self) -> Widget<Msg> {
        if self.donnees.panier.is_empty() {
            return self.page("Panier", vec![
                text("Ton panier est vide."),
                button("Voir le catalogue").primary().on_click(Msg::Aller(Onglet::Catalogue)),
            ]);
        }
        let mut corps: Vec<_> = self
            .donnees
            .panier
            .iter()
            .map(|&(i, n)| {
                let p = &PRODUITS[i];
                card([
                    text(format!("{} {}", p.emoji, p.nom)).style(Style::Heading),
                    text(prix(p.prix * n)),
                    row([
                        button("−").on_click(Msg::Enlever(i)),
                        text(n).style(Style::Heading).center(),
                        button("+").on_click(Msg::Ajouter(i)),
                    ]),
                ])
            })
            .collect();
        corps.push(text(format!("Total : {}", prix(self.total()))).style(Style::Title));
        corps.push(button("Commander").primary().on_click(Msg::Commander));
        corps.push(text("Simulation : aucun paiement.").style(Style::Caption));
        self.page("Panier", corps)
    }

    fn vue_profil(&self, nom: &str) -> Widget<Msg> {
        let mut corps = vec![
            card([
                text(nom).style(Style::Title),
                text(pluriel(self.donnees.commandes.len() as u32, "commande")),
            ])
            .primary(),
            switch("Notifications", self.donnees.notifications).on_toggle(Msg::Notifications),
            text("Mes commandes").style(Style::Heading),
        ];
        if self.donnees.commandes.is_empty() {
            corps.push(text("Rien pour le moment."));
        }
        for c in self.donnees.commandes.iter().rev() {
            corps.push(card([
                text(format!("Commande n° {}", c.numero)).style(Style::Heading),
                text(format!("{}, {}", pluriel(c.articles, "article"), prix(c.total))),
            ]));
        }
        corps.push(button("Se déconnecter").on_click(Msg::SeDeconnecter));
        self.page("Profil", corps)
    }
}

fn vignette(i: usize) -> Widget<Msg> {
    let p = &PRODUITS[i];
    card([
        tile(p.emoji, Color(p.fond)),
        text(p.nom).style(Style::Heading),
        text(prix(p.prix)).style(Style::Caption),
    ])
    .on_click(Msg::Ouvrir(i))
}

impl App for Boutique {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Identifiant(texte) => self.identifiant = texte,
            Msg::MotDePasse(texte) => self.mot_de_passe = texte,
            Msg::SeConnecter => {
                let nom = self.identifiant.trim().to_string();
                self.erreur = if nom.is_empty() {
                    Some("Écris ton identifiant.")
                } else if self.mot_de_passe.chars().count() < 4 {
                    Some("Le mot de passe doit avoir au moins 4 caractères.")
                } else {
                    None
                };
                if self.erreur.is_none() {
                    // Plus tard, c'est ici qu'on interrogera le serveur.
                    self.donnees.utilisateur = Some(nom);
                    self.mot_de_passe.clear();
                    self.onglet = Onglet::Accueil;
                }
            }
            Msg::SeDeconnecter => *self = Boutique::default(),
            Msg::Aller(onglet) => self.onglet = onglet,
            Msg::Rechercher(texte) => self.recherche = texte,
            Msg::Ouvrir(i) => self.produit = Some(i),
            Msg::Fermer => self.produit = None,
            Msg::Ajouter(i) => match self.donnees.panier.iter_mut().find(|(j, _)| *j == i) {
                Some((_, n)) => *n = (*n + 1).min(99),
                None => self.donnees.panier.push((i, 1)),
            },
            Msg::Enlever(i) => {
                if let Some((_, n)) = self.donnees.panier.iter_mut().find(|(j, _)| *j == i) {
                    *n -= 1;
                }
                self.donnees.panier.retain(|(_, n)| *n > 0);
            }
            Msg::Commander => {
                if self.donnees.panier.is_empty() {
                    return;
                }
                let commande = Commande {
                    numero: self.donnees.commandes.len() as u32 + 1,
                    articles: self.articles(),
                    total: self.total(),
                };
                self.donnees.commandes.push(commande);
                self.donnees.panier.clear();
                self.onglet = Onglet::Profil;
            }
            Msg::Notifications => self.donnees.notifications = !self.donnees.notifications,
        }
    }

    fn view(&self) -> Widget<Msg> {
        let Some(nom) = &self.donnees.utilisateur else {
            return self.vue_connexion();
        };
        if let Some(i) = self.produit {
            return self.vue_produit(i);
        }
        match self.onglet {
            Onglet::Accueil => self.vue_accueil(nom),
            Onglet::Catalogue => self.vue_catalogue(),
            Onglet::Panier => self.vue_panier(),
            Onglet::Profil => self.vue_profil(nom),
        }
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&self.donnees).ok()
    }

    fn load(&mut self, saved: &str) {
        if let Ok(mut donnees) = serde_json::from_str::<Donnees>(saved) {
            donnees.panier.retain(|(i, n)| *i < PRODUITS.len() && (1..=99).contains(n));
            self.donnees = donnees;
        }
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette {
                background: Color(0xffffff),
                surface: Color(0xfdebf1),
                text: Color(0x221019),
                accent: Color(0xc81e55),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x1c0d14),
                surface: Color(0x351b27),
                text: Color(0xfff0f5),
                accent: Color(0xff85ac),
                on_accent: Color(0x2b0714),
            },
            radius: 22,
            font: Font::Sans,
        }
    }
}

export_app!(Boutique);

#[cfg(test)]
mod tests {
    use super::*;

    fn connectee() -> Boutique {
        let mut app = Boutique::default();
        app.update(Msg::Identifiant("Awa".into()));
        app.update(Msg::MotDePasse("demo1234".into()));
        app.update(Msg::SeConnecter);
        app
    }

    #[test]
    fn refuse_une_connexion_incomplete() {
        let mut app = Boutique::default();
        app.update(Msg::SeConnecter);
        assert!(app.erreur.is_some());
        app.update(Msg::Identifiant("Awa".into()));
        app.update(Msg::MotDePasse("abc".into()));
        app.update(Msg::SeConnecter);
        assert!(app.donnees.utilisateur.is_none());
    }

    #[test]
    fn commande_et_garde_sans_mot_de_passe() {
        let mut app = connectee();
        app.update(Msg::Ajouter(0));
        app.update(Msg::Ajouter(0));
        app.update(Msg::Ajouter(6));
        app.update(Msg::Enlever(0));
        assert_eq!(app.total(), 10500);
        app.update(Msg::Commander);
        assert_eq!(app.donnees.commandes[0].articles, 2);
        assert!(app.donnees.panier.is_empty());
        assert!(!app.save().unwrap().contains("demo1234"));
        app.update(Msg::SeDeconnecter);
        assert!(app.donnees.utilisateur.is_none());
    }

    #[test]
    fn ecrit_les_prix() {
        assert_eq!(prix(800), "800\u{a0}FC");
        assert_eq!(prix(1234500), "1\u{a0}234\u{a0}500\u{a0}FC");
    }
}
