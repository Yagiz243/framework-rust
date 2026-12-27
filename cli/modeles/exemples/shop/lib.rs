//! Wenze, a demo market: simulated sign-in, catalogue, favourites and cart.
mod art;

use serde::{Deserialize, Serialize};
use p_rust::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Aisle {
    Fruit,
    Vegetables,
    Fresh,
}

impl Aisle {
    fn name(self) -> &'static str {
        match self {
            Aisle::Fruit => "Fruit",
            Aisle::Vegetables => "Vegetables",
            Aisle::Fresh => "Bread and fish",
        }
    }
}

struct Product {
    name: &'static str,
    art: fn() -> Art,
    background: u32,
    aisle: Aisle,
    price: u32,
    unit: &'static str,
    description: &'static str,
}

// Products and prices made up for the demo.
const PRODUCTS: [Product; 8] = [
    Product { name: "Mango", art: art::mango, background: 0xffe6b8, aisle: Aisle::Fruit, price: 1500, unit: "each", description: "Ripe, sweet and juicy. Eat it as it is or drink it as juice." },
    Product { name: "Pineapple", art: art::pineapple, background: 0xfdf0bd, aisle: Aisle::Fruit, price: 3500, unit: "each", description: "Fragrant and golden inside. Slice it and serve it cold." },
    Product { name: "Avocado", art: art::avocado, background: 0xdfeebd, aisle: Aisle::Fruit, price: 1000, unit: "each", description: "Soft and mild. Perfect in a salad or mashed on bread." },
    Product { name: "Tomato", art: art::tomato, background: 0xffd9d0, aisle: Aisle::Vegetables, price: 2500, unit: "a basket", description: "Red and firm, ready for sauce or salad." },
    Product { name: "Banana", art: art::banana, background: 0xfff3c7, aisle: Aisle::Fruit, price: 2000, unit: "for six", description: "Six sweet bananas, for a snack or breakfast." },
    Product { name: "Chilli", art: art::chilli, background: 0xffdcd2, aisle: Aisle::Vegetables, price: 800, unit: "a handful", description: "Very hot. A little is enough for the whole pot." },
    Product { name: "Fish", art: art::fish, background: 0xd3eaf4, aisle: Aisle::Fresh, price: 9000, unit: "each", description: "Gutted and cleaned, ready to grill or steam." },
    Product { name: "Bread", art: art::bread, background: 0xf5e3c6, aisle: Aisle::Fresh, price: 1200, unit: "a loaf", description: "Golden crust and soft crumb, baked this morning." },
];

const DELIVERY: u32 = 2000;

#[derive(Clone, Copy, PartialEq)]
pub enum Section {
    Home,
    Catalogue,
    Cart,
    Profile,
}

/// A screen opened on top of the tabs.
#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    Product(usize),
    Confirmation,
    Orders,
    Favourites,
}

#[derive(Serialize, Deserialize)]
struct Order {
    number: u32,
    items: u32,
    total: u32,
}

/// What is stored. The password is never part of it.
#[derive(Serialize, Deserialize)]
struct Saved {
    user: Option<String>,
    /// Product number and quantity.
    cart: Vec<(usize, u32)>,
    orders: Vec<Order>,
    notifications: bool,
    #[serde(default)]
    favourites: Vec<usize>,
}

pub struct Shop {
    saved: Saved,
    name: String,
    password: String,
    error: Option<&'static str>,
    section: Section,
    page: Option<Page>,
    /// Quantity chosen on the product page.
    quantity: u32,
    search: String,
    aisle: Option<Aisle>,
}

#[derive(Clone)]
pub enum Msg {
    Name(String),
    Password(String),
    SignIn,
    SignOut,
    GoTo(Section),
    Search(String),
    Filter(Option<Aisle>),
    Open(Page),
    Close,
    Quantity(u32),
    AddQuantity(usize),
    Favourite(usize),
    Add(usize),
    Remove(usize),
    PlaceOrder,
    Notifications,
}

impl Default for Shop {
    fn default() -> Self {
        Shop {
            saved: Saved {
                user: None,
                cart: Vec::new(),
                orders: Vec::new(),
                notifications: true,
                favourites: Vec::new(),
            },
            name: String::new(),
            password: String::new(),
            error: None,
            section: Section::Home,
            page: None,
            quantity: 1,
            search: String::new(),
            aisle: None,
        }
    }
}

/// 12500 becomes "12,500 FC".
fn price(amount: u32) -> String {
    let digits = amount.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out + "\u{a0}FC"
}

fn plural(n: u32, word: &str) -> String {
    format!("{n} {word}{}", if n > 1 { "s" } else { "" })
}

impl Shop {
    fn items(&self) -> u32 {
        self.saved.cart.iter().map(|(_, n)| n).sum()
    }

    fn subtotal(&self) -> u32 {
        self.saved.cart.iter().map(|(i, n)| PRODUCTS[*i].price * n).sum()
    }

    fn quantity_in_cart(&self, i: usize) -> u32 {
        self.saved.cart.iter().find(|(j, _)| *j == i).map_or(0, |(_, n)| *n)
    }

    fn add(&mut self, i: usize, count: u32) {
        match self.saved.cart.iter_mut().find(|(j, _)| *j == i) {
            Some((_, n)) => *n = (*n + count).min(99),
            None => self.saved.cart.push((i, count)),
        }
    }

    fn tabs(&self) -> [Tab<Msg>; 4] {
        let section = |name, icon, target| tab(name, icon, self.section == target, Msg::GoTo(target));
        [
            section("Home", Icon::Home, Section::Home),
            section("Catalogue", Icon::Search, Section::Catalogue),
            section("Cart", Icon::Cart, Section::Cart).badge(self.items()),
            section("Profile", Icon::Person, Section::Profile),
        ]
    }

    fn sign_in_page(&self) -> Widget<Msg> {
        let mut body = vec![
            text("Sign in").style(Style::Title),
            text_field("Name", &self.name)
                .placeholder("Your first name")
                .on_input(Msg::Name),
            text_field("Password", &self.password)
                .password()
                .placeholder("4 characters or more")
                .on_input(Msg::Password)
                .on_submit(Msg::SignIn),
        ];
        if let Some(error) = self.error {
            body.push(text(error).style(Style::Error));
        }
        body.push(button("Sign in").primary().on_click(Msg::SignIn));
        body.push(
            text("Demo: choose a fake password.").style(Style::Caption).center(),
        );
        screen("Wenze", body)
            .subtitle("The fresh market, in your pocket.")
            .cover(art::crate_of_food())
    }

    fn home_page(&self, name: &str) -> Widget<Msg> {
        let mut cheapest: Vec<usize> = (0..PRODUCTS.len()).collect();
        cheapest.sort_by_key(|i| PRODUCTS[*i].price);
        screen(format!("Hello, {name}"), [
            card([row([
                column([
                    text("Fresh fruit").style(Style::Title),
                    text("Mangoes, pineapples, avocados and bananas.").style(Style::Caption),
                    button("See the fruit").on_click(Msg::Filter(Some(Aisle::Fruit))),
                ]),
                picture(art::pineapple()).size(118),
            ])])
            .primary(),
            text("Popular").style(Style::Heading),
            grid((0..4).map(tile).collect::<Vec<_>>()),
            text("Low prices").style(Style::Heading),
            list(cheapest.into_iter().take(3).map(line).collect::<Vec<_>>()),
        ])
        .subtitle("What are we cooking today?")
        .tabs(self.tabs())
    }

    fn catalogue_page(&self) -> Widget<Msg> {
        let wanted = self.search.trim().to_lowercase();
        let found: Vec<usize> = (0..PRODUCTS.len())
            .filter(|i| PRODUCTS[*i].name.to_lowercase().contains(&wanted))
            .filter(|i| self.aisle.is_none_or(|r| r == PRODUCTS[*i].aisle))
            .collect();
        let filter = |name, aisle| chip(name, self.aisle == aisle, Msg::Filter(aisle));
        let mut body = vec![
            text_field("", &self.search)
                .icon(Icon::Search)
                .placeholder("Search for a product")
                .on_input(Msg::Search),
            chips([
                filter("All", None),
                filter(Aisle::Fruit.name(), Some(Aisle::Fruit)),
                filter(Aisle::Vegetables.name(), Some(Aisle::Vegetables)),
                filter(Aisle::Fresh.name(), Some(Aisle::Fresh)),
            ]),
        ];
        if found.is_empty() {
            body.push(text("No product found").style(Style::Heading));
            body.push(text("Try another word or choose All."));
        } else {
            body.push(text(plural(found.len() as u32, "product")).style(Style::Caption));
            body.push(grid(found.into_iter().map(tile).collect::<Vec<_>>()));
        }
        screen("Catalogue", body).tabs(self.tabs())
    }

    fn product_page(&self, i: usize) -> Widget<Msg> {
        let p = &PRODUCTS[i];
        let favourite = self.saved.favourites.contains(&i);
        let (icon, label) = if favourite {
            (Icon::Favorite, "Remove from favourites")
        } else {
            (Icon::FavoriteOutline, "Add to favourites")
        };
        let mut body = vec![
            picture((p.art)()).background(Color(p.background)).height(270),
            row([
                column([text(price(p.price)).style(Style::Title), text(p.unit).style(Style::Caption)]),
                tag(p.aisle.name()),
            ]),
            text(p.description),
        ];
        let already = self.quantity_in_cart(i);
        if already > 0 {
            body.push(divider());
            body.push(pair("In your cart", already));
        }
        let mut quantity = stepper(self.quantity);
        if self.quantity > 1 {
            quantity = quantity.on_less(Msg::Quantity(self.quantity - 1));
        }
        if self.quantity < 20 {
            quantity = quantity.on_more(Msg::Quantity(self.quantity + 1));
        }
        screen(p.name, body)
            .on_back(Msg::Close)
            .action(icon, label, Msg::Favourite(i))
            .footer([row([
                quantity,
                button(format!("Add {}", price(p.price * self.quantity)))
                    .primary()
                    .on_click(Msg::AddQuantity(i)),
            ])])
    }

    fn cart_page(&self) -> Widget<Msg> {
        if self.saved.cart.is_empty() {
            return screen("Cart", [
                picture(art::crate_of_food()).height(200),
                text("Your cart is empty").style(Style::Heading).center(),
                text("Add products and find them here.").center(),
                button("See the catalogue").primary().on_click(Msg::Filter(None)),
            ])
            .tabs(self.tabs());
        }
        let mut body: Vec<_> = self
            .saved
            .cart
            .iter()
            .map(|&(i, n)| {
                let p = &PRODUCTS[i];
                card([row([
                    picture((p.art)()).background(Color(p.background)).size(68),
                    column([
                        text(p.name).style(Style::Heading),
                        text(price(p.price * n)).style(Style::Caption),
                    ]),
                    stepper(n).on_less(Msg::Remove(i)).on_more(Msg::Add(i)),
                ])])
            })
            .collect();
        body.push(card([
            pair("Subtotal", price(self.subtotal())),
            pair("Delivery", price(DELIVERY)),
            divider(),
            pair("Total", price(self.subtotal() + DELIVERY)).strong(),
        ]));
        body.push(text("Demo: no payment.").style(Style::Caption).center());
        screen("Cart", body)
            .subtitle(plural(self.items(), "item"))
            .footer([button("Place the order").primary().on_click(Msg::PlaceOrder)])
            .tabs(self.tabs())
    }

    fn confirmation_page(&self) -> Widget<Msg> {
        let mut body = vec![
            picture(art::success()).height(190),
            text("Thank you for your order").style(Style::Title).center(),
        ];
        if let Some(c) = self.saved.orders.last() {
            body.push(card([
                pair("Order", format!("no. {}", c.number)),
                pair("Items", c.items),
                divider(),
                pair("Total", price(c.total)).strong(),
            ]));
        }
        body.push(text("Demo: nothing will be delivered or paid.").style(Style::Caption).center());
        screen("All set", body).on_back(Msg::Close).footer([
            button("See my orders").primary().on_click(Msg::Open(Page::Orders)),
        ])
    }

    fn orders_page(&self) -> Widget<Msg> {
        let body: Vec<_> = if self.saved.orders.is_empty() {
            vec![text("You have not placed an order yet.")]
        } else {
            let order_card = |c: &Order| {
                card([
                    row([
                        text(format!("Order no. {}", c.number)).style(Style::Heading),
                        tag("Being prepared"),
                    ]),
                    pair(plural(c.items, "item"), price(c.total)),
                ])
            };
            self.saved.orders.iter().rev().map(order_card).collect()
        };
        screen("My orders", body).on_back(Msg::Close)
    }

    fn favourites_page(&self) -> Widget<Msg> {
        let body = if self.saved.favourites.is_empty() {
            text("Tap the heart on a product to keep it here.")
        } else {
            grid(self.saved.favourites.iter().copied().map(tile).collect::<Vec<_>>())
        };
        screen("My favourites", [body]).on_back(Msg::Close)
    }

    fn profile_page(&self, name: &str) -> Widget<Msg> {
        screen("Profile", [
            card([row([
                avatar(name),
                column([
                    text(name).style(Style::Heading),
                    text("Demo account").style(Style::Caption),
                ]),
            ])]),
            menu_item(Icon::Receipt, "My orders", self.saved.orders.len())
                .on_click(Msg::Open(Page::Orders)),
            menu_item(Icon::Favorite, "My favourites", self.saved.favourites.len())
                .on_click(Msg::Open(Page::Favourites)),
            switch("Notifications", self.saved.notifications).on_toggle(Msg::Notifications),
            button("Sign out").on_click(Msg::SignOut),
        ])
        .tabs(self.tabs())
    }
}

fn tile(i: usize) -> Widget<Msg> {
    let p = &PRODUCTS[i];
    card([
        picture((p.art)()).background(Color(p.background)).height(128),
        text(p.name).style(Style::Heading),
        text(format!("{}, {}", price(p.price), p.unit)).style(Style::Caption),
    ])
    .on_click(Msg::Open(Page::Product(i)))
}

fn line(i: usize) -> Widget<Msg> {
    let p = &PRODUCTS[i];
    card([row([
        picture((p.art)()).background(Color(p.background)).size(60),
        column([text(p.name).style(Style::Heading), text(p.unit).style(Style::Caption)]),
        tag(price(p.price)),
    ])])
    .on_click(Msg::Open(Page::Product(i)))
}

impl App for Shop {
    type Msg = Msg;

    fn update(&mut self, msg: Msg, _: &mut Ctx<Msg>) {
        match msg {
            Msg::Name(text) => self.name = text,
            Msg::Password(text) => self.password = text,
            Msg::SignIn => {
                let name = self.name.trim().to_string();
                self.error = if name.is_empty() {
                    Some("Write your name.")
                } else if self.password.chars().count() < 4 {
                    Some("The password needs at least 4 characters.")
                } else {
                    None
                };
                if self.error.is_none() {
                    // Later, this is where the server will be asked.
                    self.saved.user = Some(name);
                    self.password.clear();
                    self.section = Section::Home;
                }
            }
            Msg::Filter(aisle) => {
                self.aisle = aisle;
                self.section = Section::Catalogue;
            }
            Msg::SignOut => *self = Shop::default(),
            Msg::GoTo(section) => self.section = section,
            Msg::Search(text) => self.search = text,
            Msg::Open(page) => {
                self.page = Some(page);
                self.quantity = 1;
            }
            Msg::Close => self.page = None,
            Msg::Quantity(n) => self.quantity = n,
            Msg::AddQuantity(i) => {
                self.add(i, self.quantity);
                self.quantity = 1;
            }
            Msg::Favourite(i) => {
                if self.saved.favourites.contains(&i) {
                    self.saved.favourites.retain(|j| *j != i);
                } else {
                    self.saved.favourites.push(i);
                }
            }
            Msg::Add(i) => self.add(i, 1),
            Msg::Remove(i) => {
                if let Some((_, n)) = self.saved.cart.iter_mut().find(|(j, _)| *j == i) {
                    *n -= 1;
                }
                self.saved.cart.retain(|(_, n)| *n > 0);
            }
            Msg::PlaceOrder => {
                if self.saved.cart.is_empty() {
                    return;
                }
                let order = Order {
                    number: self.saved.orders.len() as u32 + 1,
                    items: self.items(),
                    total: self.subtotal() + DELIVERY,
                };
                self.saved.orders.push(order);
                self.saved.cart.clear();
                self.section = Section::Home;
                self.page = Some(Page::Confirmation);
            }
            Msg::Notifications => self.saved.notifications = !self.saved.notifications,
        }
    }

    fn view(&self) -> Widget<Msg> {
        let Some(name) = &self.saved.user else {
            return self.sign_in_page();
        };
        match self.page {
            Some(Page::Product(i)) => return self.product_page(i),
            Some(Page::Confirmation) => return self.confirmation_page(),
            Some(Page::Orders) => return self.orders_page(),
            Some(Page::Favourites) => return self.favourites_page(),
            None => {}
        }
        match self.section {
            Section::Home => self.home_page(name),
            Section::Catalogue => self.catalogue_page(),
            Section::Cart => self.cart_page(),
            Section::Profile => self.profile_page(name),
        }
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&self.saved).ok()
    }

    fn load(&mut self, saved: &str) {
        if let Ok(mut saved) = serde_json::from_str::<Saved>(saved) {
            saved.cart.retain(|(i, n)| *i < PRODUCTS.len() && (1..=99).contains(n));
            saved.favourites.retain(|i| *i < PRODUCTS.len());
            self.saved = saved;
        }
    }

    fn theme(&self) -> Theme {
        Theme {
            light: Palette {
                background: Color(0xf5f6f1),
                surface: Color(0xffffff),
                text: Color(0x14231c),
                accent: Color(0x0e4b33),
                on_accent: Color(0xffffff),
            },
            dark: Palette {
                background: Color(0x0c1511),
                surface: Color(0x18241e),
                text: Color(0xeef4ef),
                accent: Color(0x8ddcab),
                on_accent: Color(0x07281a),
            },
            radius: 20,
            font: Font::Sans,
        }
    }
}

export_app!(Shop);

#[cfg(test)]
mod tests {
    use super::*;

    fn signed_in() -> Shop {
        let mut app = Shop::default();
        app.update(Msg::Name("Awa".into()), &mut Ctx::default());
        app.update(Msg::Password("demo1234".into()), &mut Ctx::default());
        app.update(Msg::SignIn, &mut Ctx::default());
        app
    }

    #[test]
    fn refuses_an_incomplete_sign_in() {
        let mut app = Shop::default();
        app.update(Msg::SignIn, &mut Ctx::default());
        assert!(app.error.is_some());
        app.update(Msg::Name("Awa".into()), &mut Ctx::default());
        app.update(Msg::Password("abc".into()), &mut Ctx::default());
        app.update(Msg::SignIn, &mut Ctx::default());
        assert!(app.saved.user.is_none());
    }

    #[test]
    fn orders_and_stores_no_password() {
        let mut app = signed_in();
        app.update(Msg::Add(0), &mut Ctx::default());
        app.update(Msg::Add(0), &mut Ctx::default());
        app.update(Msg::Add(6), &mut Ctx::default());
        app.update(Msg::Remove(0), &mut Ctx::default());
        assert_eq!(app.subtotal(), 10500);
        app.update(Msg::PlaceOrder, &mut Ctx::default());
        assert_eq!(app.saved.orders[0].items, 2);
        assert_eq!(app.saved.orders[0].total, 12500);
        assert!(app.saved.cart.is_empty());
        assert!(!app.save().unwrap().contains("demo1234"));
        app.update(Msg::SignOut, &mut Ctx::default());
        assert!(app.saved.user.is_none());
    }

    #[test]
    fn keeps_favourites_and_reads_old_data() {
        let mut app = signed_in();
        app.update(Msg::Favourite(2), &mut Ctx::default());
        app.update(Msg::Open(Page::Product(2)), &mut Ctx::default());
        app.update(Msg::Quantity(3), &mut Ctx::default());
        app.update(Msg::AddQuantity(2), &mut Ctx::default());
        assert_eq!(app.quantity_in_cart(2), 3);
        let mut again = Shop::default();
        again.load(&app.save().unwrap());
        assert_eq!(again.saved.favourites, [2]);
        again.load(r#"{"user":"Awa","cart":[],"orders":[],"notifications":true}"#);
        assert!(again.saved.favourites.is_empty());
    }

    #[test]
    fn writes_prices() {
        assert_eq!(price(800), "800\u{a0}FC");
        assert_eq!(price(1234500), "1,234,500\u{a0}FC");
    }
}
