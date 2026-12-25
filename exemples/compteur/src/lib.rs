use p_rust::*;

#[derive(Default)]
pub struct Compteur {
    total: i32,
}

#[derive(Clone)]
pub enum Msg {
    Ajouter,
    Retirer,
    Remettre,
}

impl App for Compteur {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _: &mut Ctx<Msg>) {
        match msg {
            Msg::Ajouter => self.total += 1,
            Msg::Retirer => self.total -= 1,
            Msg::Remettre => self.total = 0,
        }
    }

    fn view(&self) -> Widget<Msg> {
        let mut remettre = button("Remettre à zéro");
        if self.total != 0 {
            remettre = remettre.on_click(Msg::Remettre);
        }
        column([
            text("Bonjour !").style(Style::Title),
            text(self.total).style(Style::Display),
            row([
                button("Retirer").on_click(Msg::Retirer),
                button("Ajouter").primary().on_click(Msg::Ajouter),
            ]),
            remettre,
        ])
    }
}

export_app!(Compteur);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compte_et_remet_a_zero() {
        let mut rt = Runtime::<Compteur>::default();
        assert!(rt.json().contains("\"value\":\"0\""));
        assert!(rt.json().contains("\"click\":null"));
        rt.click(1);
        rt.click(1);
        rt.click(0);
        rt.click(99);
        assert!(rt.json().contains("\"value\":\"1\""));
        rt.click(2);
        assert!(rt.json().contains("\"value\":\"0\""));
    }
}
