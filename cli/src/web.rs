//! `p-rust build web` et `p-rust run web`
use crate::nouveau::ecrire;
use crate::projet::{copier, Projet};
use crate::Resultat;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};

const PAGE: &str = include_str!("../modeles/web/index.html");
const OUVRIER: &str = include_str!("../modeles/web/sw.js");
const MANIFESTE: &str = include_str!("../modeles/web/manifest.webmanifest");
const POLICES: [(&str, &[u8]); 5] = [
    ("figtree-400.woff2", include_bytes!("../modeles/web/fonts/figtree-400.woff2")),
    ("figtree-600.woff2", include_bytes!("../modeles/web/fonts/figtree-600.woff2")),
    ("figtree-700.woff2", include_bytes!("../modeles/web/fonts/figtree-700.woff2")),
    ("figtree-800.woff2", include_bytes!("../modeles/web/fonts/figtree-800.woff2")),
    ("LICENCE-Figtree.txt", include_bytes!("../modeles/web/fonts/LICENCE-Figtree.txt")),
];

pub fn construire() -> Resultat<PathBuf> {
    let projet = Projet::lire()?;
    let sortie = projet.compiler("wasm32-unknown-unknown", &[])?;
    let module = sortie.join(format!("{}.wasm", projet.bibliotheque));
    let wasm = std::fs::read(&module).map_err(|e| format!("{} : {e}", module.display()))?;
    let dossier = projet.sortie().join("web").join(&projet.paquet);
    pages(&projet, &base64(&wasm), &dossier)?;
    Ok(dossier)
}

/// Écrit la page et ce qui l'accompagne. Sans `wasm`, le code Rust tourne ailleurs : dans une fenêtre.
pub fn pages(projet: &Projet, wasm: &str, dossier: &Path) -> Resultat {
    let page = PAGE
        .replace("@@TITRE@@", &html(&projet.nom))
        .replace("@@RESUME@@", &html(&projet.description))
        .replace("@@LANGUE@@", &projet.langue)
        .replace("@@APP@@", &projet.id)
        .replace("@@WASM@@", wasm);
    ecrire(&dossier.join("index.html"), page.as_bytes())?;
    for (nom, contenu) in POLICES {
        ecrire(&dossier.join("fonts").join(nom), contenu)?;
    }
    ecrire(&dossier.join("sw.js"), OUVRIER.as_bytes())?;
    let nom = serde_json::Value::from(projet.nom.as_str()).to_string();
    let manifeste = MANIFESTE.replace("\"@@NOMJSON@@\"", &nom).replace("@@COULEUR@@", &projet.couleur);
    ecrire(&dossier.join("manifest.webmanifest"), manifeste.as_bytes())?;
    ecrire(&dossier.join("icon.png"), &projet.icone.clone().unwrap_or_else(|| crate::ios::icone(&projet.couleur)))?;
    // Le dossier `web/` de l'application passe par-dessus : son icône, par exemple.
    let ajouts = projet.dossier.join("web");
    if ajouts.is_dir() {
        copier(&ajouts, dossier)?;
    }
    Ok(())
}

pub fn lancer() -> Resultat {
    let dossier = construire()?;
    let serveur = (8080..8100)
        .find_map(|port| TcpListener::bind(("127.0.0.1", port)).ok())
        .ok_or("no free port between 8080 and 8099.")?;
    let adresse = serveur.local_addr().map_err(|e| e.to_string())?;
    println!("\nOpen http://localhost:{} in your browser (Ctrl+C to stop).", adresse.port());
    println!("After a change, stop the command and run it again.");
    for connexion in serveur.incoming().flatten() {
        let dossier = dossier.clone();
        std::thread::spawn(move || repondre(connexion, &dossier));
    }
    Ok(())
}

/// Un tout petit serveur : il ne donne que la page et les polices.
fn repondre(mut connexion: TcpStream, dossier: &Path) -> Option<()> {
    let mut ligne = String::new();
    let mut lecteur = BufReader::new(connexion.try_clone().ok()?);
    lecteur.read_line(&mut ligne).ok()?;
    let mut entete = String::new();
    while lecteur.read_line(&mut entete).ok()? > 2 {
        entete.clear();
    }
    let chemin = ligne.split(' ').nth(1)?.split('?').next()?;
    let trouve = match chemin {
        "/" | "/index.html" => Some(("index.html".to_string(), "text/html; charset=utf-8")),
        "/sw.js" => Some(("sw.js".to_string(), "text/javascript")),
        "/icon.png" => Some(("icon.png".to_string(), "image/png")),
        "/manifest.webmanifest" => Some(("manifest.webmanifest".to_string(), "application/manifest+json")),
        _ => POLICES
            .iter()
            .find(|(nom, _)| chemin == format!("/fonts/{nom}"))
            .map(|(nom, _)| (format!("fonts/{nom}"), "font/woff2")),
    };
    let (statut, genre, corps) = match trouve.and_then(|(f, g)| Some((g, std::fs::read(dossier.join(f)).ok()?))) {
        Some((genre, corps)) => ("200 OK", genre, corps),
        None => ("404 Not Found", "text/plain; charset=utf-8", b"Not found".to_vec()),
    };
    write!(
        connexion,
        "HTTP/1.1 {statut}\r\nContent-Type: {genre}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        corps.len()
    )
    .ok()?;
    connexion.write_all(&corps).ok()
}

pub fn html(texte: &str) -> String {
    texte.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn base64(octets: &[u8]) -> String {
    const LETTRES: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut sortie = String::with_capacity(octets.len().div_ceil(3) * 4);
    for bloc in octets.chunks(3) {
        let n = bloc.iter().fold(0u32, |n, o| n << 8 | *o as u32) << (8 * (3 - bloc.len()));
        for i in 0..4 {
            if i <= bloc.len() {
                sortie.push(LETTRES[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                sortie.push('=');
            }
        }
    }
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_en_base64() {
        assert_eq!(["", "f", "fo", "foo", "foob"].map(|t| base64(t.as_bytes())), ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]);
    }
}
