//! Every phone feature, one by one.
use p_rust::device::{Error, Notification, Photo, Position};
use p_rust::*;

#[derive(Default)]
pub struct Phone {
    photos: Vec<Photo>,
    /// The photo the user wants to delete.
    to_delete: Option<Photo>,
    position: Option<Position>,
    searching: bool,
    number: String,
    message: Option<String>,
}

#[derive(Clone)]
pub enum Msg {
    TakePhoto,
    PickPhoto,
    GotPhoto(Result<Photo, Error>),
    Delete(Photo),
    Confirm,
    Cancel,
    Notify(u32),
    Notified(u32, Result<(), Error>),
    Locate,
    Located(Result<Position, Error>),
    OpenMap,
    Number(String),
    Call,
    WriteSms,
    Share,
    Copy,
    Vibrate,
}

fn explain(error: Error) -> String {
    match error {
        Error::Denied => "Permission refused. You can give it in the phone settings.",
        Error::Cancelled => "Cancelled.",
        Error::Unavailable => "This device cannot do it right now.",
        Error::NotDeclared => "Add this permission to permissions, in Cargo.toml.",
    }
    .to_string()
}

impl App for Phone {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        self.message = None;
        match msg {
            Msg::TakePhoto => ctx.take_photo(Msg::GotPhoto),
            Msg::PickPhoto => ctx.pick_photo(Msg::GotPhoto),
            Msg::GotPhoto(Ok(photo)) => self.photos.insert(0, photo),
            Msg::GotPhoto(Err(e)) => self.message = Some(explain(e)),
            Msg::Delete(photo) => self.to_delete = Some(photo),
            Msg::Confirm => {
                if let Some(photo) = self.to_delete.take() {
                    ctx.delete_photo(&photo);
                    self.photos.retain(|p| *p != photo);
                }
            }
            Msg::Cancel => self.to_delete = None,
            Msg::Notify(seconds) => {
                let body = if seconds == 0 { "It was just sent." } else { "It was scheduled." };
                let notification = Notification::new(1, "Hello from P-Rust", body).after_seconds(seconds);
                ctx.notify(notification, move |r| Msg::Notified(seconds, r));
            }
            Msg::Notified(0, Ok(())) => self.message = Some("Notification sent.".into()),
            Msg::Notified(n, Ok(())) => {
                self.message = Some(format!("Notification in {n} seconds. You can leave the app."));
            }
            Msg::Notified(_, Err(e)) => self.message = Some(explain(e)),
            Msg::Locate => {
                self.searching = true;
                ctx.locate(Msg::Located);
            }
            Msg::Located(result) => {
                self.searching = false;
                match result {
                    Ok(position) => self.position = Some(position),
                    Err(e) => self.message = Some(explain(e)),
                }
            }
            Msg::OpenMap => {
                if let Some(p) = self.position {
                    ctx.open(format!("geo:{0},{1}?q={0},{1}", p.latitude, p.longitude));
                }
            }
            Msg::Number(number) => self.number = number,
            Msg::Call => ctx.call(self.number.trim()),
            Msg::WriteSms => ctx.sms(self.number.trim(), "Hello!"),
            Msg::Share => ctx.share("This app is written in Rust, with P-Rust."),
            Msg::Copy => {
                ctx.copy("Text copied from P-Rust");
                self.message = Some("Text copied.".into());
            }
            Msg::Vibrate => ctx.vibrate(),
        }
    }

    fn view(&self) -> Widget<Msg> {
        let mut body = Vec::new();
        body.extend(self.message.as_ref().map(|m| card([text(m)]).primary()));

        body.push(text("Photos").style(Style::Heading));
        body.push(row([
            button("Take").primary().on_click(Msg::TakePhoto),
            button("Choose").on_click(Msg::PickPhoto),
        ]));
        let thumbnails: Vec<_> = self
            .photos
            .iter()
            .map(|p| card([photo(p).height(130), button("Delete").on_click(Msg::Delete(p.clone()))]))
            .collect();
        body.push(grid(thumbnails));

        body.push(text("Notifications").style(Style::Heading));
        body.push(row([
            button("Now").on_click(Msg::Notify(0)),
            button("In 10 s").on_click(Msg::Notify(10)),
        ]));

        body.push(text("Location").style(Style::Heading));
        if self.searching {
            body.push(loading());
        } else {
            body.push(button("Where am I?").on_click(Msg::Locate));
        }
        if let Some(p) = self.position {
            body.push(card([
                pair("Latitude", format!("{:.4}", p.latitude)),
                pair("Longitude", format!("{:.4}", p.longitude)),
                pair("Accuracy", format!("{:.0} m", p.accuracy)),
                button("See on the map").on_click(Msg::OpenMap),
            ]));
        }

        body.push(text("Contact").style(Style::Heading));
        body.push(text_field("Number", &self.number).placeholder("+243…").on_input(Msg::Number));
        let (mut call, mut sms) = (button("Call"), button("SMS"));
        if !self.number.trim().is_empty() {
            call = call.on_click(Msg::Call);
            sms = sms.on_click(Msg::WriteSms);
        }
        body.push(row([call, sms]));

        body.push(text("More").style(Style::Heading));
        body.push(button("Share").on_click(Msg::Share));
        body.push(row([
            button("Copy").on_click(Msg::Copy),
            button("Vibrate").on_click(Msg::Vibrate),
        ]));

        let page = screen("Phone", body).subtitle("What P-Rust can do.");
        if self.to_delete.is_some() {
            page.dialog(dialog(
                "Delete the photo?",
                "It will be erased from this app.",
                ("Delete", Msg::Confirm),
                ("Keep", Msg::Cancel),
            ))
        } else {
            page
        }
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&self.photos).ok()
    }

    fn load(&mut self, saved: &str) {
        self.photos = serde_json::from_str(saved).unwrap_or_default();
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette {
                background: Color(0xf7f4fa),
                surface: Color(0xffffff),
                text: Color(0x1f1528),
                accent: Color(0x5b2a86),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x140e1a),
                surface: Color(0x241a2d),
                text: Color(0xf5effa),
                accent: Color(0xd3aef5),
                on_accent: Color(0x2f0f4d),
            },
            radius: 20,
            font: Font::Sans,
        }
    }
}

export_app!(Phone);

#[cfg(test)]
mod tests {
    use super::*;
    use p_rust::device::Device;
    use p_rust::http::Response;

    #[test]
    fn takes_then_deletes_a_photo() {
        let (mut app, mut ctx) = (Phone::default(), Ctx::default());
        app.update(Msg::TakePhoto, &mut ctx);
        let (request, msg) = ctx.answer_device(Response::new(200, r#"{"id":"a"}"#));
        assert_eq!(request, Device::TakePhoto);
        app.update(msg.unwrap(), &mut ctx);
        app.update(Msg::Delete(app.photos[0].clone()), &mut ctx);
        app.update(Msg::Confirm, &mut ctx);
        assert!(app.photos.is_empty());
        assert!(matches!(ctx.answer_device(Response::new(0, "")).0, Device::DeletePhoto(_)));
    }

    #[test]
    fn explains_a_refusal() {
        let (mut app, mut ctx) = (Phone::default(), Ctx::default());
        app.update(Msg::Locate, &mut ctx);
        let (_, msg) = ctx.answer_device(Response::new(403, ""));
        app.update(msg.unwrap(), &mut ctx);
        assert!(!app.searching && app.message.unwrap().contains("refused"));
    }

    #[test]
    fn prepares_an_sms() {
        let (mut app, mut ctx) = (Phone::default(), Ctx::default());
        app.update(Msg::Number("+243 99".into()), &mut ctx);
        app.update(Msg::WriteSms, &mut ctx);
        let (request, _) = ctx.answer_device(Response::new(0, ""));
        assert_eq!(request, Device::Open("sms:%2B243%2099?body=Hello%21".into()));
    }
}
