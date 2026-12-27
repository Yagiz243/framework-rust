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
        self.form = Some(field);
        self.headers.retain(|(name, _)| !name.eq_ignore_ascii_case("content-type"));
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
    fn lit_les_reponses() {
        assert_eq!(Response::new(200, "[1,2]").json::<Vec<u8>>(), Ok(vec![1, 2]));
        assert_eq!(Response::new(0, "").json::<u8>(), Err(Error::Unreachable));
        assert_eq!(Response::new(401, "non").json::<u8>(), Err(Error::Status(401, "non".into())));
        assert!(matches!(Response::new(200, "x").json::<u8>(), Err(Error::Invalid(_))));
    }
}
