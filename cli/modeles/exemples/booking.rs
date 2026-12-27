//! A booking form: dates, choices, slider, checkboxes and animations.
use p_rust::*;
use serde::{Deserialize, Serialize};

const CITIES: [&str; 6] = ["Kinshasa", "Matadi", "Goma", "Lubumbashi", "Kisangani", "Bukavu"];

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Trip {
    from: Option<usize>,
    to: Option<usize>,
    /// Like `2026-12-25`.
    day: String,
    /// Like `14:30`.
    time: String,
    luggage: f64,
    round_trip: bool,
    return_day: String,
    accepted: bool,
    sent: bool,
}

#[derive(Clone)]
pub enum Msg {
    From(usize),
    To(usize),
    Day(String),
    Time(String),
    Luggage(f64),
    RoundTrip,
    ReturnDay(String),
    Accept,
    Book,
    StartAgain,
}

impl Trip {
    /// What is filled in, and what must be.
    fn progress_made(&self) -> (usize, usize) {
        let mut fields = vec![
            self.from.is_some(),
            self.to.is_some(),
            !self.day.is_empty(),
            !self.time.is_empty(),
            self.accepted,
        ];
        if self.round_trip {
            fields.push(!self.return_day.is_empty());
        }
        (fields.iter().filter(|filled| **filled).count(), fields.len())
    }

    fn problem(&self) -> Option<&'static str> {
        if self.from.is_some() && self.from == self.to {
            return Some("Choose two different cities.");
        }
        // Written this way, dates compare like text.
        if self.round_trip && !self.return_day.is_empty() && self.return_day < self.day {
            return Some("The return is before the departure.");
        }
        None
    }

    fn ready(&self) -> bool {
        let (filled, total) = self.progress_made();
        filled == total && self.problem().is_none()
    }

    fn summary(&self) -> Widget<Msg> {
        let city = |i: Option<usize>| i.and_then(|i| CITIES.get(i)).copied().unwrap_or_default();
        let mut lines = vec![
            text("Request ready").style(Style::Title),
            pair("Route", format!("{} → {}", city(self.from), city(self.to))),
            pair("Departure", format!("{} at {}", self.day, self.time)),
        ];
        if self.round_trip {
            lines.push(pair("Return", &self.return_day));
        }
        lines.push(pair("Luggage", format!("{} kg", self.luggage)));
        card(lines).primary().animate(Animation::Zoom)
    }
}

impl App for Trip {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::From(i) => self.from = Some(i),
            Msg::To(i) => self.to = Some(i),
            Msg::Day(day) => self.day = day,
            Msg::Time(time) => self.time = time,
            Msg::Luggage(kilos) => self.luggage = kilos,
            Msg::RoundTrip => self.round_trip = !self.round_trip,
            Msg::ReturnDay(day) => self.return_day = day,
            Msg::Accept => self.accepted = !self.accepted,
            Msg::Book if self.ready() => {
                self.sent = true;
                ctx.vibrate();
            }
            Msg::Book => {}
            Msg::StartAgain => *self = Trip::default(),
        }
    }

    fn view(&self) -> Widget<Msg> {
        if self.sent {
            return screen(
                "All set",
                [
                    self.summary(),
                    text("This is a demo: no ticket is booked.").style(Style::Caption),
                    button("New trip").on_click(Msg::StartAgain),
                ],
            );
        }
        let (filled, total) = self.progress_made();
        let mut book = button("Prepare my request").primary();
        if self.ready() {
            book = book.on_click(Msg::Book);
        }
        let mut body = vec![
            progress(filled as f64 / total as f64),
            select("From", CITIES, self.from).placeholder("Choose a city").on_select(Msg::From),
            select("To", CITIES, self.to).placeholder("Choose a city").on_select(Msg::To),
            date_field("Departure day", &self.day).on_input(Msg::Day),
            time_field("Departure time", &self.time).on_input(Msg::Time),
            slider("Luggage", self.luggage, 0.0..=40.0).step(5.0).unit("kg").on_change(Msg::Luggage),
            switch("Round trip", self.round_trip).on_toggle(Msg::RoundTrip),
            reveal(self.round_trip, [date_field("Return day", &self.return_day).on_input(Msg::ReturnDay)]),
            checkbox("I accept the travel conditions", self.accepted).on_toggle(Msg::Accept),
        ];
        if let Some(problem) = self.problem() {
            body.push(text(problem).style(Style::Error).animate(Animation::Rise));
        }
        screen("Trip", body).subtitle("Fill in the fields to leave.").footer([book])
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }

    fn load(&mut self, saved: &str) {
        *self = serde_json::from_str(saved).unwrap_or_default();
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette {
                background: Color(0xeff6f8),
                surface: Color(0xffffff),
                text: Color(0x0d2430),
                accent: Color(0x0b6e8f),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x0b171d),
                surface: Color(0x15262e),
                text: Color(0xe8f3f7),
                accent: Color(0x7cd0ee),
                on_accent: Color(0x04222d),
            },
            radius: 18,
            font: Font::Sans,
        }
    }
}

export_app!(Trip);

#[cfg(test)]
mod tests {
    use super::*;

    fn fill(app: &mut Trip, messages: impl IntoIterator<Item = Msg>) {
        for msg in messages {
            app.update(msg, &mut Ctx::default());
        }
    }

    #[test]
    fn books_when_everything_is_filled() {
        let mut app = Trip::default();
        fill(&mut app, [Msg::From(0), Msg::To(1), Msg::Day("2027-01-05".into()), Msg::Book]);
        assert!(!app.sent);
        fill(&mut app, [Msg::Time("08:30".into()), Msg::Accept, Msg::Book]);
        assert!(app.sent);
    }

    #[test]
    fn refuses_a_return_before_the_departure() {
        let mut app = Trip::default();
        fill(&mut app, [Msg::Day("2027-01-05".into()), Msg::RoundTrip, Msg::ReturnDay("2027-01-02".into())]);
        assert_eq!(app.problem(), Some("The return is before the departure."));
    }
}
