//! Internet requests. The renderer sends them: `fetch` on the web, the Java machine on Android.
use crate::device::{Media, Photo};
use serde::{de::DeserializeOwned, Serialize};

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
    /// Photo sent instead of the body.
    pub photo: Option<Photo>,
    /// The name of the field, when the file goes in a form.
    pub form: Option<&'static str>,
    /// The name of the file in this form. Empty: a name is chosen.
    pub file_name: String,
    /// Only this part of the file is sent: where it starts and its length, in bytes.
    pub part: Option<(u64, u64)>,
}

impl Request {
    fn new(method: &'static str, url: impl Into<String>) -> Self {
        Request { method, url: url.into(), headers: Vec::new(), body: None, photo: None, form: None, file_name: String::new(), part: None }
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

    /// Adds the `Authorization: Bearer …` header.
    pub fn bearer(self, token: &str) -> Self {
        self.header("Authorization", format!("Bearer {token}"))
    }

    /// Sends a value as JSON.
    pub fn json(mut self, value: &impl Serialize) -> Self {
        self.body = Some(serde_json::to_string(value).expect("this value cannot be written as JSON"));
        self.header("Content-Type", "application/json")
    }

    /// Sends the photo or media in a form (`multipart/form-data`), under this field name.
    /// Many Node or PHP servers expect files this way.
    pub fn form(mut self, field: &'static str) -> Self {
        // The Content-Type stays: it is the type of the file, which goes in the form.
        self.form = Some(field);
        self
    }

    /// Sends a photo, as JPEG, as the body of the request.
    pub fn photo(mut self, photo: &Photo) -> Self {
        self.photo = Some(photo.clone());
        self.header("Content-Type", "image/jpeg")
    }

    /// Sends a sound, a video or a document as the body of the request.
    pub fn media(mut self, media: &Media) -> Self {
        self.photo = Some(Photo { id: media.id.clone() });
        self.file_name = media.name.clone();
        self.header("Content-Type", &media.mime)
    }

    /// Sends only a part of the media, starting at this byte. Big files travel in parts:
    /// after a network cut, only the missing parts are sent again.
    /// Storages such as S3 or R2 give one address per part. Not for forms.
    pub fn part(mut self, start: u64, length: u64) -> Self {
        self.part = Some((start, length));
        self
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
            "part": self.part,
        })
        .to_string()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Response {
    /// HTTP status, for example 200. Zero if the server could not be reached.
    pub status: u16,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// No network, server stopped or answer too slow.
    Unreachable,
    /// The server answered with an error.
    Status(u16, String),
    /// The answer does not have the expected shape.
    Invalid(String),
}

impl Response {
    /// For tests.
    pub fn new(status: u16, body: impl Into<String>) -> Self {
        Response { status, body: body.into() }
    }

    /// The text of the answer, if the server answered with a success.
    pub fn text(self) -> Result<String, Error> {
        match self.status {
            0 => Err(Error::Unreachable),
            200..=299 => Ok(self.body),
            status => Err(Error::Status(status, self.body)),
        }
    }

    /// The value contained in the JSON answer.
    pub fn json<T: DeserializeOwned>(self) -> Result<T, Error> {
        let body = self.text()?;
        serde_json::from_str(&body).map_err(|e| Error::Invalid(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envoie_un_morceau_de_video() {
        let film: Media = serde_json::from_str(r#"{"id":"v.mp4","mime":"video/mp4","size":40}"#).unwrap();
        let v: serde_json::Value = serde_json::from_str(&Request::put("https://r2/2").media(&film).part(16, 16).to_json(1)).unwrap();
        assert_eq!((film.size, &v["part"], &v["photo"]), (40, &serde_json::json!([16, 16]), &serde_json::json!("v.mp4")));
    }

    #[test]
    fn lit_les_reponses() {
        assert_eq!(Response::new(200, "[1,2]").json::<Vec<u8>>(), Ok(vec![1, 2]));
        assert_eq!(Response::new(0, "").json::<u8>(), Err(Error::Unreachable));
        assert_eq!(Response::new(401, "non").json::<u8>(), Err(Error::Status(401, "non".into())));
        assert!(matches!(Response::new(200, "x").json::<u8>(), Err(Error::Invalid(_))));
    }
}
