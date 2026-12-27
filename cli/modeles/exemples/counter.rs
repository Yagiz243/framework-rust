use p_rust::*;

// 1. The state: what the app remembers.
#[derive(Default)]
struct Counter { total: i32 }

// 2. The messages: what can happen.
#[derive(Clone)]
enum Msg { Add }

impl App for Counter {
    type Msg = Msg;

    // A message arrives: change the state.
    fn update(&mut self, msg: Msg, _ctx: &mut Ctx<Msg>) {
        match msg {
            Msg::Add => self.total += 1,
        }
    }

    // 3. The screen, described from the state.
    fn view(&self) -> Widget<Msg> {
        screen("Counter", [
            text(self.total).style(Style::Display),
            button("Add").primary().on_click(Msg::Add),
        ])
    }
}

export_app!(Counter);
