//! Application d'essai : choisit une photo et l'envoie au serveur de `serveur.py`.
use p_rust::device::{self, Photo};
use p_rust::http::{Error, Request};
use p_rust::*;

const SERVEUR: &str = if cfg!(target_os = "android") { "http://10.0.2.2:3001/" } else { "http://localhost:3001/" };

#[derive(Default)]
pub struct Envoi {
    reponse: String,
}

#[derive(Clone)]
pub enum Msg {
    Choisir,
    Photo(Result<Photo, device::Error>),
    Reponse(Result<String, Error>),
}

impl App for Envoi {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Choisir => ctx.pick_photo(Msg::Photo),
            Msg::Photo(Ok(photo)) => ctx.send(Request::post(SERVEUR).photo(&photo), |r| Msg::Reponse(r.text())),
            Msg::Photo(Err(e)) => self.reponse = format!("{e:?}"),
            Msg::Reponse(r) => self.reponse = r.unwrap_or_else(|e| format!("{e:?}")),
        }
    }

    fn view(&self) -> Widget<Msg> {
        screen("Envoi", [button("Envoyer une photo").on_click(Msg::Choisir), text(&self.reponse)])
    }
}

export_app!(Envoi);
