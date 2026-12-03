//! Windows için simge, manifest ve sürüm bilgisi exe'ye gömülür (llvm-rc ile; Mac'te çapraz derlerken de çalışır).
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=kaynaklar");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let kok = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let cikti = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("raptiye.res");
    let adaylar = [
        std::env::var("RAPTIYE_RC").unwrap_or_default(),
        "/opt/homebrew/opt/llvm/bin/llvm-rc".into(),
        "llvm-rc".into(),
        "rc.exe".into(),
    ];
    for rc in adaylar.iter().filter(|a| !a.is_empty()) {
        let durum = Command::new(rc)
            .current_dir(kok.join("kaynaklar"))
            .arg("/fo")
            .arg(&cikti)
            .arg("raptiye.rc")
            .status();
        if matches!(durum, Ok(d) if d.success()) {
            println!("cargo:rustc-link-arg-bins={}", cikti.display());
            println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
            return;
        }
    }
    println!("cargo:warning=Kaynak derleyicisi (llvm-rc) bulunamadı: exe simgesiz ve manifestsiz olacak.");
}
