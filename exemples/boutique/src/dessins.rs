//! Illustrations de la boutique, dessinées en Rust dans un carré de 100 × 100.
use p_rust::{Art, Color, Shape};

const FEUILLE: Color = Color(0x3a9a5b);
const FEUILLE_SOMBRE: Color = Color(0x26774a);
const BOIS: Color = Color(0x7a5230);

fn art(shapes: Vec<Shape>) -> Art {
    Art { width: 100.0, height: 100.0, shapes }
}

pub fn mangue() -> Art {
    art(vec![
        Shape::path("M60 19 C80 20 94 40 89 62 C84 82 65 93 45 88 C24 83 6 70 10 54 C14 41 29 42 39 31 C45 24 51 19 60 19 Z", 0xffb42e),
        Shape::path("M60 19 C80 20 94 40 89 62 C84 82 65 93 45 88 C66 82 80 66 78 46 C77 34 70 24 60 19 Z", 0xe9503a),
        Shape::path("M60 19 C70 24 77 34 78 46 C80 66 66 82 45 88 C38 86 31 84 25 80 C48 78 66 64 66 44 C66 33 62 25 54 20 Z", 0xf98b34),
        Shape::path("M20 56 C24 48 34 47 43 38 C42 48 32 54 26 61 C22 65 17 62 20 56 Z", 0xffdf95),
        Shape::path("M58 21 C57 16 58 12 62 8 L66 10 C63 14 62 17 63 21 Z", BOIS.0),
        Shape::path("M61 15 C54 4 38 1 25 7 C33 18 48 23 61 15 Z", FEUILLE.0),
        Shape::path("M61 15 C50 13 37 9 25 7 C33 18 48 23 61 15 Z", FEUILLE_SOMBRE.0),
    ])
}

pub fn ananas() -> Art {
    let mut s = vec![
        Shape::path("M48 43 C34 44 24 39 17 30 C31 28 43 33 50 42 Z", FEUILLE_SOMBRE.0),
        Shape::path("M52 43 C66 44 76 39 83 30 C69 28 57 33 50 42 Z", FEUILLE_SOMBRE.0),
        Shape::path("M48 42 C35 36 28 26 27 13 C39 19 47 28 50 41 Z", FEUILLE.0),
        Shape::path("M52 42 C65 36 72 26 73 13 C61 19 53 28 50 41 Z", FEUILLE.0),
        Shape::path("M50 43 C43 31 43 17 50 4 C57 17 57 31 50 43 Z", 0x55b574),
        Shape::ellipse(50.0, 66.0, 23.0, 28.0, 0xfbbd3a),
        Shape::path("M50 38 C64 38 73 51 73 66 C73 82 64 94 50 94 C59 87 64 78 64 66 C64 54 59 44 50 38 Z", 0xe89a2c),
    ];
    for (x, y) in [
        (50, 46), (41, 53), (59, 53), (32, 60), (50, 60), (68, 60), (41, 67), (59, 67),
        (32, 74), (50, 74), (68, 74), (41, 81), (59, 81), (50, 88),
    ] {
        s.push(Shape::path(format!("M{x} {} l3 3.6 l-3 3.6 l-3 -3.6 Z", y - 3), 0xc97d20));
    }
    art(s)
}

pub fn avocat() -> Art {
    art(vec![
        Shape::path("M50 9 C62 9 67 24 71 37 C77 49 82 58 80 69 C77 85 64 93 50 93 C36 93 23 85 20 69 C18 58 23 49 29 37 C33 24 38 9 50 9 Z", 0x2c6a3e),
        Shape::path("M50 16 C58 16 62 30 66 41 C71 52 75 60 73 68 C71 81 61 87 50 87 C39 87 29 81 27 68 C25 60 29 52 34 41 C38 30 42 16 50 16 Z", 0xb9d65f),
        Shape::path("M50 23 C55 23 58 35 61 45 C66 54 69 61 67 67 C65 77 58 82 50 82 C42 82 35 77 33 67 C31 61 34 54 39 45 C42 35 45 23 50 23 Z", 0xe9f0ad),
        Shape::ellipse(50.0, 65.0, 13.5, 13.5, 0x8b5a33),
        Shape::ellipse(46.0, 60.5, 4.0, 3.4, 0xc08a59),
    ])
}

pub fn banane() -> Art {
    art(vec![
        Shape::path("M36 18 C40 46 60 62 90 54 C95 52 95 47 91 46 C71 48 56 36 49 15 C47 11 35 12 36 18 Z", 0xeeb02e),
        Shape::path("M18 30 C20 64 45 87 82 81 C88 79 89 73 84 71 C60 72 41 55 34 27 C32 22 18 23 18 30 Z", 0xffd84d),
        Shape::path("M18 30 C20 64 45 87 82 81 C86 80 88 77 87 74 C56 81 32 64 24 26 C20 26 18 28 18 30 Z", 0xf4bd35),
        Shape::path("M17 32 L15 19 C15 15 28 14 30 18 L34 28 C29 24 21 26 17 32 Z", BOIS.0),
        Shape::path("M35 20 L33 11 C34 7 45 6 47 10 L50 17 C46 14 39 15 35 20 Z", BOIS.0),
        Shape::path("M82 81 C88 79 89 73 84 71 L90 72 C93 75 91 80 87 82 Z", BOIS.0),
    ])
}

pub fn tomate() -> Art {
    art(vec![
        Shape::path("M50 33 C68 24 88 36 88 58 C88 78 71 90 50 90 C29 90 12 78 12 58 C12 36 32 24 50 33 Z", 0xee4f37),
        Shape::path("M76 32 C84 37 88 46 88 58 C88 78 71 90 50 90 C43 90 36 89 31 86 C60 87 80 66 76 32 Z", 0xcf3526),
        Shape::path("M22 54 C22 45 28 39 35 39 C31 43 28 48 28 55 C28 60 22 60 22 54 Z", 0xff9c86),
        Shape::path("M50 39 C44 29 34 26 26 29 C31 33 34 37 36 40 C29 42 25 47 24 52 C32 50 39 48 44 45 C45 52 48 57 52 60 C54 54 55 49 56 45 C63 49 70 50 77 49 C74 43 69 40 63 39 C67 35 69 31 74 28 C64 25 56 29 50 39 Z", FEUILLE.0),
        Shape::path("M47 40 C47 31 45 24 41 18 L47 15 C52 22 54 31 54 40 Z", FEUILLE_SOMBRE.0),
    ])
}

pub fn piment() -> Art {
    art(vec![
        Shape::path("M70 30 C80 38 79 52 70 64 C58 81 38 91 14 90 C11 90 11 86 14 85 C32 80 43 68 47 51 C50 36 58 25 70 30 Z", 0xe8432f),
        Shape::path("M75 37 C79 47 77 55 70 64 C58 81 38 91 14 90 C42 85 62 69 67 46 C68 39 71 34 75 37 Z", 0xc22c22),
        Shape::path("M57 44 C54 56 48 66 39 74 C44 65 48 56 50 46 C52 40 58 39 57 44 Z", 0xff9c86),
        Shape::path("M49 38 C50 26 61 19 73 25 C82 30 82 41 77 43 C71 35 60 33 49 38 Z", FEUILLE.0),
        Shape::path("M67 26 C68 18 75 10 85 9 L87 15 C80 17 76 21 75 28 Z", FEUILLE_SOMBRE.0),
    ])
}

pub fn poisson() -> Art {
    art(vec![
        Shape::path("M34 33 C42 19 58 20 66 37 C56 33 44 31 34 33 Z", 0x2c7196),
        Shape::path("M72 51 C79 41 86 34 96 31 C91 44 91 58 96 71 C86 68 79 61 72 51 Z", 0x2c7196),
        Shape::path("M7 52 C18 29 49 22 71 42 C75 46 78 49 80 51 C78 54 75 57 71 61 C49 82 18 75 7 52 Z", 0x4fa3cc),
        Shape::path("M7 52 C18 75 49 82 71 61 C75 57 78 54 80 51 C56 60 30 61 7 52 Z", 0xd9edf4),
        Shape::path("M34 37 C41 46 41 59 34 68 C37 58 37 47 34 37 Z", 0x2c7196),
        Shape::path("M46 53 C55 52 61 58 62 66 C53 66 47 61 46 53 Z", 0x2c7196),
        Shape::ellipse(22.0, 47.0, 4.6, 4.6, 0xffffff),
        Shape::ellipse(21.5, 47.0, 2.4, 2.4, 0x14231c),
        Shape::path("M50 38 C54 40 56 43 56 47 C52 46 50 42 50 38 Z", 0x86c5e2),
        Shape::path("M60 42 C64 44 66 47 66 50 C62 49 60 46 60 42 Z", 0x86c5e2),
    ])
}

pub fn pain() -> Art {
    let mut s = vec![
        Shape::path("M12 82 C5 75 9 65 18 57 L60 18 C70 9 82 8 88 14 C94 20 92 32 83 41 L43 82 C33 92 19 90 12 82 Z", 0xe39b48),
        Shape::path("M12 82 C19 90 33 92 43 82 L83 41 C92 32 94 20 88 14 C90 24 85 31 78 38 L38 76 C29 85 19 88 12 82 Z", 0xbd7430),
    ];
    for (x, y) in [(0, 0), (14, -13), (28, -26), (42, -39)] {
        s.push(Shape::path(
            format!("M{} {} C{} {} {} {} {} {} C{} {} {} {} {} {} Z",
                22 + x, 62 + y, 30 + x, 59 + y, 37 + x, 64 + y, 40 + x, 72 + y,
                33 + x, 72 + y, 26 + x, 69 + y, 22 + x, 62 + y),
            0xfbdfae,
        ));
    }
    art(s)
}

/// La cagette de l'écran de connexion.
pub fn cagette() -> Art {
    let mut s = vec![Shape::path("M10 112 L210 112 L206 166 L14 166 Z", 0x4d3018)];
    for (dessin, x, y, taille) in [
        (ananas(), 60.0, 0.0, 1.04),
        (banane(), 126.0, 24.0, 0.86),
        (mangue(), 4.0, 32.0, 0.84),
        (poisson(), 150.0, 66.0, 0.6),
        (avocat(), 50.0, 56.0, 0.64),
        (tomate(), 100.0, 64.0, 0.6),
        (piment(), 2.0, 72.0, 0.5),
    ] {
        s.extend(dessin.placed(x, y, taille));
    }
    let bois = [
        Shape::path("M8 0 L212 0 C215 0 216 2 216 4 L214 18 L6 18 L4 4 C4 2 5 0 8 0 Z", 0xecbd7a),
        Shape::path("M8 21 L212 21 L210 37 L10 37 Z", 0xdfa95f),
        Shape::path("M11 40 L209 40 L208 53 C208 56 206 57 204 57 L16 57 C14 57 12 56 12 53 Z", 0xd2974c),
        Shape::path("M22 0 L36 0 L38 57 L26 57 Z", 0xb97d38),
        Shape::path("M184 0 L198 0 L194 57 L182 57 Z", 0xb97d38),
    ];
    s.extend(Art { width: 0.0, height: 0.0, shapes: bois.into() }.placed(0.0, 112.0, 1.0));
    Art { width: 220.0, height: 170.0, shapes: s }
}

pub fn valide() -> Art {
    art(vec![
        Shape::ellipse(50.0, 50.0, 46.0, 46.0, 0xcdeed8),
        Shape::ellipse(50.0, 50.0, 34.0, 34.0, 0x1f8a55),
        Shape::path("M34 51 L39 46 L46 53 L62 37 L67 42 L46 63 Z", 0xffffff),
    ])
}
