# Guide de P-Rust

1. [Installer](#installer)
2. [Créer une application](#créer-une-application)
3. [Comprendre le code](#comprendre-le-code)
4. [Choisir l'allure](#choisir-lallure)
5. [Des onglets qu'on balaie](#des-onglets-quon-balaie)
6. [Faire un réseau social](#faire-un-réseau-social)
7. [Garder des données](#garder-des-données)
8. [Parler à un serveur](#parler-à-un-serveur)
9. [Utiliser le téléphone](#utiliser-le-téléphone)
10. [Faire le backend](#faire-le-backend)
11. [Fabriquer l'APK](#fabriquer-lapk)
12. [Publier sur le Play Store](#publier-sur-le-play-store)
13. [Faire la version iPhone](#faire-la-version-iphone)
14. [Faire la version Windows](#faire-la-version-windows)
15. [Faire la version Mac](#faire-la-version-mac)
16. [Faire la version Linux](#faire-la-version-linux)
17. [Tu ne connais pas Rust ?](#tu-ne-connais-pas-rust-)

## Installer

1. Installe Rust depuis [rustup.rs](https://rustup.rs).
2. Installe l'outil :

   ```
   cargo install --git https://github.com/Yagiz243/framework-rust p-rust-cli
   ```

C'est tout pour essayer une application dans le navigateur. Pour fabriquer un APK sur ton ordinateur, installe
aussi [Android Studio](https://developer.android.com/studio), puis dans **SDK Manager > SDK Tools** coche
**NDK (Side by side)**. La commande `p-rust doctor` dit ce qui manque.

## Créer une application

```
p-rust new mon-app
cd mon-app
p-rust run web        # dans le navigateur
p-rust run android    # sur un téléphone branché ou un émulateur
p-rust run windows    # dans une fenêtre, sur un PC
p-rust run linux      # dans une fenêtre, sur Linux
p-rust run mac        # dans une fenêtre, sur un Mac
p-rust run ios        # dans le simulateur d'iPhone, sur un Mac
```

Pour partir d'une application déjà faite, ajoute `--modele` : `compteur`, `taches`, `boutique`, `formulaire` ou `telephone`.

```
p-rust new ma-boutique --modele boutique
```

Le nom affiché, l'identifiant et la couleur de l'icône se règlent dans `Cargo.toml`, sous `[package.metadata.p-rust]`.

## Comprendre le code

Une application a trois parties. Voici un compteur complet :

```rust
use p_rust::*;

// 1. L'état : ce que l'application retient.
#[derive(Default)]
struct Compteur { total: i32 }

// 2. Les messages : ce que l'utilisateur peut faire.
#[derive(Clone)]
enum Msg { Ajouter }

impl App for Compteur {
    type Msg = Msg;

    // Un message arrive : on change l'état.
    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Ajouter => self.total += 1,
        }
    }

    // 3. L'écran, décrit à partir de l'état.
    fn view(&self) -> Widget<Msg> {
        screen("Compteur", [
            text(self.total).style(Style::Display),
            button("Ajouter").primary().on_click(Msg::Ajouter),
        ])
    }
}

export_app!(Compteur);
```

Après chaque message, P-Rust appelle `view` et met l'écran à jour. Pour changer de page, garde la page active dans
l'état et choisis l'écran avec `match`. La liste des composants est dans
[AGENTS.md](cli/modeles/depart/AGENTS.md#composants).

## Choisir l'allure

Deux fonctions de `impl App` changent toute l'application. `theme` donne les couleurs, `look` donne la forme :

```rust
fn theme(&self) -> Theme {
    Theme {
        light: Palette { background: Color(0xf4f6f3), surface: Color(0xffffff), text: Color(0x18231f), accent: Color(0x2f5d50), on_accent: Color(0xffffff) },
        dark: Palette { background: Color(0x101614), surface: Color(0x19211e), text: Color(0xf1f5f2), accent: Color(0x8fd0b8), on_accent: Color(0x10211b) },
        radius: 20,
        font: Font::Sans,
    }
}

fn look(&self) -> Look {
    Look { pill: true, glass: true, outline: true, compact: true, ..Default::default() }
}
```

| Réglage de `Look` | Effet |
|---|---|
| `pill` | boutons arrondis en pilule |
| `glass` | menu qui flotte en bas de l'écran |
| `outline` | fines bordures à la place des ombres |
| `compact` | textes et espaces plus petits |
| `system_font` | police du téléphone à la place de Figtree |
| `dark` | `Some(true)` force le sombre, `Some(false)` le clair, `None` suit le téléphone |
| `button` | couleurs des boutons principaux : `Some((fond, texte))` |

## Des onglets qu'on balaie

`chips` devient une rangée d'onglets avec `lines`. Ajoute `swipe`, et la page se balaie vers la gauche ou la droite pour
passer à l'onglet voisin, sur le web, Android et iPhone :

```rust
screen("Accueil", [
    chips([
        chip("Fil", self.onglet == 0, Msg::Onglet(0)),
        chip("Vidéos", self.onglet == 1, Msg::Onglet(1)),
    ]).lines().swipe(),
    // le contenu de l'onglet choisi
])
```

Le balayage envoie le message de l'onglet voisin, comme si on l'avait touché. Quand le doigt se pose sur une rangée qui
défile, des photos à faire glisser ou une carte, c'est elle qui bouge, pas la page. Mets `swipe` sur une seule rangée par
écran.

## Faire un réseau social

| Besoin | Code |
|---|---|
| Une publication posée à plat | `card([..]).flat()`, puis `divider()` |
| Une photo qui réagit à une et deux touches | `photo_at(url).ratio(4.0, 5.0).on_click(msg).on_double(msg)` |
| Plusieurs photos, avec « 1/3 » | `strip(0, [..]).paged()` |
| Une vidéo qui se lance sans le son | `video(url).ratio(4.0, 5.0).quiet()` |
| Un cœur avec son nombre | `icon_button(icone, "J'aime").plain().small().count("12").active(aime)` |
| Des ronds de stories | `strip(74, [photo_at(url).size(60).round().ring(true), ..])` |
| Une story plein écran | `screen("Story", [story(StoryPage { .. })])` |
| Des vidéos plein écran | `reels([reel(url).with([..]).action(icone, "Plus", false, msg)])` |
| Une galerie serrée | `grid([..]).columns(3).tight()` |
| Des badges de couleur après un nom | `text(nom).badges([Color(0x1d8fe0)])` |
| Une page de profil | `banner(Some(couverture), Some(photo), nom)` |
| Un calendrier | `calendar("Janvier 2027", 4, jours).arrows(None, Some(msg))` |
| Une courbe | `curve([3.0, 5.0, 9.0], "1 déc.", "31 déc.")` |
| Une carte avec plusieurs points | `pin_map([pin(latitude, longitude, nom, choisi, msg)])` |
| Charger la suite d'une liste | `loading().on_seen(Msg::Suite)` en dernier |
| Tirer la page pour l'actualiser | `ecran.on_refresh(msg)` |
| Un bouton rond qui flotte | `ecran.floating(Icon::Add, "Créer", msg)` |
| Un panneau qui monte du bas | `ecran.sheet([..], Msg::Fermer)` |
| Un petit message qui passe | `ecran.notice("Enregistré")`, puis `ctx.after(2500, Msg::Effacer)` |

Dans une discussion, une `bubble` peut répondre à une autre, montrer son auteur et ouvrir un menu :

```rust
bubble("J'apporte les fleurs.", true)
    .at(heure)
    .status(3)                               // 1 envoyé, 2 reçu, 3 lu
    .quote("Awa", "Devant la salle, à 14 h.")
    .note("modifié")
    .on_long(Msg::Menu)                      // garder le doigt dessus
```

Dans un groupe, `.from(nom, photo, premier, dernier)` montre le nom sur le premier message d'une suite et la photo à
côté du dernier.

L'exemple `exemples/vitrine` réunit tout cela dans une seule application. Pour la voir :

```
cd exemples/vitrine
p-rust run web
```

## Garder des données

Ajoute deux fonctions à `impl App`. P-Rust enregistre ce texte sur le téléphone et le rend au démarrage :

```rust
fn save(&self) -> Option<String> {
    serde_json::to_string(&self.donnees).ok()
}

fn load(&mut self, saved: &str) {
    if let Ok(donnees) = serde_json::from_str(saved) {
        self.donnees = donnees;
    }
}
```

Ces données ne sont pas chiffrées par P-Rust. N'y mets jamais de mot de passe.

## Parler à un serveur

```rust
use p_rust::http::{Error, Request};

// Dans update :
Msg::Charger => {
    ctx.send(Request::get("https://exemple.com/notes"), |reponse| Msg::Notes(reponse.json()));
}
Msg::Notes(Ok(notes)) => self.notes = notes,
Msg::Notes(Err(Error::Unreachable)) => self.erreur = Some("Pas de connexion.".into()),
Msg::Notes(Err(_)) => self.erreur = Some("Le serveur a eu un problème.".into()),
```

`send` n'attend pas : l'application reste fluide, et la réponse revient plus tard sous forme de message. Il existe
aussi `post`, `put` et `delete`, avec `.json(&valeur)` pour envoyer des données et `.bearer(&jeton)` pour prouver
qui est connecté.

### En temps réel

Une requête ordinaire pose une question et attend la réponse. Pour que le serveur parle quand il veut, comme dans une
discussion, garde une connexion ouverte :

```rust
use p_rust::live::Event;

fn start(&mut self, ctx: &mut Ctx<Msg>) {
    ctx.connect("direct", "wss://exemple.com/direct", Msg::Direct);
}

// Dans update :
Msg::Direct(Event::Open) => ctx.emit("direct", &bonjour),
Msg::Direct(Event::Message(texte)) => { /* un message du serveur */ }
Msg::Direct(Event::Closed) => ctx.after(3000, Msg::Reconnecter),
```

La connexion s'arrête quand l'application est fermée, et le téléphone peut la couper en arrière-plan : au retour,
reconnecte-toi et recharge ce qui a changé. `exemples/discussion` montre tout cela, avec son serveur. Pour l'essayer :

```
cargo run -p discussion-serveur
```

puis, dans un autre terminal, `cd exemples/discussion/app` et `p-rust run web`. Ouvre la page dans deux navigateurs
différents pour parler à deux.

## Utiliser le téléphone

Dans `update`, `ctx` donne accès au téléphone :

```rust
Msg::Prendre => ctx.take_photo(Msg::Photo),
Msg::Photo(Ok(photo)) => self.photo = Some(photo),
Msg::Photo(Err(e)) => self.erreur = Some(format!("{e:?}")),
Msg::Rappeler => ctx.notify(
    Notification::new(1, "Rappel", "C'est l'heure !").after_seconds(3600),
    Msg::RappelPrevu,
),
```

| Besoin | Code |
|---|---|
| Prendre ou choisir une photo | `ctx.take_photo(Msg::Photo)`, `ctx.pick_photo(Msg::Photo)` |
| Afficher une photo | `photo(&p).height(200)` dans `view` |
| Envoyer une photo au serveur | `Request::post(url).photo(&p)` |
| Enregistrer un vocal | `ctx.record(Msg::Debut)`, puis `ctx.stop_recording(Msg::Vocal)` ou `ctx.cancel_recording()` |
| Choisir une vidéo | `ctx.pick_video(Msg::Video)` |
| Choisir un document | `ctx.pick_file(Msg::Document)` : son nom est dans `media.name` |
| Envoyer un vocal, une vidéo ou un document | `Request::post(url).media(&m)` |
| Afficher un son, une vidéo, une photo en ligne | `audio(url, secondes)`, `video(url)`, `photo_at(url)` dans `view` |
| Envoyer le fichier dans un formulaire | `Request::post(url).media(&m).form("file")` |
| Afficher une carte | `map(latitude, longitude)` dans `view` |
| Notification, maintenant ou plus tard | `ctx.notify(notification, Msg::Fait)` |
| Position | `ctx.locate(Msg::Position)` |
| Appel, SMS, e-mail | `ctx.call(numero)`, `ctx.sms(numero, texte)`, `ctx.email(adresse, sujet, texte)` |
| Partager, copier, ouvrir un site | `ctx.share(texte)`, `ctx.copy(texte)`, `ctx.open(url)` |
| Vibrer | `ctx.vibrate()` |

Les notifications, la position et le micro demandent l'accord de l'utilisateur. Déclare-les dans `Cargo.toml` :

```toml
[package.metadata.p-rust]
permissions = ["notifications", "position", "micro"]
```

L'utilisateur peut refuser : traite toujours le cas `Err`. Les photos n'ont pas besoin d'autorisation.

À savoir :

- L'appel et le SMS sont préparés : c'est l'utilisateur qui appuie pour appeler ou envoyer.
- Sur Android, une notification prévue est perdue si le téléphone redémarre.
- Les notifications envoyées par un serveur marchent sur le web, avec `ctx.subscribe_push` : regarde `exemples/discussion`. Dans les applications Android, iPhone et ordinateur, elles ne sont pas encore disponibles.
- Dans le navigateur, certaines fonctions sont limitées. Sur iPhone, les notifications demandent d'ajouter la page à l'écran d'accueil.

`p-rust new essai --modele telephone` crée une application qui montre toutes ces fonctions.

## Faire le backend

Le backend est un programme à part, sur un serveur. Il peut être écrit en Rust, en Node.js, en PHP ou autre : il doit
seulement recevoir et rendre du JSON.

`exemples/carnet` est un exemple complet, avec comptes et notes. Lance le serveur dans un terminal :

```
cargo run -p carnet-serveur
```

et l'application dans un autre :

```
cd exemples/carnet/app
p-rust run web
```

Voici ce que ce serveur sait faire. Le même contrat peut être écrit dans n'importe quel langage :

| Requête | Envoie | Reçoit |
|---|---|---|
| `POST /inscription` | `{"nom", "mot_de_passe"}` | `{"nom", "jeton"}` |
| `POST /connexion` | `{"nom", "mot_de_passe"}` | `{"nom", "jeton"}` |
| `POST /deconnexion` | le jeton | rien |
| `GET /notes` | le jeton | `[{"id", "texte"}]` |
| `POST /notes` | le jeton, `{"texte"}` | `{"id", "texte"}` |
| `DELETE /notes/{id}` | le jeton | rien |

Avec Rust des deux côtés, l'application et le serveur partagent leurs types (`exemples/carnet/types`) : si tu changes
un champ, le compilateur montre tout ce qu'il faut corriger.

**Avant de mettre un serveur en ligne :**

- utilise HTTPS : les applications Android de P-Rust refusent HTTP, sauf vers ton ordinateur pendant le développement
- garde les mots de passe hachés, comme dans l'exemple, jamais en clair
- limite le nombre d'essais de connexion : l'exemple ne le fait pas
- vérifie sur le serveur à qui appartient chaque donnée
- ne mets aucune clé secrète dans l'application, car on peut la lire dans l'APK
- fais des sauvegardes de la base

## Fabriquer l'APK

```
p-rust build android
```

L'APK se trouve dans `target/p-rust/`. Il fonctionne à partir d'Android 8.

**Sans Android Studio** : crée un dépôt sur **ton** compte GitHub, qui peut rester privé, et envoies-y ton projet. Chaque
nouveau projet contient un fichier qui demande à GitHub de fabriquer l'APK. Il se télécharge dans l'onglet **Actions**.
Le dépôt de P-Rust sert seulement à télécharger le framework : ton code n'y va jamais.

Cet APK a une signature d'essai. Il s'installe à la main et se partage, mais il ne convient pas au Play Store.

Pour ajouter tes fichiers Android (une icône, par exemple), crée un dossier `android/` dans ton projet. Son contenu
remplace celui de P-Rust. L'exemple `boutique` le fait pour son icône.

## Publier sur le Play Store

1. Dans `Cargo.toml`, choisis ton vrai identifiant, par exemple `com.tonnom.tonapp`. Il est définitif.
2. Crée ta clé de signature, une seule fois. `keytool` est livré avec Java et Android Studio :

   ```
   keytool -genkeypair -v -keystore ma-cle.jks -alias ma-cle -keyalg RSA -keysize 4096 -validity 10000
   ```

   Garde ce fichier et son mot de passe en lieu sûr, avec une copie. Ne les mets jamais sur GitHub.
3. Donne la clé à P-Rust, puis fabrique le fichier :

   ```
   export P_RUST_CLE=ma-cle.jks
   export P_RUST_CLE_ALIAS=ma-cle
   export P_RUST_CLE_MOT_DE_PASSE='ton mot de passe'
   p-rust build play
   ```

   Sous Windows, dans PowerShell, écris `$env:P_RUST_CLE = "ma-cle.jks"`, et de même pour les autres.
4. Crée un compte développeur sur [Google Play Console](https://play.google.com/console), qui est payant, et envoie le
   fichier `.aab` de `target/p-rust/`.

À chaque mise à jour, augmente `version` dans `Cargo.toml`.

## Faire la version iPhone

Le même code Rust fonctionne sur iPhone, à partir d'iOS 17. Apple demande un Mac avec Xcode pour le compiler.

```
p-rust run ios      # essaie dans le simulateur
p-rust build ios    # prépare le projet Xcode
```

Pour installer sur un vrai iPhone ou publier, ouvre le projet créé par `p-rust build ios`, puis choisis ton équipe dans
**Signing & Capabilities**. Un compte Apple gratuit suffit pour essayer sur ton propre iPhone, pendant quelques jours.
L'App Store et TestFlight demandent le programme développeur payant.

**Sans Mac**, GitHub peut vérifier que l'application compile. Ajoute `.github/workflows/ios.yml` :

```yaml
name: iOS
on: [push, workflow_dispatch]
jobs:
  ios:
    runs-on: macos-15
    steps:
      - uses: actions/checkout@v4
      - run: cargo install --git https://github.com/Yagiz243/framework-rust p-rust-cli
      - run: p-rust run ios
      - run: sleep 5 && xcrun simctl io booted screenshot capture.png
      - uses: actions/upload-artifact@v4
        with: { name: capture, path: capture.png }
```

Cela donne une capture d'écran, pas une application à installer : pour cela, il faut la signature d'Apple.
Dans un dépôt privé, ces machines consomment vite les minutes gratuites de GitHub.

## Faire la version Windows

Il faut un PC sous Windows 10 ou 11, avec Rust et les
[Build Tools pour Visual Studio](https://visualstudio.microsoft.com/fr/visual-cpp-build-tools/) (coche
« Développement Desktop en C++ »). `p-rust doctor` dit s'il manque quelque chose. Puis :

```
p-rust build windows
```

Tu obtiens un seul fichier `.exe`, de quelques mégaoctets, à partager tel quel.

- Le code Rust de l'application tourne directement dans Windows : elle peut lire des fichiers et utiliser toutes les
  bibliothèques Rust. Entoure ce code de `#[cfg(windows)]` si l'application existe aussi sur téléphone.
- Sur grand écran, le menu passe sur le côté et les grilles prennent plus de colonnes.
- Les données restent dans `%LOCALAPPDATA%`, dans un dossier au nom de l'`id`.
- L'écran est dessiné par WebView2, déjà présent dans Windows 11 et dans presque tous les Windows 10.
- Sans signature payante, Windows affiche un avertissement au premier lancement : « Informations complémentaires »,
  puis « Exécuter quand même ».

Sans PC, GitHub peut fabriquer le `.exe` : copie `.github/workflows/windows.yml` du dépôt et garde les premières étapes.

## Faire la version Mac

Il faut un Mac avec Rust et les outils d'Apple, qui s'installent avec `xcode-select --install`. Xcode en entier n'est pas
nécessaire. Puis :

```
p-rust run mac      # l'ouvre dans une fenêtre
p-rust build mac    # fabrique le .app et un .zip à partager, dans target/p-rust/
```

- La même application marche sur les Mac Apple (M1 et suivants) et sur les Mac Intel, à partir de macOS 11.
- Elle a son icône, et un menu en français : copier, coller, plein écran, quitter.
- Les données restent dans `~/Library/Application Support`, dans un dossier au nom de l'`id`.
- La position et les notifications ne sont pas encore disponibles sur Mac.
- Sans compte Apple payant, macOS bloque le premier lancement d'une application téléchargée. La personne va dans
  **Réglages Système > Confidentialité et sécurité**, puis touche **Ouvrir quand même**. La signature et la
  vérification par Apple, qui évitent cette étape, ne sont pas encore faites par P-Rust.

**Sans Mac**, GitHub peut la fabriquer. Ajoute `.github/workflows/mac.yml` :

```yaml
name: Mac
on: workflow_dispatch
jobs:
  mac:
    runs-on: macos-15
    steps:
      - uses: actions/checkout@v4
      - run: cargo install --git https://github.com/Yagiz243/framework-rust p-rust-cli
      - run: p-rust build mac
      - uses: actions/upload-artifact@v4
        with: { name: mac, path: target/p-rust/*-mac.zip }
```

Lance-le dans l'onglet **Actions**, puis télécharge le résultat au même endroit. Dans un dépôt privé, ces machines
consomment vite les minutes gratuites de GitHub.

## Faire la version Linux

Le même code Rust, dans une vraie fenêtre. Sur Ubuntu ou Debian, installe d'abord ce qui dessine l'écran :

```
sudo apt install build-essential pkg-config libssl-dev libgtk-3-dev libwebkit2gtk-4.1-dev
```

Puis, dans le dossier de ton application :

```
p-rust run linux      # l'ouvre dans une fenêtre
p-rust build linux    # fabrique le programme, dans target/p-rust/
```

- Tu obtiens un seul fichier, de quelques mégaoctets. Chez la personne qui le reçoit, il faut `libwebkit2gtk-4.1-0`,
  déjà présent sur beaucoup de bureaux : `sudo apt install libwebkit2gtk-4.1-0`.
- Sur grand écran, le menu passe sur le côté et les grilles prennent plus de colonnes.
- Fabrique-le sur la version de Linux la plus ancienne que tu veux servir : il marchera aussi sur les plus récentes.
- Les données restent dans `~/.local/share`, dans un dossier au nom de l'`id`.
- Il n'y a pas encore de paquet `.deb`, ni d'icône ajoutée au menu.

`p-rust build desktop` fabrique pour l'ordinateur où tu es : Windows, Mac ou Linux.

## Tu ne connais pas Rust ?

Une application P-Rust s'écrit en Rust : il n'y a pas encore de façon de s'en passer. Mais il en faut peu pour commencer.

**1. Pars d'un modèle.** Crée une application avec `--modele boutique`, puis change les textes, les prix et les couleurs
dans `src/lib.rs`. Relance `p-rust run web` après chaque changement.

**2. Fais-toi aider par une IA.** Chaque nouveau projet contient `AGENTS.md`, un résumé de P-Rust fait pour les assistants.
Donne-lui ce fichier et ton `src/lib.rs`, puis demande par exemple : « Ajoute une page Contacts dans la barre du bas. »
Relis, puis lance `cargo test` et `p-rust run web`.

**3. Apprends le nécessaire.** Pour une application P-Rust, ces notions suffisent au début :

- les textes et les nombres : `String`, `i32`, `bool`
- les groupes de données : `struct` et `Vec`
- les choix : `enum`, `match` et `if`
- les valeurs absentes : `Option`

Les parties difficiles de Rust, comme les durées de vie ou les threads, ne servent presque jamais ici. Le
[livre de Rust](https://jimskapt.github.io/rust-book-fr/) existe en français : les chapitres 1 à 6 et 8 couvrent cette liste.
