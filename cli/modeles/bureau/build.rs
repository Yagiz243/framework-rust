//! Prépare les icônes : celle de la fenêtre, celle du fichier .exe et celle de Mac.
use image::imageops::FilterType::Lanczos3;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=page/icon.png");
    let sortie = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let icone = image::open("page/icon.png").expect("icon.png doit être une image PNG").into_rgba8();
    let taille = |cote| image::imageops::resize(&icone, cote, cote, Lanczos3);
    std::fs::write(sortie.join("icone.rgba"), taille(64).into_raw()).unwrap();

    // Sur Mac, une icône est un carré aux coins ronds, avec une marge autour.
    if cfg!(target_os = "macos") {
        let (cote, rayon) = (824u32, 185.0f32);
        let mut dessin = taille(cote);
        for (x, y, point) in dessin.enumerate_pixels_mut() {
            let bord = |v: u32| {
                let v = v as f32 + 0.5;
                (rayon - v).max(v - (cote as f32 - rayon)).max(0.0)
            };
            let reste = (rayon - bord(x).hypot(bord(y)) + 0.5).clamp(0.0, 1.0);
            point.0[3] = (point.0[3] as f32 * reste) as u8;
        }
        let mut icone = image::RgbaImage::new(1024, 1024);
        image::imageops::replace(&mut icone, &dessin, 100, 100);
        icone.save("icone-mac.png").unwrap();
    }

    #[cfg(windows)]
    {
        use image::codecs::ico::{IcoEncoder, IcoFrame};
        let images: Vec<IcoFrame> = [256, 64, 48, 32, 16]
            .map(|cote| IcoFrame::as_png(&taille(cote), cote, cote, image::ExtendedColorType::Rgba8).unwrap())
            .into();
        let chemin = sortie.join("icone.ico");
        IcoEncoder::new(std::fs::File::create(&chemin).unwrap()).encode_images(&images).unwrap();
        winresource::WindowsResource::new()
            .set_icon(chemin.to_str().unwrap())
            .set("ProductName", @NOM@)
            .set("FileDescription", @NOM@)
            .compile()
            .expect("les outils C++ de Microsoft manquent");
    }
}
