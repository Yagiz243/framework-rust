# Écrire une application P-Rust

Ce résumé s'adresse aux assistants IA et aux développeurs. L'application tient dans `src/lib.rs`.
N'écris ni Kotlin, ni HTML, ni CSS : tout passe par les composants ci-dessous. N'invente pas de
composant : si un besoin n'est pas couvert, dis-le.

## Principe

1. `struct` : l'état de l'application.
2. `enum Msg` (`#[derive(Clone)]`) : tout ce qui peut arriver.
3. `update(&mut self, msg, ctx)` : change l'état. Jamais d'attente ni de `thread::sleep`.
4. `view(&self) -> Widget<Msg>` : décrit l'écran à partir de l'état.
5. `export_app!(MonApp);` une seule fois, à la fin.

L'état doit implémenter `Default`. Navigation : garde l'écran actif dans un `enum`, et choisis avec `match`.

## Composants

Mise en page : `screen(titre, [..])`, `column([..])`, `row([..])`, `list([..])`, `grid([..])` (2 colonnes),
`card([..])`, `divider()`, `wrap([..])` (passe à la ligne), `strip(largeur, [..])` (défile de côté).
Affichage : `text(x)`, `pair(libellé, valeur)`, `tag(x)`, `avatar(nom)`, `picture(art)`, `photo(&photo)`, `loading()`,
`time(secondes)` (heure Unix), `bubble(texte, de_moi)` (message de discussion), `progress(0.0 à 1.0)`, `photo_at(url)`,
`audio(url, secondes)`, `video(url)`, `map(latitude, longitude)`.
Actions : `button(x)`, `icon_button(Icon, libellé)`, `text_field(libellé, valeur)`, `switch(libellé, actif)`, `item(titre, coché)`,
`menu_item(icône, libellé, détail)`, `stepper(n)`, `chips([chip(libellé, choisi, msg)])`.
Formulaires : `checkbox(libellé, coché)`, `slider(libellé, valeur, 0.0..=100.0)`, `select(libellé, ["A", "B"], Option<usize>)`,
`date_field(libellé, "2026-12-25")`, `time_field(libellé, "14:30")` (texte vide : rien de choisi).
Réseau social : `banner(couverture, photo, nom)`, `people([(photo, nom)], texte)`, `story(StoryPage { .. })`,
`reels([reel(url).with([..]).action(Icon, libellé, actif, msg)])`, `search_bar(titre, détail)`,
`pin_map([pin(latitude, longitude, nom, choisi, msg)])`, `calendar(titre, décalage, [(DayLook::Free, Some(msg))])`,
`curve([1.0, 2.0], début, fin)`. `story` et `reels` se mettent seuls dans un écran ; `reels` accepte des `chips` au-dessus.
Animations : `reveal(visible, [..])` s'ouvre et se referme ; garde-le dans la vue même fermé.
`.animate(Animation::Fade / Rise / Zoom)`, en dernier, anime l'arrivée d'un composant.

Les enfants d'un même tableau `[..]` ou `vec![..]` sont tous des `Widget<Msg>`.

Méthodes :

| Composant | Méthodes |
|---|---|
| `screen` | `.subtitle(x)` `.on_back(msg)` `.action(Icon, libellé, msg)` `.cover(art)` `.footer([..])` `.stick_to_bottom()` `.dialog(dialog(titre, texte, (libellé, msg_oui), (libellé, msg_non)))` `.tabs([tab(libellé, Icon, choisi, msg).badge(n)])` `.header([..])` `.floating(Icon, libellé, msg)` `.sheet([..], msg_fermer)` `.notice(x)` `.on_refresh(msg)` |
| `text` | `.style(Style::Title / Heading / Body / Caption / Error / Display)` `.center()` `.on_click(msg)` `.one_line()` `.max_lines(n)` `.accent()` `.tint(couleur)` `.verified(oui)` `.badges([couleurs])` `.icon(Icon)` `.eyebrow()` `.fit()` |
| `button` | `.primary()` `.solid()` `.plain()` `.small()` `.icon(Icon)` `.on_click(msg)` ; sans `on_click`, il est désactivé |
| `icon_button` | `.primary()` `.plain()` `.small()` `.count(x)` `.dot(n)` `.active(oui)` `.on_click(msg)` |
| `bubble` | `.at(secondes)` `.status(1 à 3)` `.quote(nom, texte)` `.from(nom, photo, premier, dernier)` `.note(x)` `.highlight(oui)` `.faded()` `.on_long(msg)` `.with([..])` |
| `card` | `.primary()` `.flat()` `.flush()` `.chosen()` `.on_click(msg)` |
| `chips` | `.lines()` (onglets soulignés) `.swipe()` (balayer la page change d'onglet ; une seule rangée par écran) |
| `grid` | `.columns(n)` `.tight()` |
| `strip` | `.paged()` (une image par page, avec « 1/3 ») |
| `calendar` | `.arrows(Option<msg>, Option<msg>)` |
| `loading` | `.on_seen(msg)` pour charger la suite |
| `row` | `.top()` |
| `video` | `.ratio(l, h)` `.quiet()` `.on_click(msg)` `.on_double(msg)` |
| `text_field` | `.on_input(Msg::Variante)` `.on_submit(msg)` `.password()` `.multiline()` `.placeholder(x)` `.icon(Icon)` |
| `switch` | `.on_toggle(msg)` |
| `checkbox` | `.on_toggle(msg)` |
| `slider` | `.on_change(Msg::Variante)` (un `f64`) `.step(x)` `.unit("kg")` |
| `select` | `.on_select(Msg::Variante)` (un `usize`) `.placeholder(x)` |
| `date_field`, `time_field` | `.on_input(Msg::Variante)` (un `String`) `.placeholder(x)` |
| `item` | `.on_toggle(msg)` `.on_click(msg)` |
| `menu_item` | `.on_click(msg)` |
| `stepper` | `.on_less(msg)` `.on_more(msg)` |
| `pair` | `.strong()` |
| `photo`, `photo_at` | `.height(n)` `.size(n)` `.ratio(l, h)` `.round()` `.ring(oui)` `.fallback(nom)` `.overlay(titre, détail)` `.label(x)` `.favorite(oui, msg)` `.with_plus()` `.on_click(msg)` `.on_double(msg)` |
| `picture` | `.background(Color(0xrrggbb))` `.height(n)` `.size(n)` `.stamp(url)` |

`on_input` prend une variante qui contient un `String` : `Msg::Nom(String)` donne `.on_input(Msg::Nom)`.

Icônes : `Home`, `Search`, `Cart`, `Person`, `Settings`, `Favorite`, `FavoriteOutline`, `Bell`, `Receipt`, `Logout`, `Send`, `Chat`, `Add`, `Delete`,
`Mic`, `Image`, `Camera`, `Video`, `Place`, `Close`. Autre icône : `Icon::Path("tracé SVG sur 24 × 24")` ; un `~` devant la dessine au trait,
comme les icônes Lucide.

Apparence : `fn theme(&self) -> Theme` (couleurs claires et sombres, arrondi, police) et `fn look(&self) -> Look`
(`pill`, `glass`, `outline`, `compact`, `system_font`, `dark`, `button`), avec `..Default::default()`.

Illustrations : `Art { width, height, shapes: vec![Shape::path("M… Z", 0xrrggbb), Shape::ellipse(cx, cy, rx, ry, 0xrrggbb)] }`.

## Enregistrer

`fn save(&self) -> Option<String>` est appelé après chaque message, `fn load(&mut self, saved: &str)` au démarrage.
Utilise `serde_json`. N'enregistre jamais un mot de passe. Dans `load`, ignore les données illisibles.

## Internet

```rust
use p_rust::http::{Error, Request};

// Dans update :
ctx.send(Request::get("https://exemple.com/notes").bearer(&jeton), |r| Msg::Notes(r.json()));
ctx.send(Request::post(url).json(&donnees), |r| Msg::Envoye(r.json()));

// La réponse revient comme un message : Msg::Notes(Result<Vec<Note>, Error>)
```

`Error` vaut `Unreachable`, `Status(code, texte)` ou `Invalid(texte)`. Traite toujours l'erreur, et montre
`loading()` pendant l'attente. Première requête au démarrage : `fn start(&mut self, ctx: &mut Ctx<Msg>)`.
Seul HTTPS est accepté sur Android, sauf `10.0.2.2` et `localhost` pour le développement.
Ne mets aucune clé secrète dans l'application : tout le monde peut l'extraire d'un APK.

Temps réel (WebSocket), avec `use p_rust::live::Event;` : `ctx.connect(nom, "wss://…", Msg::Direct)`, `ctx.emit(nom, &valeur)`,
`ctx.emit_text(nom, texte)`, `ctx.disconnect(nom)`. `Event` vaut `Open`, `Message(String)` ou `Closed` ; `evenement.json()` lit un message. Après `Closed`,
rappelle `connect` avec `ctx.after(3000, Msg::Reconnecter)`. Un navigateur ne peut pas envoyer d'en-tête : mets le jeton dans le
premier message, à `Open`.

## Téléphone

Dans `update`, avec `use p_rust::device::{Error, Media, Notification, Photo, Position};` :

- avec réponse : `ctx.take_photo(f)`, `ctx.pick_photo(f)` (`Result<Photo, Error>`), `ctx.locate(f)` (`Result<Position, Error>`),
  `ctx.notify(Notification::new(id, titre, texte).after_seconds(n), f)` (`Result<(), Error>`)
- vocal, vidéo et document : `ctx.record(f)` (`Result<(), Error>`), `ctx.stop_recording(f)`, `ctx.pick_video(f)` et `ctx.pick_file(f)` (`Result<Media, Error>`),
  `ctx.cancel_recording()` ; envoi avec `Request::post(url).media(&media)`, et `.form("champ")` pour un formulaire
- sans réponse : `ctx.call(numero)`, `ctx.sms(numero, texte)`, `ctx.email(adresse, sujet, texte)`, `ctx.open(url)`,
  `ctx.share(texte)`, `ctx.copy(texte)`, `ctx.vibrate()`, `ctx.cancel_notification(id)`, `ctx.delete_photo(&photo)`

`f` est souvent une variante de `Msg`. `Error` vaut `Denied`, `Cancelled`, `Unavailable` ou `NotDeclared`.
Notifications, position et micro : ajoute `permissions = ["notifications", "position", "micro"]` sous `[package.metadata.p-rust]`.
Une `Photo` se garde avec `save` et s'envoie avec `Request::post(url).photo(&photo)`.
Il y a deux types `Error` : `p_rust::http::Error` et `p_rust::device::Error`. Renomme l'un des deux si tu utilises les deux.
Notifications venant d'un serveur : sur le web seulement, avec `ctx.subscribe_push`. Non disponible : Bluetooth.

## Tester

```rust
let (mut app, mut ctx) = (MonApp::default(), Ctx::default());
app.update(Msg::Charger, &mut ctx);
let (requete, msg) = ctx.answer(Response::new(200, "[]"));
app.update(msg, &mut ctx);
```

Pour le téléphone : `let (demande, msg) = ctx.answer_device(Response::new(403, ""));`, où `msg` est une `Option`.

Vérifie avec `cargo test`, puis `p-rust run web`.
