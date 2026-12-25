# P-Rust

Des applications mobiles écrites en Rust, du bouton jusqu'aux données. P-Rust les affiche avec
Jetpack Compose sur Android, et dans une page web pour les essayer partout.

```
cargo install --git https://github.com/Yagiz243/framework-rust p-rust-cli
p-rust new mon-app
cd mon-app
p-rust run web
```

**[Lire le guide](GUIDE.md)** : installation, première application, Internet, backend et publication.

P-Rust est jeune : l'API peut encore changer, et iOS n'est pas encore pris en charge.

## Essayer les exemples

| Application | Web | Android |
|---|---|---|
| Wenze, un marché | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/wenze.html) | [wenze.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/wenze.apk) |
| Mes tâches | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/taches.html) | [taches.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/taches.apk) |
| Compteur | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/index.html) | [compteur.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/compteur.apk) |
| Téléphone, toutes les fonctions | [ouvrir](https://raw.githack.com/Yagiz243/framework-rust/main/docs/telephone.html) | [telephone.apk](https://github.com/Yagiz243/framework-rust/releases/download/essai/telephone.apk) |

Ce sont des démonstrations : les produits et les prix sont inventés, et rien n'est payé.
Un autre exemple, `exemples/carnet`, a une vraie connexion et un serveur en Rust. Il se lance sur ton ordinateur.

## Le dépôt

- `p-rust/` : le framework
- `cli/` : l'outil `p-rust`, avec les afficheurs web et Android
- `exemples/` : les applications
- `docs/` : les pages web construites par `outils/pages.sh`

`cargo test --workspace` lance les tests. À chaque envoi, GitHub Actions fabrique les APK et les essaie dans un émulateur.

## Licence

P-Rust est sous licence [MIT](LICENSE). La police Figtree est sous SIL Open Font License (voir `docs/fonts`),
et les icônes viennent de Material Icons (Apache 2.0).

P-Rust est un projet indépendant. Il n'est ni affilié à la Rust Foundation, ni approuvé par elle.
