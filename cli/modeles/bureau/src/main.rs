//! La fenêtre d'une application P-Rust sur un ordinateur.
//! Le code Rust de l'application tourne ici, directement. La page ne fait que dessiner.
#![windows_subsystem = "windows"]
include!("reglages.rs");

use serde_json::Value;
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, WindowBuilder};
use wry::http::{Request, Response};
use wry::{NewWindowResponse, PermissionKind, PermissionResponse, WebContext, WebViewBuilder};

fn main() {
    std::panic::set_hook(Box::new(|panique| dire(&format!("{}\n\n{panique}", mot("The app stopped.", "L'application s'est arrêtée.")))));
    let dossier = dossier();
    let _ = std::fs::create_dir_all(&dossier);

    let boucle = EventLoopBuilder::<String>::with_user_event().build();
    let messages = boucle.create_proxy();
    #[cfg(target_os = "macos")]
    menu();
    essai(boucle.create_proxy());
    let icone = Icon::from_rgba(include_bytes!(concat!(env!("OUT_DIR"), "/icone.rgba")).to_vec(), 64, 64).ok();
    let fenetre = WindowBuilder::new();
    #[cfg(windows)]
    let fenetre = tao::platform::windows::WindowBuilderExtWindows::with_taskbar_icon(fenetre, icone.clone());
    let fenetre = fenetre
        .with_title(NOM)
        .with_window_icon(icone)
        .with_inner_size(LogicalSize::new(1080.0, 720.0))
        .with_min_inner_size(LogicalSize::new(360.0, 480.0))
        .build(&boucle)
        .expect("cannot open a window");

    let mut contexte = WebContext::new(Some(dossier.join("page")));
    let page = WebViewBuilder::new_with_web_context(&mut contexte)
        .with_initialization_script("window.PRUST=true")
        .with_asynchronous_custom_protocol("prust".into(), |_, demande, reponse| {
            if demande.uri().path() == "/internet" {
                std::thread::spawn(move || reponse.respond(internet(demande)));
            } else {
                reponse.respond(fichier(demande.uri().path()));
            }
        })
        .with_ipc_handler(move |message| drop(messages.send_event(message.into_body())))
        .with_permission_handler(|genre| match genre {
            PermissionKind::Notifications => PermissionResponse::Allow,
            _ => PermissionResponse::Default,
        })
        .with_navigation_handler(|adresse| {
            let ici = ["prust:", "http://prust.", "about:", "https://www.openstreetmap.org/export/embed"]
                .iter()
                .any(|debut| adresse.starts_with(debut));
            if !ici {
                ouvrir(&adresse);
            }
            ici
        })
        .with_new_window_req_handler(|adresse, _| {
            ouvrir(&adresse);
            NewWindowResponse::Deny
        })
        .with_url("prust://localhost/");

    // Pour les essais automatiques seulement : un robot peut piloter la fenêtre par ce port.
    #[cfg(windows)]
    let page = match option_env!("P_RUST_PORT_ESSAI") {
        Some(port) => wry::WebViewBuilderExtWindows::with_additional_browser_args(page, format!("--remote-debugging-port={port}")),
        None => page,
    };
    #[cfg(not(target_os = "linux"))]
    let page = page.build(&fenetre);
    #[cfg(target_os = "linux")]
    let page = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        page.build_gtk(fenetre.default_vbox().unwrap())
    };
    let page = match page {
        Ok(page) => page,
        Err(erreur) => {
            if !cfg!(windows) {
                return dire(&format!("{NOM} : {}\n\n{erreur}", mot("this computer cannot display it.", "impossible de l'afficher sur cet ordinateur.")));
            }
            dire(&format!(
                "{}\n\n{erreur}",
                mot(
                    "WebView2, Microsoft's display engine, is missing. Its page will open: install it, then start the app again.",
                    "Il manque WebView2, le moteur d'affichage de Microsoft. Sa page va s'ouvrir : installe-le, puis relance l'application."
                )
            ));
            ouvrir("https://developer.microsoft.com/microsoft-edge/webview2/consumer/");
            return;
        }
    };

    let etat = dossier.join("etat");
    let mut garde = String::new();
    boucle.run(move |evenement, _, suite| {
        *suite = ControlFlow::Wait;
        match evenement {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *suite = ControlFlow::Exit,
            Event::UserEvent(message) => {
                let Ok(message) = serde_json::from_str::<Value>(&message) else { return };
                if let (Some(_), Some(geste)) = (option_env!("P_RUST_ESSAI"), message["essai"].as_str()) {
                    let _ = page.evaluate_script(geste);
                    return;
                }
                let _ = page.evaluate_script(&appliquer(&message, &etat, &mut garde));
            }
            _ => {}
        }
    })
}

/// Pour les essais automatiques seulement : un robot dépose ici ce que la page doit faire.
fn essai(messages: tao::event_loop::EventLoopProxy<String>) {
    let Some(fichier) = option_env!("P_RUST_ESSAI") else { return };
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(300));
            if let Ok(geste) = std::fs::read_to_string(fichier) {
                let _ = std::fs::remove_file(fichier);
                let _ = messages.send_event(serde_json::json!({ "essai": geste }).to_string());
            }
        }
    });
}

/// Les mots de P-Rust suivent la langue de l'application, ou celle de l'ordinateur.
fn mot<'a>(anglais: &'a str, francais: &'a str) -> &'a str {
    let langue = if !LANGUE.is_empty() {
        LANGUE.to_string()
    } else if cfg!(target_os = "macos") {
        // La première ligne est « ( », la deuxième la langue préférée : « "fr-FR", ».
        let lue = std::process::Command::new("defaults").args(["read", "-g", "AppleLanguages"]).output();
        lue.map(|l| String::from_utf8_lossy(&l.stdout).lines().nth(1).unwrap_or("").trim().trim_matches('"').to_string()).unwrap_or_default()
    } else {
        ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|v| !v.is_empty())).unwrap_or_default()
    };
    if langue.starts_with("fr") { francais } else { anglais }
}

/// Le menu en haut de l'écran. Sur Mac, copier, coller et quitter au clavier passent par lui.
#[cfg(target_os = "macos")]
fn menu() {
    use muda::{Menu, PredefinedMenuItem as Choix, Submenu};
    let creer = || -> muda::Result<Menu> {
        let application = Submenu::with_items(
            NOM,
            true,
            &[
                &Choix::about(Some(&format!("{} {NOM}", mot("About", "À propos de"))), None),
                &Choix::separator(),
                &Choix::hide(Some(&format!("{} {NOM}", mot("Hide", "Masquer")))),
                &Choix::hide_others(Some(mot("Hide Others", "Masquer les autres"))),
                &Choix::show_all(Some(mot("Show All", "Tout afficher"))),
                &Choix::separator(),
                &Choix::quit(Some(&format!("{} {NOM}", mot("Quit", "Quitter")))),
            ],
        )?;
        let edition = Submenu::with_items(
            mot("Edit", "Édition"),
            true,
            &[
                &Choix::undo(Some(mot("Undo", "Annuler"))),
                &Choix::redo(Some(mot("Redo", "Rétablir"))),
                &Choix::separator(),
                &Choix::cut(Some(mot("Cut", "Couper"))),
                &Choix::copy(Some(mot("Copy", "Copier"))),
                &Choix::paste(Some(mot("Paste", "Coller"))),
                &Choix::select_all(Some(mot("Select All", "Tout sélectionner"))),
            ],
        )?;
        let fenetre = Submenu::with_items(
            mot("Window", "Fenêtre"),
            true,
            &[
                &Choix::minimize(Some(mot("Minimize", "Réduire"))),
                &Choix::fullscreen(Some(mot("Enter Full Screen", "Plein écran"))),
                &Choix::close_window(Some(mot("Close Window", "Fermer"))),
            ],
        )?;
        Menu::with_items(&[&application, &edition, &fenetre])
    };
    if let Ok(menu) = creer() {
        menu.init_for_nsapp();
        // Il sert tant que l'application est ouverte.
        std::mem::forget(menu);
    }
}

/// Transmet une action de la page à l'application, et rend le nouvel écran à dessiner.
fn appliquer(message: &Value, etat: &Path, garde: &mut String) -> String {
    let id = message["id"].as_u64().unwrap_or(0) as usize;
    let texte = message["body"].as_str().unwrap_or("");
    match message["op"].as_str().unwrap_or("") {
        "start" => {
            if let Ok(ancien) = std::fs::read_to_string(etat) {
                ecrire(&ancien);
                app::ui_load();
                *garde = ancien;
            }
            app::ui_start();
        }
        "click" => app::ui_click(id),
        "input" => {
            ecrire(texte);
            app::ui_input(id);
        }
        "visible" => app::ui_visible(id as u32),
        "response" => {
            ecrire(texte);
            app::ui_response(id as u32, message["status"].as_u64().unwrap_or(0) as u32);
        }
        _ => {}
    }
    app::ui_take_requests();
    let nouveau = lire(app::ui_saved_ptr(), app::ui_saved_len());
    if !nouveau.is_empty() && nouveau != *garde {
        // Écrit à côté puis renommé : une coupure de courant ne perd pas l'ancien fichier.
        let provisoire = etat.with_extension("nouveau");
        if std::fs::write(&provisoire, &nouveau).and_then(|()| std::fs::rename(&provisoire, etat)).is_ok() {
            *garde = nouveau;
        }
    }
    let ecran = lire(app::ui_ptr(), app::ui_len());
    let demandes = lire(app::ui_requests_ptr(), app::ui_requests_len());
    format!("PRUST_SHOW({},{ecran},{demandes})", message["n"])
}

fn ecrire(texte: &str) {
    let place = app::ui_input_buffer(texte.len());
    // `ui_input_buffer` vient de réserver exactement cette place.
    unsafe { std::ptr::copy_nonoverlapping(texte.as_ptr(), place, texte.len()) }
}

fn lire(debut: *const u8, longueur: usize) -> String {
    // L'application garde ce texte jusqu'à la prochaine action.
    String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(debut, longueur) }).into_owned()
}

fn fichier(chemin: &str) -> Response<Cow<'static, [u8]>> {
    let nom = if chemin == "/" { "index.html" } else { chemin.trim_start_matches('/') };
    let (statut, genre, corps) = match FICHIERS.iter().find(|(n, _)| *n == nom) {
        Some((nom, corps)) => (200, genre(nom), *corps),
        None => (404, "text/plain", &b"Introuvable"[..]),
    };
    Response::builder().status(statut).header("Content-Type", genre).body(Cow::Borrowed(corps)).unwrap()
}

fn genre(nom: &str) -> &'static str {
    match nom.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript",
        "css" => "text/css",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "svg" => "image/svg+xml",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

/// Une demande Internet part d'ici et non de la page : les serveurs n'ont rien à régler pour l'accepter.
fn internet(demande: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let (statut, corps) = envoyer(demande).unwrap_or_else(|raison| (0, raison.into_bytes()));
    Response::builder().header("x-statut", statut).body(Cow::Owned(corps)).unwrap()
}

fn envoyer(demande: Request<Vec<u8>>) -> Result<(u16, Vec<u8>), String> {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    static AGENT: std::sync::LazyLock<ureq::Agent> = std::sync::LazyLock::new(|| {
        let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
        ureq::Agent::config_builder()
            .tls_config(tls)
            .http_status_as_error(false)
            .timeout_global(Some(std::time::Duration::from_secs(60)))
            .build()
            .into()
    });
    let entete = demande.headers().get("x-demande").and_then(|v| v.to_str().ok()).ok_or("demande vide")?;
    let texte = percent_encoding::percent_decode_str(entete).decode_utf8().map_err(|e| e.to_string())?;
    let voulu: Value = serde_json::from_str(&texte).map_err(|e| e.to_string())?;
    let methode = voulu["method"].as_str().unwrap_or("GET");
    let mut envoi = ureq::http::Request::builder().method(methode).uri(voulu["url"].as_str().unwrap_or(""));
    for paire in voulu["headers"].as_array().into_iter().flatten() {
        envoi = envoi.header(paire[0].as_str().unwrap_or(""), paire[1].as_str().unwrap_or(""));
    }
    let corps = demande.into_body();
    let reponse = if corps.is_empty() && !matches!(methode, "POST" | "PUT" | "PATCH") {
        AGENT.run(envoi.body(()).map_err(|e| e.to_string())?)
    } else {
        AGENT.run(envoi.body(corps).map_err(|e| e.to_string())?)
    };
    let mut reponse = reponse.map_err(|e| e.to_string())?;
    let statut = reponse.status().as_u16();
    let corps = reponse.body_mut().with_config().limit(64 << 20).read_to_vec().map_err(|e| e.to_string())?;
    Ok((statut, corps))
}

/// Ouvre un lien dans le programme habituel : navigateur, courrier…
fn ouvrir(adresse: &str) {
    if ["http://", "https://", "mailto:", "tel:", "sms:"].iter().any(|debut| adresse.starts_with(debut)) {
        let _ = open::that_detached(adresse);
    }
}

/// Le dossier où l'application garde ses données.
fn dossier() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("HOME").map(|d| {
            PathBuf::from(d).join(if cfg!(target_os = "macos") { "Library/Application Support" } else { ".local/share" })
        })
    };
    base.unwrap_or_else(std::env::temp_dir).join(ID)
}

/// Un message important, même sans fenêtre.
fn dire(texte: &str) {
    eprintln!("{texte}");
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("osascript")
        .args(["-e", "on run argv", "-e", "display alert (item 1 of argv) message (item 2 of argv)", "-e", "end run", NOM, texte])
        .status();
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        let large = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
        unsafe { MessageBoxW(std::ptr::null_mut(), large(texte).as_ptr(), large(NOM).as_ptr(), MB_OK | MB_ICONERROR) };
    }
}
