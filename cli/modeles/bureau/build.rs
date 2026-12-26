//! Prépare les icônes : celle de la fenêtre et celle du fichier .exe.
use image::imageops::FilterType::Lanczos3;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=page/icon.png");
    let sortie = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let icone = image::open("page/icon.png").expect("icon.png doit être une image PNG").into_rgba8();
    let taille = |cote| image::imageops::resize(&icone, cote, cote, Lanczos3);
    std::fs::write(sortie.join("icone.rgba"), taille(64).into_raw()).unwrap();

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
