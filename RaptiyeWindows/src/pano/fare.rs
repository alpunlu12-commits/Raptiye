//! Fare: kartı tutup taşıma, çift tıkla raptiye sökme, Ctrl/Alt ile köşeden boyutlandırma, Alt ile raptiyeden
//! ip çekme, yapılacaklar kutucukları, malzeme rafından sürükleme. (Mac: ⌘ → Ctrl, ⌥ → Alt.)

use std::time::Instant;

use uuid::Uuid;

use crate::cizim::{self, b, Boyut, Dikdortgen};
use crate::model::{Malzeme, Stil, Tur};

use super::kart::{Hal, V};
use super::{Istek, Pano};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tuslar {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

/// Fare imleci (platform uygun imleci gösterir).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Imlec {
    Ok,
    El,
    /// Boyutlandırma köşesi (0: sol alt, 1: sağ alt, 2: sol üst, 3: sağ üst — pano uzayında, y yukarı).
    Kose(usize),
    Yazi,
}

pub(super) enum Etkilesim {
    Yok,
    KartBasili { id: Uuid, fare0: V, raptiye0: V, kutucuk: Option<usize> },
    KartTasiniyor { id: Uuid, fare0: V, raptiye0: V },
    Boyutlandirma(Boyutlandirma),
    IpCekiyor { id: Uuid },
    RafBasili { malzeme: Malzeme, nokta: V },
    RafSurukleniyor { malzeme: Malzeme, nokta: V, tutma: V },
}

pub(super) struct Boyutlandirma {
    id: Uuid,
    yerel0: V,
    oranli: bool,
    olcek0: f64,
    taban0: Boyut,
    sx: f64,
    sy: f64,
    son_cizim: Option<Instant>,
}

fn dondur(v: V, a: f64) -> V {
    let (s, c) = a.sin_cos();
    V::new(v.x * c - v.y * s, v.x * s + v.y * c)
}

impl Pano {
    /// Noktanın altındaki en üstteki kart.
    pub fn kart_bul(&self, p: V) -> Option<usize> {
        (0..self.kartlar.len()).rev().find(|&i| self.kartlar[i].icerde(p))
    }

    /// Rafın üstündeki malzeme (ve rafın yerel noktası, pt).
    fn raf_malzemesi(&self, p: V) -> Option<Malzeme> {
        let raf = self.raf.as_ref()?;
        if !raf.alan.icerir(p.nokta()) {
            return None;
        }
        let yerel = cizim::n((p.x as f32 - raf.alan.x) / raf.s, (p.y as f32 - raf.alan.y) / raf.s);
        raf.bolgeler.iter().find(|(_, r)| r.ic(-4.0, -4.0).icerir(yerel)).map(|(m, _)| *m)
    }

    /// Nokta panonun tıklanabilir bir yerinde mi (kart, raptiye, raf, düzenlenen yazı)? Değilse tıklama masaüstüne geçer.
    pub fn isabet(&self, p: V) -> bool {
        if !self.acik {
            return false;
        }
        if !matches!(self.etkilesim, Etkilesim::Yok) {
            return true;
        }
        if self.duzenleme.is_some() {
            if let Some(a) = self.duzenleme_alani() {
                if a.icerir(p.nokta()) {
                    return true;
                }
            }
        }
        if self.raf_malzemesi(p).is_some() {
            return true;
        }
        self.kart_bul(p).is_some()
    }

    pub fn fare_bas(&mut self, p: V, tik: u32, tuslar: Tuslar) {
        if !self.acik {
            return;
        }
        // Düzenlenen yazının içine tıklandı: imleç oraya gider; dışına tıklandı: düzenleme biter.
        if self.duzenleme.is_some() {
            if self.duzenlenen_yaziya_tikla(p, tik) {
                return;
            }
            self.duzenlemeyi_bitir();
        }
        if let Some(m) = self.raf_malzemesi(p) {
            self.ipi_birak();
            self.etkilesim = Etkilesim::RafBasili { malzeme: m, nokta: p };
            return;
        }
        let Some(i) = self.kart_bul(p) else {
            self.ipi_birak();
            return;
        };
        // Elde ip varsa: bu kartın raptiyesine bağlanır.
        if self.eldeki_ip.is_some() {
            self.ipi_bagla(i);
            return;
        }
        if tik >= 2 {
            self.etkilesim = Etkilesim::Yok;
            if self.kartlar[i].raptiyede_mi(p) {
                // Raptiyenin tam üstüne çift tık: raptiye sökülür.
                self.kaldir(i, true, true);
            } else if self.baslikta_mi(i, p) {
                self.duzenlemeye_basla(i);
            } else {
                self.cift_tiklandi(i);
            }
            return;
        }
        let i = self.ona_getir(i);
        let id = self.kartlar[i].id();
        // Alt basılıyken raptiyeden tutup çekince ip gelir; başka bir raptiyede bırakınca bağlanır.
        if tuslar.alt && !tuslar.ctrl && self.kartlar[i].raptiyede_mi(p) {
            self.etkilesim = Etkilesim::IpCekiyor { id };
            self.ip_ucu = Some(p);
            self.gecici_ipi_kirlet();
            return;
        }
        if (tuslar.ctrl || tuslar.alt) && self.kartlar[i].kose_bul(p).is_some() {
            self.boyutlandirmaya_basla(i, tuslar.alt, p);
            return;
        }
        let kutucuk = self.kutucuk_bul(i, p);
        let raptiye0 = V::new(self.kartlar[i].oge.x, self.kartlar[i].oge.y);
        self.etkilesim = Etkilesim::KartBasili { id, fare0: p, raptiye0, kutucuk };
    }

    pub fn fare_surukle(&mut self, p: V) {
        match &mut self.etkilesim {
            Etkilesim::IpCekiyor { .. } => {
                self.gecici_ipi_kirlet();
                self.ip_ucu = Some(p);
                self.gecici_ipi_kirlet();
            }
            Etkilesim::Boyutlandirma(_) => self.boyutlandir(p),
            Etkilesim::KartBasili { id, fare0, raptiye0, .. } => {
                let (id, fare0, raptiye0) = (*id, *fare0, *raptiye0);
                let Some(i) = self.indeks(id) else {
                    self.etkilesim = Etkilesim::Yok;
                    return;
                };
                let s = self.kartlar[i].s();
                if (p.x - fare0.x).hypot(p.y - fare0.y) <= 3.0 * s {
                    return;
                }
                if let Some(ses) = self.kartlar[i].ele_al() {
                    self.ses_cal(ses);
                }
                self.etkilesim = Etkilesim::KartTasiniyor { id, fare0, raptiye0 };
                self.kartlar[i].pivot_hedef = Some(V::new(raptiye0.x + p.x - fare0.x, raptiye0.y + p.y - fare0.y));
            }
            Etkilesim::KartTasiniyor { id, fare0, raptiye0 } => {
                let (id, fare0, raptiye0) = (*id, *fare0, *raptiye0);
                if let Some(i) = self.indeks(id) {
                    self.kartlar[i].pivot_hedef = Some(V::new(raptiye0.x + p.x - fare0.x, raptiye0.y + p.y - fare0.y));
                }
            }
            Etkilesim::RafBasili { malzeme, nokta } => {
                let s = self.raf.as_ref().map(|r| r.s as f64).unwrap_or(1.0);
                if (p.x - nokta.x).hypot(p.y - nokta.y) > 4.0 * s {
                    let malzeme = *malzeme;
                    // Tutulan yer: malzemenin ortasına göre.
                    let tutma = self.raf_bolgesi(malzeme).map(|r| V::new(p.x - r.mid_x() as f64, p.y - r.mid_y() as f64)).unwrap_or_default();
                    self.etkilesim = Etkilesim::RafSurukleniyor { malzeme, nokta: p, tutma };
                    self.hayalet_kirlet();
                }
            }
            Etkilesim::RafSurukleniyor { nokta, .. } => {
                *nokta = p;
                self.hayalet_kirlet();
            }
            Etkilesim::Yok => {}
        }
    }

    pub fn fare_birak(&mut self, p: V) {
        let e = std::mem::replace(&mut self.etkilesim, Etkilesim::Yok);
        match e {
            Etkilesim::IpCekiyor { id } => {
                self.etkilesim = Etkilesim::IpCekiyor { id };
                self.gecici_ipi_kirlet();
                self.etkilesim = Etkilesim::Yok;
                self.ip_ucu = None;
                if let Some(hedef) = self.raptiye_bul(p, id) {
                    let hid = self.kartlar[hedef].id();
                    self.baglanti_kur(id, hid);
                }
            }
            Etkilesim::Boyutlandirma(b) => {
                self.etkilesim = Etkilesim::Boyutlandirma(b);
                self.boyutlandirmayi_bitir();
            }
            Etkilesim::KartBasili { id, kutucuk, .. } => {
                if let (Some(i), Some(satir)) = (self.indeks(id), kutucuk) {
                    self.kutucugu_degistir(i, satir);
                }
            }
            Etkilesim::KartTasiniyor { id, .. } => {
                let Some(i) = self.indeks(id) else { return };
                let hedef = self.kartlar[i].pivot_hedef.unwrap_or(self.kartlar[i].pivot);
                let hedef = self.ekranda_tut(hedef);
                let ses = self.tutturma_sesi(&self.kartlar[i]);
                self.kartlar[i].cak(hedef, ses);
                self.kaydet_oge(i);
                // Başka ölçekli bir ekrana taşındıysa o ekranın çözünürlüğünde yeniden çizilir.
                let s = self.ekran_olcegi(hedef);
                if self.kartlar[i].cizim.as_ref().map(|c| (c.s - s).abs() > 0.001).unwrap_or(false) {
                    self.kart_cizimini_yenile(i);
                }
            }
            Etkilesim::RafBasili { malzeme, .. } => self.malzeme_tiklandi(malzeme),
            Etkilesim::RafSurukleniyor { malzeme, nokta, tutma } => {
                self.etkilesim = Etkilesim::RafSurukleniyor { malzeme, nokta, tutma };
                self.hayalet_kirlet();
                self.etkilesim = Etkilesim::Yok;
                let birak = V::new(p.x - tutma.x, p.y - tutma.y);
                match self.kart_bul(p) {
                    Some(i) => {
                        self.malzeme_karta(i, malzeme, birak);
                    }
                    None => {
                        self.malzeme_birak(malzeme, birak);
                    }
                }
            }
            Etkilesim::Yok => {}
        }
    }

    /// Fare basılı değilken gezinirken: imleç ve boyut tutamaçları.
    pub fn fare_gezin(&mut self, p: V, tuslar: Tuslar) -> Imlec {
        if let Some(a) = self.duzenleme_alani() {
            if a.icerir(p.nokta()) {
                return Imlec::Yazi;
            }
        }
        if self.raf_malzemesi(p).is_some() {
            return Imlec::El;
        }
        if !matches!(self.etkilesim, Etkilesim::Yok) {
            return Imlec::Ok;
        }
        let onceki = self.tutamac;
        let mut imlec = Imlec::Ok;
        self.tutamac = None;
        if let Some(i) = self.kart_bul(p) {
            if tuslar.ctrl || tuslar.alt {
                self.tutamac = Some(self.kartlar[i].id());
                if let Some(k) = self.kartlar[i].kose_bul(p) {
                    imlec = Imlec::Kose(k);
                }
            }
        }
        if onceki != self.tutamac {
            for id in [onceki, self.tutamac].into_iter().flatten() {
                if let Some(i) = self.indeks(id) {
                    let a = self.kartlar[i].sinirlar();
                    self.kirlet(a);
                }
            }
        }
        imlec
    }

    pub fn sag_tik(&mut self, p: V) {
        if !self.acik {
            return;
        }
        if self.duzenleme.is_some() && !self.duzenleme_alani().map(|a| a.icerir(p.nokta())).unwrap_or(false) {
            self.duzenlemeyi_bitir();
        }
        if self.duzenleme.is_some() {
            return;
        }
        self.ipi_birak();
        if let Some(i) = self.kart_bul(p) {
            let i = self.ona_getir(i);
            self.sag_tik_menusu(i, p);
        }
    }

    /// Esc: elde ip bırakılır, sürükleme iptal edilir.
    pub fn vazgec(&mut self) {
        self.ipi_birak();
        if let Etkilesim::KartTasiniyor { id, raptiye0, .. } = self.etkilesim {
            if let Some(i) = self.indeks(id) {
                let ses = self.tutturma_sesi(&self.kartlar[i]);
                self.kartlar[i].cak(raptiye0, ses);
            }
        }
        self.etkilesim = Etkilesim::Yok;
    }

    // MARK: - Yardımcılar

    fn raf_bolgesi(&self, m: Malzeme) -> Option<Dikdortgen> {
        let raf = self.raf.as_ref()?;
        let r = raf.bolgeler.iter().find(|(x, _)| *x == m)?.1;
        Some(cizim::d(raf.alan.x + r.x * raf.s, raf.alan.y + r.y * raf.s, r.w * raf.s, r.h * raf.s))
    }

    /// Sürüklenen malzemenin hayaleti: (malzeme, resmin pano dikdörtgeni).
    pub fn hayalet(&self) -> Option<(Malzeme, Dikdortgen, Dikdortgen)> {
        let Etkilesim::RafSurukleniyor { malzeme, nokta, tutma } = &self.etkilesim else { return None };
        let raf = self.raf.as_ref()?;
        let r = raf.bolgeler.iter().find(|(x, _)| x == malzeme)?.1;
        let w = r.w * raf.s;
        let h = r.h * raf.s;
        let merkez = (nokta.x - tutma.x, nokta.y - tutma.y);
        Some((*malzeme, r, cizim::d(merkez.0 as f32 - w / 2.0, merkez.1 as f32 - h / 2.0, w, h)))
    }

    fn hayalet_kirlet(&mut self) {
        if let Some((_, _, a)) = self.hayalet() {
            self.kirlet(a.ic(-20.0, -20.0));
        }
        // Önceki yeri de: hayalet her karede kirletilir, çizim birleşimi alır.
        if let Some(son) = self.son_hayalet {
            self.kirlet(son.ic(-20.0, -20.0));
        }
        self.son_hayalet = self.hayalet().map(|(_, _, a)| a);
    }

    pub fn tutamac_gorunur(&self, id: Uuid) -> bool {
        self.tutamac == Some(id) || matches!(&self.etkilesim, Etkilesim::Boyutlandirma(b) if b.id == id)
    }

    /// Noktanın yakınındaki raptiye; yoksa üstüne bırakılan kartın raptiyesi.
    fn raptiye_bul(&self, p: V, haric: Uuid) -> Option<usize> {
        let mut en_yakin: Option<(usize, f64)> = None;
        for (i, k) in self.kartlar.iter().enumerate() {
            if k.id() == haric || !k.raptiyeli() || k.gizli || k.dusus.is_some() {
                continue;
            }
            let (r, yaricap) = k.raptiye_yeri();
            let dd = (r.x - p.x).hypot(r.y - p.y);
            if dd < (24.0 * k.s()).max(yaricap + 10.0 * k.s()) && en_yakin.map(|e| dd < e.1).unwrap_or(true) {
                en_yakin = Some((i, dd));
            }
        }
        if let Some((i, _)) = en_yakin {
            return Some(i);
        }
        (0..self.kartlar.len()).rev().find(|&i| {
            let k = &self.kartlar[i];
            k.id() != haric && k.raptiyeli() && k.icerde(p)
        })
    }

    fn ipi_bagla(&mut self, i: usize) {
        let Some(kaynak) = self.eldeki_ip else { return };
        self.ipi_birak();
        let hedef = self.kartlar[i].id();
        if hedef != kaynak && self.kartlar[i].raptiyeli() {
            self.baglanti_kur(kaynak, hedef);
        }
    }

    // MARK: - Yapılacaklar listesi

    fn kutucuk_bul(&self, i: usize, p: V) -> Option<usize> {
        let k = &self.kartlar[i];
        k.oge.liste.as_ref()?;
        let c = k.cizim.as_ref()?;
        let q = k.kart_noktasi(p);
        c.kart.kutucuklar.iter().find(|(_, a)| a.icerir(q)).map(|(s, _)| *s)
    }

    fn kutucugu_degistir(&mut self, i: usize, satir: usize) {
        let Some(liste) = self.kartlar[i].oge.liste.as_mut() else { return };
        if satir >= liste.len() || liste[satir] < 0 {
            return;
        }
        liste[satir] = if liste[satir] == 1 { 0 } else { 1 };
        self.kaydet_oge(i);
        self.kart_cizimini_yenile(i);
        self.ses_cal(crate::ses::SesTuru::Isaret);
    }

    // MARK: - Başlık (polaroid yazısı, yaka kartındaki isim)

    pub(super) fn baslik_duzenlenir(&self, i: usize) -> bool {
        let o = &self.kartlar[i].oge;
        o.tur == Tur::Foto && matches!(o.stil.unwrap_or(Stil::Polaroid), Stil::Polaroid | Stil::YakaKarti)
    }

    /// Polaroidin başlığının ya da yaka kartının isim alanının kart üzerindeki yeri (büyütülmüş pt).
    pub(super) fn baslik_alani(&mut self, i: usize) -> Option<Dikdortgen> {
        if !self.baslik_duzenlenir(i) {
            return None;
        }
        let oge = self.kartlar[i].oge.clone();
        let s = oge.olcek as f32;
        let ic = self.kartlar[i].cizim.as_ref()?.kart.icerik_kutusu();
        let r = if oge.stil == Some(Stil::YakaKarti) {
            cizim::kartlar::YAKA_KARTI_ISIM_ALANI
        } else {
            let taban = self.taban_boyutu(&oge);
            cizim::kartlar::polaroid_baslik_alani(taban)
        };
        Some(cizim::d(ic.x + r.x * s, ic.y + r.y * s, r.w * s, r.h * s))
    }

    fn baslikta_mi(&mut self, i: usize, p: V) -> bool {
        let Some(r) = self.baslik_alani(i) else { return false };
        r.ic(-4.0, -4.0).icerir(self.kartlar[i].kart_noktasi(p))
    }

    // MARK: - Boyutlandırma (Ctrl köşeden: büyüt/küçült, Alt köşeden: en-boy oranı)

    fn oran_degisebilir(&self, i: usize) -> bool {
        let o = &self.kartlar[i].oge;
        o.tur == Tur::Not || (o.tur == Tur::Foto && o.stil.unwrap_or(Stil::Polaroid).oran_degisir())
    }

    fn boyutlandirmaya_basla(&mut self, i: usize, oranli: bool, p: V) {
        let k = &self.kartlar[i];
        let yerel0 = dondur(V::new(p.x - k.pivot.x, p.y - k.pivot.y), -k.aci);
        let oge = k.oge.clone();
        let taban0 = self.taban_boyutu(&oge);
        self.etkilesim = Etkilesim::Boyutlandirma(Boyutlandirma {
            id: oge.id,
            yerel0,
            oranli: oranli && self.oran_degisebilir(i),
            olcek0: oge.olcek,
            taban0,
            sx: 1.0,
            sy: 1.0,
            son_cizim: None,
        });
        self.kartlar[i].hal = Hal::Duruyor;
        self.tutamac = Some(oge.id);
        let a = self.kartlar[i].sinirlar();
        self.kirlet(a);
    }

    fn boyutlandir(&mut self, p: V) {
        let Etkilesim::Boyutlandirma(bt) = &mut self.etkilesim else { return };
        let Some(i) = self.kartlar.iter().position(|k| k.id() == bt.id) else { return };
        let k = &self.kartlar[i];
        let s = k.s();
        let v = dondur(V::new(p.x - k.pivot.x, p.y - k.pivot.y), -k.aci);
        let olcek = bt.olcek0;
        if bt.oranli {
            let (tw, th) = (bt.taban0.w as f64 * olcek, bt.taban0.h as f64 * olcek);
            bt.sx = (v.x.abs() / bt.yerel0.x.abs().max(12.0 * s)).clamp(70.0 / tw, 1100.0 / tw);
            bt.sy = (v.y.abs() / bt.yerel0.y.abs().max(12.0 * s)).clamp(70.0 / th, 1100.0 / th);
        } else {
            let kk = v.uzunluk() / bt.yerel0.uzunluk().max(12.0 * s);
            bt.sx = kk.clamp(0.3 / olcek, 4.0 / olcek);
            bt.sy = bt.sx;
        }
        // Resim esnetilmez: kart her seferinde yeni boyunda, aslından yeniden çizilir (saniyede en çok ~40 kez).
        let simdi = Instant::now();
        if bt.son_cizim.map(|t| simdi.duration_since(t).as_secs_f64() < 1.0 / 40.0).unwrap_or(false) {
            return;
        }
        bt.son_cizim = Some(simdi);
        self.boyutu_uygula(i);
    }

    fn boyutu_uygula(&mut self, i: usize) {
        let Etkilesim::Boyutlandirma(bt) = &self.etkilesim else { return };
        if bt.oranli {
            self.kartlar[i].oge.en = Some(bt.taban0.w as f64 * bt.sx);
            self.kartlar[i].oge.boy = Some(bt.taban0.h as f64 * bt.sy);
        } else {
            self.kartlar[i].oge.olcek = (bt.olcek0 * bt.sx).clamp(0.3, 4.0);
        }
        self.kart_cizimini_yenile(i);
    }

    fn boyutlandirmayi_bitir(&mut self) {
        let Etkilesim::Boyutlandirma(bt) = &self.etkilesim else { return };
        let id = bt.id;
        if let Some(i) = self.indeks(id) {
            self.boyutu_uygula(i);
            self.kaydet_oge(i);
            let a = self.kartlar[i].sinirlar();
            self.kirlet(a);
        }
        self.etkilesim = Etkilesim::Yok;
        self.tutamac = None;
    }

    // MARK: - Çift tık

    pub fn cift_tiklandi(&mut self, i: usize) {
        let oge = self.kartlar[i].oge.clone();
        match oge.tur {
            Tur::Not => self.duzenlemeye_basla(i),
            Tur::Baglanti => {
                if let Some(a) = oge.adres {
                    self.istekler.push(Istek::Ac(a));
                }
            }
            Tur::Foto | Tur::Dosya => {
                if let Some(yol) = oge.dosya_yolu.as_ref().filter(|y| std::path::Path::new(y).exists()) {
                    self.istekler.push(Istek::Ac(yol.clone()));
                } else if oge.tur == Tur::Foto && oge.resim.is_some() {
                    let yol = self.depo.resim_yolu(oge.resim.as_deref().unwrap());
                    self.istekler.push(Istek::Ac(yol.to_string_lossy().into_owned()));
                } else {
                    let komut = self.komut_ekle(super::menu::Komut::Kaldir(oge.id));
                    self.istekler.push(Istek::Sor {
                        baslik: "Dosya bulunamadı".into(),
                        mesaj: format!(
                            "“{}” silinmiş ya da bulunamayan bir yere taşınmış olabilir. Kartı panodan kaldırayım mı?",
                            oge.metin
                        ),
                        evet: "Kartı Kaldır".into(),
                        hayir: "Kalsın".into(),
                        komut,
                    });
                }
            }
            Tur::Raptiye => self.kaldir(i, true, true),
            Tur::Takvim => self.istekler.push(Istek::TakvimAc),
        }
    }

    /// Kartın taban boyutunu sorgulamak için dışarıdan (testler).
    pub fn taban(&mut self, i: usize) -> Boyut {
        let o = self.kartlar[i].oge.clone();
        let t = self.taban_boyutu(&o);
        b(t.w, t.h)
    }
}

// MARK: - Tıklanabilir alanlar (başka iş parçacığındaki fare kancası için)

/// Panonun tıklanabilir bir şekli (pano px).
#[derive(Clone, Debug)]
pub enum Sekil {
    /// Döndürülmüş kart: dört köşe (sırayla).
    Dortgen([V; 4]),
    Daire(V, f64),
    Kutu(Dikdortgen),
}

/// Farenin nerede tıklanabileceğinin özeti: kanca iş parçacığı panoya dokunmadan buna bakar.
#[derive(Clone, Debug, Default)]
pub struct IsabetHaritasi {
    pub acik: bool,
    /// Sürükleme, düzenleme ya da dışarıdan bırakma sürüyor: her yer panonun.
    pub tumu: bool,
    pub elde_ip: bool,
    pub sekiller: Vec<Sekil>,
}

impl IsabetHaritasi {
    pub fn icerir(&self, p: V) -> bool {
        if !self.acik {
            return false;
        }
        if self.tumu {
            return true;
        }
        self.sekiller.iter().any(|s| match s {
            Sekil::Kutu(r) => r.icerir(p.nokta()),
            Sekil::Daire(m, r) => (p.x - m.x).hypot(p.y - m.y) <= *r,
            Sekil::Dortgen(k) => {
                let mut isaret = 0.0f64;
                for i in 0..4 {
                    let (a, b) = (k[i], k[(i + 1) % 4]);
                    let c = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
                    if c.abs() < 1e-9 {
                        continue;
                    }
                    if isaret == 0.0 {
                        isaret = c.signum();
                    } else if c.signum() != isaret {
                        return false;
                    }
                }
                true
            }
        })
    }
}

impl Pano {
    pub fn isabet_haritasi(&self) -> IsabetHaritasi {
        let mut h = IsabetHaritasi {
            acik: self.acik,
            tumu: !matches!(self.etkilesim, Etkilesim::Yok) || (self.yakalayici && self.acik) || self.duzenleme.is_some(),
            elde_ip: self.eldeki_ip.is_some(),
            sekiller: Vec::new(),
        };
        if !self.acik {
            return h;
        }
        for k in &self.kartlar {
            if k.gizli || k.dusus.is_some() {
                continue;
            }
            let Some(c) = &k.cizim else { continue };
            let ic = c.kart.icerik_kutusu().ic(-2.0, -2.0);
            let koseler = [cizim::n(ic.x, ic.y), cizim::n(ic.max_x(), ic.y), cizim::n(ic.max_x(), ic.max_y()), cizim::n(ic.x, ic.max_y())];
            h.sekiller.push(Sekil::Dortgen(koseler.map(|q| k.gorunumde(q))));
            if k.raptiyeli() {
                let (m, r) = k.raptiye_yeri();
                h.sekiller.push(Sekil::Daire(m, r + 4.0 * k.s()));
            }
        }
        if let Some(raf) = &self.raf {
            for (_, r) in &raf.bolgeler {
                let r = r.ic(-4.0, -4.0);
                h.sekiller.push(Sekil::Kutu(cizim::d(raf.alan.x + r.x * raf.s, raf.alan.y + r.y * raf.s, r.w * raf.s, r.h * raf.s)));
            }
        }
        h
    }
}
