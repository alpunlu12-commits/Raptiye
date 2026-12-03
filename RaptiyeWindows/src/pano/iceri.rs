//! Panoya sürükleyip bırakılanlar (Mac'teki iceriAl): dosyalar, resimler, bağlantılar, yazı.
//! Kullanıcının dosyalarına dokunulmaz: dosya kartı dosyanın yerini tutar, fotoğrafın küçük bir kopyası saklanır.

use std::path::{Path, PathBuf};

use crate::cizim::{kartlar, Resim};
use crate::model::{PanoOgesi, Stil, Tur, Tutucu};

use super::kart::V;
use super::{rastgele_aci, Pano};

/// Platformun sürüklenen veriden çıkardıkları (öncelik sırasıyla denenir).
#[derive(Clone, Debug)]
pub enum DisVeri {
    Dosyalar(Vec<PathBuf>),
    /// Tarayıcıdan sürüklenen resmin verisi (PNG, JPEG...) ve geldiği sayfa.
    ResimVerisi { veri: Vec<u8>, adres: Option<String> },
    Baglanti { adres: String, baslik: Option<String> },
    Yazi(String),
}

const RESIM_UZANTILARI: &[&str] =
    &["jpg", "jpeg", "png", "gif", "webp", "bmp", "tif", "tiff", "heic", "heif", "avif", "jfif", "ico"];

pub fn resim_mi(yol: &Path) -> bool {
    yol.extension()
        .and_then(|u| u.to_str())
        .map(|u| RESIM_UZANTILARI.contains(&u.to_lowercase().as_str()))
        .unwrap_or(false)
}

/// Adresin alan adı ("www." olmadan).
pub fn alan_adi(adres: Option<&str>) -> String {
    let Some(a) = adres else { return String::new() };
    let govde = a.split("://").nth(1).unwrap_or(a);
    let host = govde.split(['/', '?', '#']).next().unwrap_or(govde);
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = host.split(':').next().unwrap_or(host);
    if host.is_empty() {
        return a.to_string();
    }
    host.strip_prefix("www.").unwrap_or(host).to_string()
}

/// Adresin yolu ("/tr/iphone" gibi), sorgu olmadan.
pub fn adres_yolu(adres: &str) -> Option<String> {
    let govde = adres.split("://").nth(1)?;
    let i = govde.find('/')?;
    let yol = &govde[i..];
    let yol = yol.split(['?', '#']).next().unwrap_or(yol);
    Some(yol.to_string())
}

fn http_mi(s: &str) -> bool {
    let k = s.to_lowercase();
    (k.starts_with("http://") || k.starts_with("https://")) && !s.contains(char::is_whitespace)
}

/// Fotoğraf makinesinin verdiği adlar (IMG_1234) başlık olarak yazılmaz.
fn baslik_icin(ad: &str) -> String {
    let govde = Path::new(ad).file_stem().and_then(|s| s.to_str()).unwrap_or(ad).to_string();
    let buyuk = govde.to_uppercase();
    for onek in ["IMG", "DSC", "DSCN", "DSCF", "PXL", "MVIMG", "GOPR", "P", "WIN", "VID", "SCREENSHOT"] {
        if let Some(kalan) = buyuk.strip_prefix(onek) {
            let kalan = kalan.trim_start_matches(['_', '-', ' ']);
            if kalan.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                return String::new();
            }
        }
    }
    govde
}

impl Pano {
    /// Sürükleyip bırakılan şeyleri iğneler. Dönüş: bir şey iğnelendi mi?
    pub fn iceri_al(&mut self, veriler: Vec<DisVeri>, nokta: V) -> bool {
        if !self.acik {
            return false;
        }
        let s = self.ekran_olcegi(nokta) as f64;
        let mut sayac = 0usize;
        let mut yer = || {
            let p = V::new(nokta.x + sayac as f64 * 30.0 * s, nokta.y - sayac as f64 * 24.0 * s);
            sayac += 1;
            p
        };
        for veri in veriler {
            match veri {
                // 1. Dosyalar (Gezgin, masaüstü).
                DisVeri::Dosyalar(yollar) if !yollar.is_empty() => {
                    for (i, yol) in yollar.iter().take(12).enumerate() {
                        let p = yer();
                        let oge = self.dosyadan(yol, p);
                        self.ekle(oge, i == 0);
                    }
                    return true;
                }
                // 2. Resim verisi (tarayıcıdan sürüklenen resim).
                DisVeri::ResimVerisi { veri, adres } => {
                    let Some(r) = crate::cizim::resim::veriden(&veri, 2400) else { continue };
                    let p = yer();
                    let mut oge = PanoOgesi::new(Tur::Foto, p.x, p.y);
                    self.resmi_yerlestir(&r, &mut oge);
                    oge.aci = rastgele_aci();
                    oge.raptiye_rengi = self.siradaki_raptiye_rengi();
                    if let Some(a) = adres.filter(|a| http_mi(a)) {
                        oge.adres = Some(a);
                    }
                    self.ekle(oge, true);
                    return true;
                }
                // 3. Bağlantı.
                DisVeri::Baglanti { adres, baslik } if http_mi(&adres) => {
                    let p = yer();
                    let oge = self.baglanti(&adres, baslik.as_deref(), p);
                    self.ekle(oge, true);
                    return true;
                }
                // 4. Yazı: bağlantıya benziyorsa bağlantı, değilse not.
                DisVeri::Yazi(yazi) => {
                    let yazi = yazi.trim();
                    if yazi.is_empty() {
                        continue;
                    }
                    let p = yer();
                    if http_mi(yazi) && !yazi.contains('\n') {
                        let oge = self.baglanti(yazi, None, p);
                        self.ekle(oge, true);
                        return true;
                    }
                    let mut oge = PanoOgesi::new(Tur::Not, p.x, p.y);
                    oge.metin = yazi.chars().take(400).collect();
                    oge.not_rengi = kartlar::NOT_RENKLERI.len() as i32 - 1;
                    oge.aci = rastgele_aci();
                    oge.raptiye_rengi = self.siradaki_raptiye_rengi();
                    self.ekle(oge, true);
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    fn baglanti(&mut self, adres: &str, baslik: Option<&str>, p: V) -> PanoOgesi {
        let mut oge = PanoOgesi::new(Tur::Baglanti, p.x, p.y);
        oge.adres = Some(adres.to_string());
        let alan = alan_adi(Some(adres));
        oge.metin = match baslik.map(str::trim) {
            Some(b) if !b.is_empty() => b.to_string(),
            _ => alan,
        };
        oge.aci = rastgele_aci();
        oge.raptiye_rengi = self.siradaki_raptiye_rengi();
        oge
    }

    /// Dosya kartı ya da fotoğraf kartı. Dosyanın kendisine dokunulmaz; yeri saklanır.
    fn dosyadan(&mut self, yol: &Path, p: V) -> PanoOgesi {
        let mut oge = PanoOgesi::new(Tur::Dosya, p.x, p.y);
        oge.dosya_yolu = Some(yol.to_string_lossy().into_owned());
        oge.metin = yol.file_name().and_then(|a| a.to_str()).unwrap_or("").to_string();
        if yol.is_dir() {
            oge.metin = yol.file_name().and_then(|a| a.to_str()).unwrap_or("Klasör").to_string();
        }
        oge.aci = rastgele_aci();
        oge.raptiye_rengi = self.siradaki_raptiye_rengi();
        if resim_mi(yol) {
            if let Some(r) = crate::cizim::resim::dosyadan(yol, 2400).or_else(|| self.ortam.dosya_onizlemesi(yol)) {
                oge.tur = Tur::Foto;
                oge.metin = baslik_icin(&oge.metin);
                self.resmi_yerlestir(&r, &mut oge);
                return oge;
            }
        }
        // Dosyanın önizlemesi Raptiye'nin klasörüne kopyalanır (dosya taşınsa da kart güzel görünsün).
        if let Some(r) = self.ortam.dosya_onizlemesi(yol) {
            oge.resim = self.depo.resim_yaz(&r, false);
        }
        oge
    }

    /// Resmi Raptiye'nin klasörüne kaydeder. Arka planı şeffafsa (PNG çıkartma, kesik nesne) polaroid olmaz:
    /// çıkartma olarak, raptiyesiz yapışır (sağ tıkla nesne yapılıp asılabilir).
    fn resmi_yerlestir(&mut self, r: &Resim, oge: &mut PanoOgesi) {
        if kartlar::seffaf_mi(r) {
            oge.resim = self.depo.resim_yaz(r, false);
            oge.stil = Some(Stil::Cikartma);
            oge.tutucu = Tutucu::Yok;
            oge.metin = String::new();
        } else {
            oge.resim = self.depo.resim_yaz(r, true);
        }
    }

    /// Boş polaroid: seçilen fotoğraflar polaroid olarak iğnelenir.
    pub fn fotograflar_secildi(&mut self, nokta: Option<V>, yollar: Vec<PathBuf>) {
        if !self.acik {
            return;
        }
        let e = self.ana_ekran();
        let (v, s) = (e.gorunur, e.olcek);
        for (i, yol) in yollar.iter().take(12).enumerate() {
            let p = match nokta {
                Some(n) => V::new(n.x + i as f64 * 30.0 * s as f64, n.y - i as f64 * 24.0 * s as f64),
                None => self.bos_yer(
                    V::new((v.max_x() - 330.0 * s) as f64, (v.y + 380.0 * s) as f64),
                    Self::tahmini_boyut(Tur::Foto).carp(s),
                    v.ic(16.0 * s, 16.0 * s),
                ),
            };
            let mut oge = self.dosyadan(yol, p);
            if oge.tur == Tur::Foto && oge.stil.is_none() {
                oge.stil = Some(Stil::Polaroid);
            }
            self.ekle(oge, i == 0);
        }
    }
}
