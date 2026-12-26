//! Requêtes Internet. L'afficheur fait l'envoi : `fetch` sur le web, la machine Java sur Android.
use crate::device::{Media, Photo};
use serde::{de::DeserializeOwned, Serialize};

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
    /// Photo envoyée à la place du corps.
    pub photo: Option<Photo>,
    /// Le nom du champ, quand le fichier part dans un formulaire.
    pub form: Option<&'static str>,
    /// Le nom du fichier dans ce formulaire. Vide : un nom est choisi.
    pub file_name: String,
}

impl Request {
    fn new(method: &'static str, url: impl Into<String>) -> Self {
        Request { method, url: url.into(), headers: Vec::new(), body: None, photo: None, form: None, file_name: String::new() }
    }

    pub fn get(url: impl Into<String>) -> Self {
        Self::new("GET", url)
    }

    pub fn post(url: impl Into<String>) -> Self {
        Self::new("POST", url)
    }

    pub fn put(url: impl Into<String>) -> Self {
        Self::new("PUT", url)
    }

    pub fn patch(url: impl Into<String>) -> Self {
        Self::new("PATCH", url)
    }

    pub fn delete(url: impl Into<String>) -> Self {
        Self::new("DELETE", url)
    }

    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Ajoute l'en-tête `Authorization: Bearer …`.
    pub fn bearer(self, token: &str) -> Self {
        self.header("Authorization", format!("Bearer {token}"))
    }

    /// Envoie une valeur en JSON.
    pub fn json(mut self, value: &impl Serialize) -> Self {
        self.body = Some(serde_json::to_string(value).expect("valeur impossible à écrire en JSON"));
        self.header("Content-Type", "application/json")
    }

    /// Envoie la photo ou le média dans un formulaire (`multipart/form-data`), sous ce nom de champ.
    /// Beaucoup de serveurs Node ou PHP attendent les fichiers ainsi.
    pub fn form(mut self, field: &'static str) -> Self {
        self.form = Some(field);
        self.headers.retain(|(name, _)| !name.eq_ignore_ascii_case("content-type"));
        self
    }

    /// Envoie une photo, au format JPEG, comme corps de la requête.
    pub fn photo(mut self, photo: &Photo) -> Self {
        self.photo = Some(photo.clone());
        self.header("Content-Type", "image/jpeg")
    }

    /// Envoie un son, une vidéo ou un document comme corps de la requête.
    pub fn media(mut self, media: &Media) -> Self {
        self.photo = Some(Photo { id: media.id.clone() });
        self.file_name = media.name.clone();
        self.header("Content-Type", &media.mime)
    }

    pub(crate) fn to_json(&self, id: u32) -> String {
        serde_json::json!({
            "id": id,
            "kind": "http",
            "method": self.method,
            "url": self.url,
            "headers": self.headers,
            "body": self.body,
            "photo": self.photo.as_ref().map(|p| &p.id),
            "form": self.form,
            "file_name": self.file_name,
        })
        .to_string()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Response {
    /// Statut HTTP, par exemple 200. Zéro si le serveur n'a pas pu être joint.
    pub status: u16,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// Pas de réseau, serveur arrêté ou réponse trop lente.
    Unreachable,
    /// Le serveur a répondu par une erreur.
    Status(u16, String),
    /// La réponse n'a pas la forme attendue.
    Invalid(String),
}

impl Response {
    /// Pour les tests.
    pub fn new(status: u16, body: impl Into<String>) -> Self {
        Response { status, body: body.into() }
    }

    /// Le texte de la réponse, si le serveur a répondu par un succès.
    pub fn text(self) -> Result<String, Error> {
        match self.status {
            0 => Err(Error::Unreachable),
            200..=299 => Ok(self.body),
            status => Err(Error::Status(status, self.body)),
        }
    }

    /// La valeur contenue dans la réponse JSON.
    pub fn json<T: DeserializeOwned>(self) -> Result<T, Error> {
        let body = self.text()?;
        serde_json::from_str(&body).map_err(|e| Error::Invalid(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_les_reponses() {
        assert_eq!(Response::new(200, "[1,2]").json::<Vec<u8>>(), Ok(vec![1, 2]));
        assert_eq!(Response::new(0, "").json::<u8>(), Err(Error::Unreachable));
        assert_eq!(Response::new(401, "non").json::<u8>(), Err(Error::Status(401, "non".into())));
        assert!(matches!(Response::new(200, "x").json::<u8>(), Err(Error::Invalid(_))));
    }
}
