//! Wenze, un marché de démonstration : connexion simulée, catalogue, favoris et panier.
mod dessins;

use serde::{Deserialize, Serialize};
use p_rust::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Rayon {
    Fruits,
    Legumes,
    Frais,
}

impl Rayon {
    fn nom(self) -> &'static str {
        match self {
            Rayon::Fruits => "Fruits",
            Rayon::Legumes => "Légumes",
            Rayon::Frais => "Pain et poisson",
        }
    }
}

struct Produit {
    nom: &'static str,
    dessin: fn() -> Art,
    fond: u32,
    rayon: Rayon,
    prix: u32,
    unite: &'static str,
    description: &'static str,
}

// Produits et prix inventés pour la démonstration.
const PRODUITS: [Produit; 8] = [
    Produit { nom: "Mangue", dessin: dessins::mangue, fond: 0xffe6b8, rayon: Rayon::Fruits, prix: 1500, unite: "la pièce", description: "Mûre à point, sucrée et juteuse. À manger nature ou en jus." },
    Produit { nom: "Ananas", dessin: dessins::ananas, fond: 0xfdf0bd, rayon: Rayon::Fruits, prix: 3500, unite: "la pièce", description: "Parfumé et bien jaune à l'intérieur. Coupe-le en tranches et sers-le frais." },
    Produit { nom: "Avocat", dessin: dessins::avocat, fond: 0xdfeebd, rayon: Rayon::Fruits, prix: 1000, unite: "la pièce", description: "Fondant et doux. Parfait en salade ou écrasé sur du pain." },
    Produit { nom: "Tomate", dessin: dessins::tomate, fond: 0xffd9d0, rayon: Rayon::Legumes, prix: 2500, unite: "le panier", description: "Rouges et fermes, prêtes pour la sauce ou la salade." },
    Produit { nom: "Banane", dessin: dessins::banane, fond: 0xfff3c7, rayon: Rayon::Fruits, prix: 2000, unite: "les six", description: "Six bananes douces, pour le goûter ou le petit déjeuner." },
    Produit { nom: "Piment", dessin: dessins::piment, fond: 0xffdcd2, rayon: Rayon::Legumes, prix: 800, unite: "la poignée", description: "Très fort. Une petite quantité suffit pour toute la marmite." },
    Produit { nom: "Poisson", dessin: dessins::poisson, fond: 0xd3eaf4, rayon: Rayon::Frais, prix: 9000, unite: "la pièce", description: "Vidé et nettoyé, prêt à griller ou à cuire à l'étouffée." },
    Produit { nom: "Pain", dessin: dessins::pain, fond: 0xf5e3c6, rayon: Rayon::Frais, prix: 1200, unite: "la baguette", description: "Croûte dorée et mie tendre, cuit le matin." },
];

const LIVRAISON: u32 = 2000;

#[derive(Clone, Copy, PartialEq)]
pub enum Onglet {
    Accueil,
    Catalogue,
    Panier,
    Profil,
}

/// Un écran ouvert par-dessus les onglets.
#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Produit(usize),
    Confirmation,
    Commandes,
    Favoris,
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
    #[serde(default)]
    favoris: Vec<usize>,
}

pub struct Boutique {
    donnees: Donnees,
    identifiant: String,
    mot_de_passe: String,
    erreur: Option<&'static str>,
    onglet: Onglet,
    page: Option<Page>,
    /// Quantité choisie sur la fiche du produit.
    quantite: u32,
    recherche: String,
    rayon: Option<Rayon>,
}

#[derive(Clone)]
pub enum Msg {
    Identifiant(String),
    MotDePasse(String),
    SeConnecter,
    SeDeconnecter,
    Aller(Onglet),
    Rechercher(String),
    Filtrer(Option<Rayon>),
    Ouvrir(Page),
    Fermer,
    Quantite(u32),
    AjouterQuantite(usize),
    Favori(usize),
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
                favoris: Vec::new(),
            },
            identifiant: String::new(),
            mot_de_passe: String::new(),
            erreur: None,
            onglet: Onglet::Accueil,
            page: None,
            quantite: 1,
            recherche: String::new(),
            rayon: None,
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

    fn sous_total(&self) -> u32 {
        self.donnees.panier.iter().map(|(i, n)| PRODUITS[*i].prix * n).sum()
    }

    fn quantite_au_panier(&self, i: usize) -> u32 {
        self.donnees.panier.iter().find(|(j, _)| *j == i).map_or(0, |(_, n)| *n)
    }

    fn ajouter(&mut self, i: usize, nombre: u32) {
        match self.donnees.panier.iter_mut().find(|(j, _)| *j == i) {
            Some((_, n)) => *n = (*n + nombre).min(99),
            None => self.donnees.panier.push((i, nombre)),
        }
    }

    fn onglets(&self) -> [Tab<Msg>; 4] {
        let onglet = |nom, icone, cible| tab(nom, icone, self.onglet == cible, Msg::Aller(cible));
        [
            onglet("Accueil", Icon::Home, Onglet::Accueil),
            onglet("Catalogue", Icon::Search, Onglet::Catalogue),
            onglet("Panier", Icon::Cart, Onglet::Panier).badge(self.articles()),
            onglet("Profil", Icon::Person, Onglet::Profil),
        ]
    }

    fn vue_connexion(&self) -> Widget<Msg> {
        let mut corps = vec![
            text("Connexion").style(Style::Title),
            text_field("Identifiant", &self.identifiant)
                .placeholder("Ton prénom")
                .on_input(Msg::Identifiant),
            text_field("Mot de passe", &self.mot_de_passe)
                .password()
                .placeholder("4 caractères ou plus")
                .on_input(Msg::MotDePasse)
                .on_submit(Msg::SeConnecter),
        ];
        if let Some(erreur) = self.erreur {
            corps.push(text(erreur).style(Style::Error));
        }
        corps.push(button("Se connecter").primary().on_click(Msg::SeConnecter));
        corps.push(
            text("Démonstration : choisis un faux mot de passe.").style(Style::Caption).center(),
        );
        screen("Wenze", corps)
            .subtitle("Le marché frais, dans ta poche.")
            .cover(dessins::cagette())
    }

    fn vue_accueil(&self, nom: &str) -> Widget<Msg> {
        let mut petits_prix: Vec<usize> = (0..PRODUITS.len()).collect();
        petits_prix.sort_by_key(|i| PRODUITS[*i].prix);
        screen(format!("Bonjour, {nom}"), [
            card([row([
                column([
                    text("Le plein de fruits").style(Style::Title),
                    text("Mangues, ananas, avocats et bananes.").style(Style::Caption),
                    button("Voir les fruits").on_click(Msg::Filtrer(Some(Rayon::Fruits))),
                ]),
                picture(dessins::ananas()).size(118),
            ])])
            .primary(),
            text("Populaires").style(Style::Heading),
            grid((0..4).map(vignette).collect::<Vec<_>>()),
            text("Petits prix").style(Style::Heading),
            list(petits_prix.into_iter().take(3).map(ligne).collect::<Vec<_>>()),
        ])
        .subtitle("On cuisine quoi aujourd'hui ?")
        .tabs(self.onglets())
    }

    fn vue_catalogue(&self) -> Widget<Msg> {
        let cherche = self.recherche.trim().to_lowercase();
        let trouves: Vec<usize> = (0..PRODUITS.len())
            .filter(|i| PRODUITS[*i].nom.to_lowercase().contains(&cherche))
            .filter(|i| self.rayon.is_none_or(|r| r == PRODUITS[*i].rayon))
            .collect();
        let filtre = |nom, rayon| chip(nom, self.rayon == rayon, Msg::Filtrer(rayon));
        let mut corps = vec![
            text_field("", &self.recherche)
                .icon(Icon::Search)
                .placeholder("Rechercher un produit")
                .on_input(Msg::Rechercher),
            chips([
                filtre("Tout", None),
                filtre(Rayon::Fruits.nom(), Some(Rayon::Fruits)),
                filtre(Rayon::Legumes.nom(), Some(Rayon::Legumes)),
                filtre(Rayon::Frais.nom(), Some(Rayon::Frais)),
            ]),
        ];
        if trouves.is_empty() {
            corps.push(text("Aucun produit trouvé").style(Style::Heading));
            corps.push(text("Essaie un autre mot ou choisis « Tout »."));
        } else {
            corps.push(text(pluriel(trouves.len() as u32, "produit")).style(Style::Caption));
            corps.push(grid(trouves.into_iter().map(vignette).collect::<Vec<_>>()));
        }
        screen("Catalogue", corps).tabs(self.onglets())
    }

    fn vue_produit(&self, i: usize) -> Widget<Msg> {
        let p = &PRODUITS[i];
        let favori = self.donnees.favoris.contains(&i);
        let (icone, action) = if favori {
            (Icon::Favorite, "Retirer des favoris")
        } else {
            (Icon::FavoriteOutline, "Ajouter aux favoris")
        };
        let mut corps = vec![
            picture((p.dessin)()).background(Color(p.fond)).height(270),
            row([
                column([text(prix(p.prix)).style(Style::Title), text(p.unite).style(Style::Caption)]),
                tag(p.rayon.nom()),
            ]),
            text(p.description),
        ];
        let deja = self.quantite_au_panier(i);
        if deja > 0 {
            corps.push(divider());
            corps.push(pair("Dans ton panier", deja));
        }
        let mut quantite = stepper(self.quantite);
        if self.quantite > 1 {
            quantite = quantite.on_less(Msg::Quantite(self.quantite - 1));
        }
        if self.quantite < 20 {
            quantite = quantite.on_more(Msg::Quantite(self.quantite + 1));
        }
        screen(p.nom, corps)
            .on_back(Msg::Fermer)
            .action(icone, action, Msg::Favori(i))
            .footer([row([
                quantite,
                button(format!("Ajouter {}", prix(p.prix * self.quantite)))
                    .primary()
                    .on_click(Msg::AjouterQuantite(i)),
            ])])
    }

    fn vue_panier(&self) -> Widget<Msg> {
        if self.donnees.panier.is_empty() {
            return screen("Panier", [
                picture(dessins::cagette()).height(200),
                text("Ton panier est vide").style(Style::Heading).center(),
                text("Ajoute des produits et retrouve-les ici.").center(),
                button("Voir le catalogue").primary().on_click(Msg::Filtrer(None)),
            ])
            .tabs(self.onglets());
        }
        let mut corps: Vec<_> = self
            .donnees
            .panier
            .iter()
            .map(|&(i, n)| {
                let p = &PRODUITS[i];
                card([row([
                    picture((p.dessin)()).background(Color(p.fond)).size(68),
                    column([
                        text(p.nom).style(Style::Heading),
                        text(prix(p.prix * n)).style(Style::Caption),
                    ]),
                    stepper(n).on_less(Msg::Enlever(i)).on_more(Msg::Ajouter(i)),
                ])])
            })
            .collect();
        corps.push(card([
            pair("Sous-total", prix(self.sous_total())),
            pair("Livraison", prix(LIVRAISON)),
            divider(),
            pair("Total", prix(self.sous_total() + LIVRAISON)).strong(),
        ]));
        corps.push(text("Démonstration : aucun paiement.").style(Style::Caption).center());
        screen("Panier", corps)
            .subtitle(pluriel(self.articles(), "article"))
            .footer([button("Commander").primary().on_click(Msg::Commander)])
            .tabs(self.onglets())
    }

    fn vue_confirmation(&self) -> Widget<Msg> {
        let mut corps = vec![
            picture(dessins::valide()).height(190),
            text("Merci pour ta commande").style(Style::Title).center(),
        ];
        if let Some(c) = self.donnees.commandes.last() {
            corps.push(card([
                pair("Commande", format!("n° {}", c.numero)),
                pair("Articles", c.articles),
                divider(),
                pair("Total", prix(c.total)).strong(),
            ]));
        }
        corps.push(text("Démonstration : rien ne sera livré ni payé.").style(Style::Caption).center());
        screen("C'est noté", corps).on_back(Msg::Fermer).footer([
            button("Voir mes commandes").primary().on_click(Msg::Ouvrir(Page::Commandes)),
        ])
    }

    fn vue_commandes(&self) -> Widget<Msg> {
        let corps: Vec<_> = if self.donnees.commandes.is_empty() {
            vec![text("Tu n'as pas encore passé de commande.")]
        } else {
            let carte = |c: &Commande| {
                card([
                    row([
                        text(format!("Commande n° {}", c.numero)).style(Style::Heading),
                        tag("En préparation"),
                    ]),
                    pair(pluriel(c.articles, "article"), prix(c.total)),
                ])
            };
            self.donnees.commandes.iter().rev().map(carte).collect()
        };
        screen("Mes commandes", corps).on_back(Msg::Fermer)
    }

    fn vue_favoris(&self) -> Widget<Msg> {
        let corps = if self.donnees.favoris.is_empty() {
            text("Touche le cœur sur un produit pour le garder ici.")
        } else {
            grid(self.donnees.favoris.iter().copied().map(vignette).collect::<Vec<_>>())
        };
        screen("Mes favoris", [corps]).on_back(Msg::Fermer)
    }

    fn vue_profil(&self, nom: &str) -> Widget<Msg> {
        screen("Profil", [
            card([row([
                avatar(nom),
                column([
                    text(nom).style(Style::Heading),
                    text("Compte de démonstration").style(Style::Caption),
                ]),
            ])]),
            menu_item(Icon::Receipt, "Mes commandes", self.donnees.commandes.len())
                .on_click(Msg::Ouvrir(Page::Commandes)),
            menu_item(Icon::Favorite, "Mes favoris", self.donnees.favoris.len())
                .on_click(Msg::Ouvrir(Page::Favoris)),
            switch("Notifications", self.donnees.notifications).on_toggle(Msg::Notifications),
            button("Se déconnecter").on_click(Msg::SeDeconnecter),
        ])
        .tabs(self.onglets())
    }
}

fn vignette(i: usize) -> Widget<Msg> {
    let p = &PRODUITS[i];
    card([
        picture((p.dessin)()).background(Color(p.fond)).height(128),
        text(p.nom).style(Style::Heading),
        text(format!("{}, {}", prix(p.prix), p.unite)).style(Style::Caption),
    ])
    .on_click(Msg::Ouvrir(Page::Produit(i)))
}

fn ligne(i: usize) -> Widget<Msg> {
    let p = &PRODUITS[i];
    card([row([
        picture((p.dessin)()).background(Color(p.fond)).size(60),
        column([text(p.nom).style(Style::Heading), text(p.unite).style(Style::Caption)]),
        tag(prix(p.prix)),
    ])])
    .on_click(Msg::Ouvrir(Page::Produit(i)))
}

impl App for Boutique {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _: &mut Ctx<Msg>) {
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
            Msg::Filtrer(rayon) => {
                self.rayon = rayon;
                self.onglet = Onglet::Catalogue;
            }
            Msg::SeDeconnecter => *self = Boutique::default(),
            Msg::Aller(onglet) => self.onglet = onglet,
            Msg::Rechercher(texte) => self.recherche = texte,
            Msg::Ouvrir(page) => {
                self.page = Some(page);
                self.quantite = 1;
            }
            Msg::Fermer => self.page = None,
            Msg::Quantite(n) => self.quantite = n,
            Msg::AjouterQuantite(i) => {
                self.ajouter(i, self.quantite);
                self.quantite = 1;
            }
            Msg::Favori(i) => {
                if self.donnees.favoris.contains(&i) {
                    self.donnees.favoris.retain(|j| *j != i);
                } else {
                    self.donnees.favoris.push(i);
                }
            }
            Msg::Ajouter(i) => self.ajouter(i, 1),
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
                    total: self.sous_total() + LIVRAISON,
                };
                self.donnees.commandes.push(commande);
                self.donnees.panier.clear();
                self.onglet = Onglet::Accueil;
                self.page = Some(Page::Confirmation);
            }
            Msg::Notifications => self.donnees.notifications = !self.donnees.notifications,
        }
    }

    fn view(&self) -> Widget<Msg> {
        let Some(nom) = &self.donnees.utilisateur else {
            return self.vue_connexion();
        };
        match self.page {
            Some(Page::Produit(i)) => return self.vue_produit(i),
            Some(Page::Confirmation) => return self.vue_confirmation(),
            Some(Page::Commandes) => return self.vue_commandes(),
            Some(Page::Favoris) => return self.vue_favoris(),
            None => {}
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
            donnees.favoris.retain(|i| *i < PRODUITS.len());
            self.donnees = donnees;
        }
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette {
                background: Color(0xf5f6f1),
                surface: Color(0xffffff),
                text: Color(0x14231c),
                accent: Color(0x0e4b33),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x0c1511),
                surface: Color(0x18241e),
                text: Color(0xeef4ef),
                accent: Color(0x8ddcab),
                on_accent: Color(0x07281a),
            },
            radius: 20,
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
        app.update(Msg::Identifiant("Awa".into()), &mut Ctx::default());
        app.update(Msg::MotDePasse("demo1234".into()), &mut Ctx::default());
        app.update(Msg::SeConnecter, &mut Ctx::default());
        app
    }

    #[test]
    fn refuse_une_connexion_incomplete() {
        let mut app = Boutique::default();
        app.update(Msg::SeConnecter, &mut Ctx::default());
        assert!(app.erreur.is_some());
        app.update(Msg::Identifiant("Awa".into()), &mut Ctx::default());
        app.update(Msg::MotDePasse("abc".into()), &mut Ctx::default());
        app.update(Msg::SeConnecter, &mut Ctx::default());
        assert!(app.donnees.utilisateur.is_none());
    }

    #[test]
    fn commande_et_garde_sans_mot_de_passe() {
        let mut app = connectee();
        app.update(Msg::Ajouter(0), &mut Ctx::default());
        app.update(Msg::Ajouter(0), &mut Ctx::default());
        app.update(Msg::Ajouter(6), &mut Ctx::default());
        app.update(Msg::Enlever(0), &mut Ctx::default());
        assert_eq!(app.sous_total(), 10500);
        app.update(Msg::Commander, &mut Ctx::default());
        assert_eq!(app.donnees.commandes[0].articles, 2);
        assert_eq!(app.donnees.commandes[0].total, 12500);
        assert!(app.donnees.panier.is_empty());
        assert!(!app.save().unwrap().contains("demo1234"));
        app.update(Msg::SeDeconnecter, &mut Ctx::default());
        assert!(app.donnees.utilisateur.is_none());
    }

    #[test]
    fn garde_les_favoris_et_les_anciennes_donnees() {
        let mut app = connectee();
        app.update(Msg::Favori(2), &mut Ctx::default());
        app.update(Msg::Ouvrir(Page::Produit(2)), &mut Ctx::default());
        app.update(Msg::Quantite(3), &mut Ctx::default());
        app.update(Msg::AjouterQuantite(2), &mut Ctx::default());
        assert_eq!(app.quantite_au_panier(2), 3);
        let mut neuve = Boutique::default();
        neuve.load(&app.save().unwrap());
        assert_eq!(neuve.donnees.favoris, [2]);
        neuve.load(r#"{"utilisateur":"Awa","panier":[],"commandes":[],"notifications":true}"#);
        assert!(neuve.donnees.favoris.is_empty());
    }

    #[test]
    fn ecrit_les_prix() {
        assert_eq!(prix(800), "800\u{a0}FC");
        assert_eq!(prix(1234500), "1\u{a0}234\u{a0}500\u{a0}FC");
    }
}
