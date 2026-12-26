# P-Rust

![P-Rust : des applications mobiles écrites en Rust](docs/logo/p-rust-banniere.png)

Des applications écrites en Rust, du bouton jusqu'aux données. P-Rust les affiche avec
Jetpack Compose sur Android, SwiftUI sur iPhone, dans une fenêtre sur Windows, Mac et Linux, et dans une page web pour les essayer partout.

```
cargo install --git https://github.com/Yagiz243/framework-rust p-rust-cli
p-rust new mon-app
cd mon-app
p-rust run web
```

**[Lire le guide](GUIDE.md)** : installation, première application, composants, Internet, backend et publication.

## Où ça marche

| Plateforme | Commande | État |
|---|---|---|
| Web | `p-rust run web` | essayé dans Chrome |
| Android 8 et plus | `p-rust build android` | essayé à chaque envoi dans un émulateur |
| iPhone, iOS 17 et plus | `p-rust run ios`, sur un Mac | essayé à chaque envoi dans un simulateur |
| Windows 10 et 11 | `p-rust build windows` | essayé à chaque envoi sur un vrai Windows |
| Linux | `p-rust build linux` | essayé à la main, avec l'exemple Vitrine |
| Mac, macOS 11 et plus | `p-rust build mac`, sur un Mac | essayé sur un vrai Mac, sous macOS 15 |

P-Rust est jeune : l'API peut encore changer, et les applications n'ont pas encore tourné sur beaucoup de vrais téléphones.

## Ce qu'on peut faire

- **Écrans** : onglets, listes, cartes, grilles, formulaires, panneaux, questions, thème clair et sombre
- **Réseau social** : fil, stories, vidéos plein écran, galeries, calendrier, carte avec plusieurs points, messages avec
  réponse, onglets qu'on balaie du doigt
- **Téléphone** : photos, vidéos, documents, micro, position, notifications, partage, appels
- **Internet** : requêtes, envoi de fichiers, connexions en temps réel

Pas encore là : les notifications envoyées par un serveur dans les applications Android et iPhone, et le Bluetooth.

## Essayer les exemples

| Application | Web | Android | Windows | Mac |
|---|---|---|---|---|
| Wenze, un marché | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/wenze.html) | [wenze.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/wenze.apk) | [Wenze.exe](https://github.com/Yagiz243/framework-rust/releases/download/essai/Wenze.exe) | [Wenze-mac.zip](https://github.com/Yagiz243/framework-rust/releases/download/essai/Wenze-mac.zip) |
| Mes tâches | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/taches.html) | [taches.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/taches.apk) | | |
| Compteur | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/index.html) | [compteur.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/compteur.apk) | | |
| Voyage, un formulaire | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/formulaire.html) | [formulaire.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/formulaire.apk) | [Voyage.exe](https://github.com/Yagiz243/framework-rust/releases/download/essai/Voyage.exe) | |
| Vitrine, un réseau social | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/vitrine.html) | | | [Vitrine-mac.zip](https://github.com/Yagiz243/framework-rust/releases/download/essai/Vitrine-mac.zip) |
| Téléphone, toutes les fonctions | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/telephone.html) | [telephone.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/telephone.apk) | | |

Ce sont des démonstrations : les produits et les prix sont inventés, et rien n'est payé.
Deux autres exemples ont un vrai serveur en Rust et se lancent sur ton ordinateur : `exemples/carnet` garde des notes, et
`exemples/discussion` est une messagerie en temps réel.

## Héberger Palabre

Palabre est une messagerie par numéro de téléphone, avec vocaux, photos, vidéos et positions.
Un compte [Render](https://render.com) gratuit suffit pour la mettre en ligne avec sa base de données :

[![Mettre en ligne](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy?repo=https://github.com/Yagiz243/framework-rust)

Pour l'essayer sur ton ordinateur : `cargo run -p discussion-serveur`, puis ouvre http://localhost:3002.
Les numéros ne sont pas vérifiés par SMS : c'est une démonstration, pas encore un service public.

## Le dépôt

- `p-rust/` : le framework
- `cli/` : l'outil `p-rust`, avec les afficheurs web, Android, iOS et ordinateur
- `exemples/` : les applications
- `docs/` : les pages web construites par `outils/pages.sh`

`cargo test --workspace` lance les tests. À chaque envoi, GitHub Actions fabrique les applications et les essaie dans un
émulateur Android, un simulateur d'iPhone, un vrai Windows et un vrai Mac.

## Licence

P-Rust est sous licence [MIT](LICENSE). La police Figtree est sous SIL Open Font License (voir `docs/fonts`),
et les icônes viennent de Material Icons (Apache 2.0).

P-Rust est un projet indépendant. Il n'est ni affilié à la Rust Foundation, ni approuvé par elle.
