//! Not ve başlık düzenleme (Mac'teki NSTextView'in karşılığı): kart yazısız çizilir, yazı, imleç ve seçim
//! kartın üstüne ayrı bir katman olarak, kartla aynı dönüşümle çizilir. Kağıt yazı sığmadıkça aşağı uzar.
//! Bitince numaralı satırlar ("1. süt, 2. ekmek") yapılacaklar listesine çevrilir; boş kalan not kaldırılır.

use uuid::Uuid;

use crate::cizim::{self, d, kartlar, renk, yazi, Baglam, Dikdortgen, Font, Hizalama, Resim};
use crate::model::{Stil, Tur};

use super::kart::{Hal, V};
use super::{Istek, Pano};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DuzenlemeTuru {
    /// Notun kendisi.
    Not,
    /// Fotoğrafın altındaki yazı (polaroid başlığı, yaka kartındaki isim).
    Baslik,
}

/// Klavyeden gelenler (platform çevirir).
#[derive(Clone, Debug, PartialEq)]
pub enum Tus {
    Karakter(char),
    Geri,
    Sil,
    Sol { secerek: bool },
    Sag { secerek: bool },
    Yukari { secerek: bool },
    Asagi { secerek: bool },
    Bas { secerek: bool },
    Son { secerek: bool },
    Enter,
    CtrlEnter,
    Esc,
    TumunuSec,
    Kopyala,
    Kes,
    Yapistir(String),
}

pub struct Duzenleme {
    pub id: Uuid,
    pub tur: DuzenlemeTuru,
    pub metin: String,
    /// İmlecin yeri (bayt).
    pub imlec: usize,
    /// Seçimin öbür ucu (seçim yoksa None).
    pub secim: Option<usize>,
    gorunur: bool,
    sayac: f64,
    /// Yazı, imleç ve seçim: (resim, kart üzerindeki yeri — büyütülmüş pt).
    pub katman: Option<(Resim, Dikdortgen)>,
}

impl Duzenleme {
    /// İmleç yanıp söner; değiştiyse true.
    pub fn yanip_son(&mut self, dt: f64) -> bool {
        self.sayac += dt;
        if self.sayac >= 0.53 {
            self.sayac = 0.0;
            self.gorunur = !self.gorunur;
            return true;
        }
        false
    }
    fn uyandir(&mut self) {
        self.gorunur = true;
        self.sayac = 0.0;
    }
    fn secim_araligi(&self) -> Option<(usize, usize)> {
        let s = self.secim?;
        if s == self.imlec {
            return None;
        }
        Some((s.min(self.imlec), s.max(self.imlec)))
    }
    fn secileni_sil(&mut self) -> bool {
        if let Some((a, b)) = self.secim_araligi() {
            self.metin.replace_range(a..b, "");
            self.imlec = a;
            self.secim = None;
            return true;
        }
        self.secim = None;
        false
    }
    fn onceki(&self, i: usize) -> usize {
        self.metin[..i].char_indices().next_back().map(|(j, _)| j).unwrap_or(0)
    }
    fn sonraki(&self, i: usize) -> usize {
        self.metin[i..].chars().next().map(|c| i + c.len_utf8()).unwrap_or(i)
    }
    fn tasi(&mut self, yeni: usize, secerek: bool) {
        if secerek {
            if self.secim.is_none() {
                self.secim = Some(self.imlec);
            }
        } else {
            self.secim = None;
        }
        self.imlec = yeni.min(self.metin.len());
    }
}

/// Düzenleyicinin yeri ve yazı ölçüsü: kartın çizimiyle aynı alan, kartın büyütmesi kadar.
struct YaziDuzeni {
    /// Kart üzerinde (büyütülmüş pt, y yukarı).
    alan: Dikdortgen,
    font: Font,
    satir: Option<f32>,
    hizalama: Hizalama,
    renk: u32,
    /// Notta kağıdın (yazıyla uzamış) boyu (büyütmeden önce).
    kagit_h: Option<f32>,
}

/// "1. süt, 2. ekmek" gibi numaralı satırlar (en az iki madde) yapılacaklar listesine çevrilir; numaralar kalkar.
/// Numaralı satırlardan önceki satırlar başlık olarak kalır.
pub fn numarali_liste(metin: &str) -> Option<(String, Vec<i32>)> {
    fn esle(satir: &str) -> Option<(u32, &str)> {
        let t = satir.trim_start();
        let rakamlar = t.chars().take_while(|c| c.is_ascii_digit()).count();
        if rakamlar == 0 || rakamlar > 2 {
            return None;
        }
        let sayi: u32 = t[..rakamlar].parse().ok()?;
        let kalan = &t[rakamlar..];
        let bosluksuz = kalan.trim_start();
        let govde = if let Some(c) = bosluksuz.chars().next().filter(|c| ".-):".contains(*c)) {
            bosluksuz[c.len_utf8()..].trim_start()
        } else if bosluksuz.len() < kalan.len() {
            bosluksuz
        } else {
            return None;
        };
        let govde = govde.trim_end();
        if govde.is_empty() {
            return None;
        }
        Some((sayi, govde))
    }
    let mut satirlar: Vec<String> = Vec::new();
    let mut liste: Vec<i32> = Vec::new();
    let mut beklenen = 1u32;
    for satir in metin.split('\n') {
        match esle(satir) {
            Some((n, govde)) if n == beklenen => {
                satirlar.push(govde.to_string());
                liste.push(0);
                beklenen += 1;
            }
            _ => {
                if satir.trim().is_empty() {
                    continue;
                } else if beklenen == 1 {
                    satirlar.push(satir.to_string());
                    liste.push(-1);
                } else {
                    return None;
                }
            }
        }
    }
    if beklenen >= 3 {
        Some((satirlar.join("\n"), liste))
    } else {
        None
    }
}

impl Pano {
    fn yazi_duzeni(&mut self, i: usize, metin: &str, tur: DuzenlemeTuru) -> Option<YaziDuzeni> {
        let oge = self.kartlar[i].oge.clone();
        let s = oge.olcek as f32;
        let ic = self.kartlar[i].cizim.as_ref()?.kart.icerik_kutusu();
        let yerine = |r: Dikdortgen| d(ic.x + r.x * s, ic.y + r.y * s, r.w * s, r.h * s);
        let taban = self.taban_boyutu(&oge);
        match tur {
            DuzenlemeTuru::Not => {
                let dz = kartlar::not_duzeni(metin, None, taban, oge.cizgili);
                Some(YaziDuzeni {
                    alan: yerine(dz.alan),
                    font: dz.font.boyunda(dz.font.point_size() * s),
                    satir: dz.satir.map(|x| x * s),
                    hizalama: Hizalama::Sol,
                    renk: cizim::MUREKKEP,
                    kagit_h: Some(dz.boyut.h),
                })
            }
            DuzenlemeTuru::Baslik => {
                let yaka = oge.stil == Some(Stil::YakaKarti);
                let font = if yaka { cizim::font("HelveticaNeue-Bold", 13.0 * s) } else { cizim::font(cizim::NOT_FONTU, 15.0 * s) };
                let r = if yaka { kartlar::YAKA_KARTI_ISIM_ALANI } else { kartlar::polaroid_baslik_alani(taban) };
                let a = yerine(r);
                let satir_boyu = font.satir_yuksekligi().ceil() + 2.0;
                Some(YaziDuzeni {
                    alan: d(a.x, a.mid_y() - satir_boyu / 2.0, a.w, satir_boyu),
                    font,
                    satir: None,
                    hizalama: Hizalama::Orta,
                    renk: if yaka { 0x222222 } else { cizim::MUREKKEP },
                    kagit_h: None,
                })
            }
        }
    }

    /// Notu ya da fotoğrafın altındaki yazıyı düzenlemeye başlar.
    pub fn duzenlemeye_basla(&mut self, i: usize) {
        if self.duzenleme.is_some() || i >= self.kartlar.len() {
            return;
        }
        let tur = if self.kartlar[i].oge.tur == Tur::Not {
            DuzenlemeTuru::Not
        } else if self.baslik_duzenlenir(i) {
            DuzenlemeTuru::Baslik
        } else {
            return;
        };
        let i = self.ona_getir(i);
        let metin = self.kartlar[i].oge.metin.clone();
        let (imlec, secim) = match tur {
            DuzenlemeTuru::Not => (metin.len(), None),
            DuzenlemeTuru::Baslik => (metin.len(), Some(0)),
        };
        self.duzenleme = Some(Duzenleme {
            id: self.kartlar[i].id(),
            tur,
            metin,
            imlec,
            secim,
            gorunur: true,
            sayac: 0.0,
            katman: None,
        });
        self.kartlar[i].duzenleniyor = true;
        self.kartlar[i].hal = Hal::Oturuyor;
        // Kart yazısız çizilir; yazıyı düzenleyici gösterir.
        self.kart_cizimini_yenile(i);
        self.duzenleme_katmanini_yenile();
        self.istekler.push(Istek::KlavyeAl(true));
    }

    fn duzenlenen_kart(&self) -> Option<usize> {
        let id = self.duzenleme.as_ref()?.id;
        self.indeks(id)
    }

    /// Düzenlenen yazının pano üzerindeki alanı (px).
    pub fn duzenleme_alani(&self) -> Option<Dikdortgen> {
        let i = self.duzenlenen_kart()?;
        let (_, alan) = self.duzenleme.as_ref()?.katman.as_ref()?;
        let k = &self.kartlar[i];
        let koseler = [
            cizim::n(alan.x, alan.y),
            cizim::n(alan.max_x(), alan.y),
            cizim::n(alan.x, alan.max_y()),
            cizim::n(alan.max_x(), alan.max_y()),
        ];
        let mut x0 = f64::MAX;
        let mut y0 = f64::MAX;
        let mut x1 = f64::MIN;
        let mut y1 = f64::MIN;
        for q in koseler {
            let p = k.gorunumde(q);
            x0 = x0.min(p.x);
            y0 = y0.min(p.y);
            x1 = x1.max(p.x);
            y1 = y1.max(p.y);
        }
        let pay = 6.0 * k.s();
        Some(d((x0 - pay) as f32, (y0 - pay) as f32, (x1 - x0 + 2.0 * pay) as f32, (y1 - y0 + 2.0 * pay) as f32))
    }

    /// Yazı, imleç ve seçim katmanını yeniden çizer.
    fn duzenleme_katmanini_yenile(&mut self) {
        let Some(i) = self.duzenlenen_kart() else { return };
        let Some(dz) = self.duzenleme.as_ref() else { return };
        let (metin, tur, imlec, secim, gorunur) = (dz.metin.clone(), dz.tur, dz.imlec, dz.secim_araligi(), dz.gorunur);
        let Some(yd) = self.yazi_duzeni(i, &metin, tur) else { return };
        let s = self.kartlar[i].s() as f32;
        let alan = yd.alan;
        let mut c = Baglam::new(alan.boyut(), s);
        let h = alan.h;
        let w = alan.w;
        // Seçim.
        if let Some((a, b)) = secim {
            let (x1, y1, h1) = yazi::imlec_konumu(&metin, &yd.font, w, yd.satir, yd.hizalama, a);
            let (x2, y2, h2) = yazi::imlec_konumu(&metin, &yd.font, w, yd.satir, yd.hizalama, b);
            c.set_fill_color(renk(0x3D8BFD, 0.32));
            if (y1 - y2).abs() < 0.5 {
                c.fill_rect(d(x1, h - y1 - h1, (x2 - x1).max(1.0), h1));
            } else {
                c.fill_rect(d(x1, h - y1 - h1, w - x1, h1));
                let ara = y2 - (y1 + h1);
                if ara > 0.5 {
                    c.fill_rect(d(0.0, h - y2, w, ara));
                }
                c.fill_rect(d(0.0, h - y2 - h2, x2, h2));
            }
        }
        yazi::yaz(&mut c, &metin, d(0.0, 0.0, w, h), &yd.font, yd.renk, 0.92, yd.hizalama, false, yd.satir, false);
        // İmleç.
        if gorunur && secim.is_none() {
            let (x, y, hh) = yazi::imlec_konumu(&metin, &yd.font, w, yd.satir, yd.hizalama, imlec);
            let kalinlik = (1.6 * yd.font.point_size() / 16.0).max(1.2);
            c.set_fill_color(renk(yd.renk, 0.95));
            c.fill_rect(d((x - kalinlik / 2.0).min(w - kalinlik).max(0.0), h - y - hh * 0.92, kalinlik, hh * 0.84));
        }
        let eski = self.duzenleme_alani();
        if let Some(dz) = self.duzenleme.as_mut() {
            dz.katman = Some((c.resim(), alan));
        }
        if let Some(a) = eski {
            self.kirlet(a);
        }
        if let Some(a) = self.duzenleme_alani() {
            self.kirlet(a);
        }
        // Not, yazı sığmıyorsa aşağı uzar: kart yeni boyda çizilir.
        if let (Some(kagit_h), Some(c)) = (yd.kagit_h, self.kartlar[i].cizim.as_ref()) {
            let sc = self.kartlar[i].oge.olcek as f32;
            if (kagit_h * sc - c.kart.icerik_kutusu().h).abs() > 0.5 {
                self.kart_cizimini_yenile(i);
                // Kağıdın boyu değişince yazının yeri de değişir.
                if let Some(yd2) = self.yazi_duzeni(i, &metin, tur) {
                    if (yd2.alan.y - alan.y).abs() > 0.1 || (yd2.alan.h - alan.h).abs() > 0.1 {
                        self.duzenleme_katmanini_yenile();
                    }
                }
            }
        }
    }

    /// Düzenlenen yazıya tıklandıysa imleci oraya koyar (true); değilse false.
    pub(super) fn duzenlenen_yaziya_tikla(&mut self, p: V, tik: u32) -> bool {
        let Some(i) = self.duzenlenen_kart() else { return false };
        let Some(alan_px) = self.duzenleme_alani() else { return false };
        if !alan_px.icerir(p.nokta()) {
            // Kartın kendisine tıklandıysa da düzenleme sürer.
            return self.kartlar[i].icerde(p);
        }
        let Some(dz) = self.duzenleme.as_ref() else { return false };
        let (metin, tur) = (dz.metin.clone(), dz.tur);
        let Some(yd) = self.yazi_duzeni(i, &metin, tur) else { return false };
        let q = self.kartlar[i].kart_noktasi(p);
        let (x, y) = (q.x - yd.alan.x, yd.alan.max_y() - q.y);
        let indeks = yazi::indeks_bul(&metin, &yd.font, yd.alan.w, yd.satir, yd.hizalama, x, y);
        if let Some(dz) = self.duzenleme.as_mut() {
            if tik >= 2 {
                // Çift tık: sözcüğü seç.
                let bas = dz.metin[..indeks].rfind(|c: char| c.is_whitespace()).map(|j| j + 1).unwrap_or(0);
                let son = dz.metin[indeks..].find(|c: char| c.is_whitespace()).map(|j| indeks + j).unwrap_or(dz.metin.len());
                dz.secim = Some(bas);
                dz.imlec = son;
            } else {
                dz.imlec = indeks;
                dz.secim = None;
            }
            dz.uyandir();
        }
        self.duzenleme_katmanini_yenile();
        true
    }

    /// Klavye (düzenleme sürerken).
    pub fn tus(&mut self, t: Tus) {
        let Some(i) = self.duzenlenen_kart() else {
            if t == Tus::Esc {
                self.vazgec();
            }
            return;
        };
        let tur = self.duzenleme.as_ref().map(|d| d.tur).unwrap_or(DuzenlemeTuru::Not);
        let mut bitir = false;
        let mut kopya: Option<String> = None;
        // Yukarı/aşağı için imlecin yeri gerekir.
        let dikey = |p: &mut Pano, asagi: bool| -> Option<usize> {
            let dz = p.duzenleme.as_ref()?;
            let (metin, imlec) = (dz.metin.clone(), dz.imlec);
            let yd = p.yazi_duzeni(i, &metin, tur)?;
            let (x, y, h) = yazi::imlec_konumu(&metin, &yd.font, yd.alan.w, yd.satir, yd.hizalama, imlec);
            let hedef_y = if asagi { y + h * 1.5 } else { y - h * 0.5 };
            if hedef_y < 0.0 {
                return Some(0);
            }
            Some(yazi::indeks_bul(&metin, &yd.font, yd.alan.w, yd.satir, yd.hizalama, x, hedef_y))
        };
        let yeni_dikey = match &t {
            Tus::Yukari { .. } => dikey(self, false),
            Tus::Asagi { .. } => dikey(self, true),
            _ => None,
        };
        {
            let Some(dz) = self.duzenleme.as_mut() else { return };
            match t {
                Tus::Karakter(c) => {
                    if !c.is_control() {
                        dz.secileni_sil();
                        let sinir = tur == DuzenlemeTuru::Baslik && dz.metin.chars().count() >= 60;
                        if !sinir {
                            dz.metin.insert(dz.imlec, c);
                            dz.imlec += c.len_utf8();
                        }
                    }
                }
                Tus::Enter => {
                    if tur == DuzenlemeTuru::Baslik {
                        bitir = true;
                    } else {
                        dz.secileni_sil();
                        dz.metin.insert(dz.imlec, '\n');
                        dz.imlec += 1;
                    }
                }
                Tus::CtrlEnter | Tus::Esc => bitir = true,
                Tus::Geri => {
                    if !dz.secileni_sil() && dz.imlec > 0 {
                        let j = dz.onceki(dz.imlec);
                        dz.metin.replace_range(j..dz.imlec, "");
                        dz.imlec = j;
                    }
                }
                Tus::Sil => {
                    if !dz.secileni_sil() && dz.imlec < dz.metin.len() {
                        let j = dz.sonraki(dz.imlec);
                        dz.metin.replace_range(dz.imlec..j, "");
                    }
                }
                Tus::Sol { secerek } => {
                    let yeni = match (dz.secim_araligi(), secerek) {
                        (Some((a, _)), false) => a,
                        _ => dz.onceki(dz.imlec),
                    };
                    dz.tasi(yeni, secerek);
                }
                Tus::Sag { secerek } => {
                    let yeni = match (dz.secim_araligi(), secerek) {
                        (Some((_, b)), false) => b,
                        _ => dz.sonraki(dz.imlec),
                    };
                    dz.tasi(yeni, secerek);
                }
                Tus::Yukari { secerek } | Tus::Asagi { secerek } => {
                    if let Some(y) = yeni_dikey {
                        dz.tasi(y, secerek);
                    }
                }
                Tus::Bas { secerek } => {
                    let y = dz.metin[..dz.imlec].rfind('\n').map(|j| j + 1).unwrap_or(0);
                    dz.tasi(y, secerek);
                }
                Tus::Son { secerek } => {
                    let y = dz.metin[dz.imlec..].find('\n').map(|j| dz.imlec + j).unwrap_or(dz.metin.len());
                    dz.tasi(y, secerek);
                }
                Tus::TumunuSec => {
                    dz.secim = Some(0);
                    dz.imlec = dz.metin.len();
                }
                Tus::Kopyala | Tus::Kes => {
                    if let Some((a, b)) = dz.secim_araligi() {
                        kopya = Some(dz.metin[a..b].to_string());
                        if t == Tus::Kes {
                            dz.secileni_sil();
                        }
                    }
                }
                Tus::Yapistir(y) => {
                    dz.secileni_sil();
                    let mut y = y.replace("\r\n", "\n").replace('\r', "\n");
                    if tur == DuzenlemeTuru::Baslik {
                        y = y.replace('\n', " ");
                        let kalan = 60usize.saturating_sub(dz.metin.chars().count());
                        y = y.chars().take(kalan).collect();
                    }
                    dz.metin.insert_str(dz.imlec, &y);
                    dz.imlec += y.len();
                }
            }
            dz.uyandir();
        }
        if let Some(k) = kopya {
            self.istekler.push(Istek::Kopyala(k));
        }
        if bitir {
            self.duzenlemeyi_bitir();
        } else {
            self.duzenleme_katmanini_yenile();
        }
    }

    /// Yazılanı kaydeder. Boş kalan not kaldırılır; numaralı satırlar yapılacaklar listesine çevrilir.
    pub fn duzenlemeyi_bitir(&mut self) {
        if let Some(a) = self.duzenleme_alani() {
            self.kirlet(a);
        }
        let Some(dz) = self.duzenleme.take() else { return };
        self.istekler.push(Istek::KlavyeAl(false));
        let Some(i) = self.indeks(dz.id) else { return };
        self.kartlar[i].duzenleniyor = false;
        self.kartlar[i].hal = Hal::Oturuyor;
        let yazi = dz.metin.trim().to_string();
        if dz.tur == DuzenlemeTuru::Baslik {
            self.kartlar[i].oge.metin = yazi;
            self.kaydet_oge(i);
            self.kart_cizimini_yenile(i);
            return;
        }
        if yazi.is_empty() {
            self.kaldir(i, true, true);
            return;
        }
        let o = &mut self.kartlar[i].oge;
        if let Some((metin, liste)) = numarali_liste(&yazi) {
            o.metin = metin;
            o.liste = Some(liste);
        } else {
            o.metin = yazi.clone();
            if let Some(eski) = o.liste.clone() {
                let n = yazi.split('\n').count();
                o.liste = Some((0..n).map(|j| if j < eski.len() { eski[j] } else { 0 }).collect());
            }
        }
        self.kaydet_oge(i);
        self.kart_cizimini_yenile(i);
    }

    pub fn duzenleniyor(&self) -> bool {
        self.duzenleme.is_some()
    }
}

#[cfg(test)]
mod testler {
    use super::numarali_liste;

    #[test]
    fn liste() {
        let (m, l) = numarali_liste("Bu hafta:\n1. Video çek\n2) Montaj yap\n3 Yayınla").unwrap();
        assert_eq!(m, "Bu hafta:\nVideo çek\nMontaj yap\nYayınla");
        assert_eq!(l, vec![-1, 0, 0, 0]);
        assert!(numarali_liste("1. tek madde").is_none());
        assert!(numarali_liste("1süt\n2ekmek").is_none());
        assert!(numarali_liste("1. a\n3. b").is_none());
        assert!(numarali_liste("123 a\n2 b").is_none());
    }
}
