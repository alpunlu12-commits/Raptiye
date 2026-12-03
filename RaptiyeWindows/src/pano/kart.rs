//! Panodaki tek bir kartın durumu (Mac'teki `Kart` sınıfının fizik ve animasyon kısmı): raptiyeden sarkma,
//! sallanma, raptiyenin batması, belirme, kaybolma, sökülüp düşme, takvim yaprağının kopması.
//!
//! Birimler: konumlar pano uzayında piksel (y yukarı); kartın kendi ölçüleri nokta (pt). `s` = ekran ölçeği
//! (px/pt). Fizik Mac'teki gibi nokta cinsinden düşünülmüş sabitlerle, `s` ile piksele çevrilerek çalışır.

use std::rc::Rc;

use crate::cizim::{self, d, n, Boyut, Dikdortgen, Nokta, Resim};
use crate::model::{PanoOgesi, Stil, Tur, Tutucu};
use crate::ses::SesTuru;

use super::gecis::{Egri, Gecis};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V {
    pub x: f64,
    pub y: f64,
}

impl V {
    pub fn new(x: f64, y: f64) -> V {
        V { x, y }
    }
    pub fn nokta(self) -> Nokta {
        n(self.x as f32, self.y as f32)
    }
    pub fn uzunluk(self) -> f64 {
        self.x.hypot(self.y)
    }
}

/// Kartı tutan şeyin resmi (raptiye ya da mıknatıs), gölgesi, boyu (pt) ve başının yarıçapı (pt).
pub struct TutucuResmi {
    pub resim: Resim,
    pub golge: Resim,
    pub boyut: Boyut,
    pub yaricap: f32,
    pub buzdolabi: bool,
}

/// Kartın çizilmiş hali ve gölgeleri (ekran ölçeğinde).
pub struct KartCizimi {
    /// Bu çizimin yapıldığı ekran ölçeği (px/pt).
    pub s: f32,
    /// Resim `s × büyütme` çözünürlükte; boyut, raptiye ve içerik büyütülmüş pt cinsinden.
    pub kart: cizim::Kart,
    /// Kalkma 0 ve 1 için bulanık gölge (siyah; alfa = gölge), `golge_pay` piksel paylı.
    pub golge: [Resim; 2],
    pub golge_pay: f32,
    pub tutucu: Rc<TutucuResmi>,
    /// Raptiyenin boyu (1 = normal).
    pub raptiye_taban: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hal {
    Duruyor,
    Tutuluyor,
    Oturuyor,
}

/// Sökülen kartın düşüşü.
pub struct Dusus {
    pub t: f64,
    pub raptiyeli: bool,
    pub donus: f64,
    pub aci0: f64,
}

pub const DUSUS_SURESI: f64 = 0.62;

/// Takvimden kopan yaprak.
pub struct Yaprak {
    pub t: f64,
    pub sayfa: Resim,
    /// Yaprağın kart üzerindeki yeri (büyütülmüş pt, kart koordinatı).
    pub alan: Dikdortgen,
    pub yon: f64,
}

pub const YAPRAK_SURESI: f64 = 1.0;

pub struct KartDurumu {
    pub oge: PanoOgesi,
    pub cizim: Option<KartCizimi>,
    pub hal: Hal,
    pub pivot: V,
    pub pivot_hiz: V,
    pub pivot_hedef: Option<V>,
    pub aci: f64,
    pub aci_hiz: f64,
    /// Sarkacın eşdeğer boyu (px).
    pub sarkac_boyu: f64,
    pub kalkma: Gecis,
    pub raptiye_z: Gecis,
    pub vurus: Gecis,
    pub ses_bekliyor: Option<(f64, SesTuru)>,
    /// Görünürlük (0...1): belirirken ve kaybolurken.
    pub gorunurluk: Gecis,
    /// Belirme animasyonu başlamadan önceki bekleme: (kalan sn, sesli, tutturma sesi).
    pub belir_bekliyor: Option<(f64, bool, SesTuru)>,
    pub gizli: bool,
    pub dusus: Option<Dusus>,
    pub yaprak: Option<Yaprak>,
    /// Yaprak takvimde gösterilen gün.
    pub takvim_gunu: Option<chrono::NaiveDate>,
    /// Düzenlenirken kart düz durur ve üstte çizilir.
    pub duzenleniyor: bool,
}

/// Yer çekimi (nokta/sn²). Ekrandaki not, gerçek bir yapışkan not boyunda (1 nokta ≈ 0,4 mm) kabul edilir.
const YER_CEKIMI: f64 = 25_000.0;

impl KartDurumu {
    pub fn new(oge: PanoOgesi) -> KartDurumu {
        let pivot = V::new(oge.x, oge.y);
        let mut k = KartDurumu {
            oge,
            cizim: None,
            hal: Hal::Duruyor,
            pivot,
            pivot_hiz: V::default(),
            pivot_hedef: None,
            aci: 0.0,
            aci_hiz: 0.0,
            sarkac_boyu: 150.0,
            kalkma: Gecis::new(0.0),
            raptiye_z: Gecis::new(0.0),
            vurus: Gecis::new(0.0),
            ses_bekliyor: None,
            gorunurluk: Gecis::new(1.0),
            belir_bekliyor: None,
            gizli: true,
            dusus: None,
            yaprak: None,
            takvim_gunu: None,
            duzenleniyor: false,
        };
        k.aci = k.dinlenme_acisi();
        k
    }

    pub fn id(&self) -> uuid::Uuid {
        self.oge.id
    }

    pub fn s(&self) -> f64 {
        self.cizim.as_ref().map(|c| c.s as f64).unwrap_or(1.0)
    }

    pub fn salinir(&self) -> bool {
        self.oge.tur != Tur::Raptiye && self.oge.tutucu != Tutucu::Yok
    }

    pub fn dinlenme_acisi(&self) -> f64 {
        if self.oge.tutucu == Tutucu::Ip || self.duzenleniyor {
            0.0
        } else {
            self.oge.aci
        }
    }

    pub fn raptiyeli(&self) -> bool {
        self.cizim.as_ref().map(|c| c.kart.raptiyeli).unwrap_or(self.oge.tutucu != Tutucu::Yok)
    }

    pub fn seffaf(&self) -> bool {
        self.cizim.as_ref().map(|c| c.kart.seffaf).unwrap_or(false)
    }

    /// Sönüm oranı: tutulurken kart raptiyeden serbestçe sarkar; raptiye batınca sürtünme kartı hemen durdurur.
    /// İple asılı kart ise hep serbest sallanır.
    fn sonum(&self) -> f64 {
        match self.oge.tutucu {
            Tutucu::Ip => 0.05,
            Tutucu::Kiskac => {
                if self.hal == Hal::Tutuluyor {
                    0.25
                } else {
                    0.45
                }
            }
            _ => {
                if self.hal == Hal::Tutuluyor {
                    0.42
                } else {
                    0.8
                }
            }
        }
    }

    /// Hava direnci (1/sn): kağıt yüksek, kesik nesne düşük.
    fn hava_direnci(&self) -> f64 {
        if self.oge.tur == Tur::Foto && self.oge.stil == Some(Stil::Nesne) {
            1.0
        } else {
            2.0
        }
    }

    /// Yeni çizim geldi: sarkacın boyu yeniden hesaplanır.
    pub fn cizimi_ayarla(&mut self, c: KartCizimi) {
        let s = c.s as f64;
        let ic = c.kart.icerik_kutusu();
        let r = c.kart.raptiye;
        let dd = 14.0f64.max(((ic.mid_x() - r.x) as f64).hypot((ic.mid_y() - r.y) as f64));
        let (w, h) = (ic.w as f64, ic.h as f64);
        // Kartı raptiyesinin etrafında dönen bir levha sayarak (I / m·d).
        self.sarkac_boyu = ((w * w + h * h) / 12.0 + dd * dd) / dd * s;
        self.cizim = Some(c);
    }

    // MARK: - Geometri

    pub fn kart_olcek(&self) -> f64 {
        (1.0 + 0.03 * self.kalkma.deger()) * (1.0 - 0.012 * self.vurus.deger())
    }

    /// Kart üzerindeki bir noktanın (kart koordinatı, pt) panodaki yeri (px).
    pub fn gorunumde(&self, q: Nokta) -> V {
        let Some(c) = &self.cizim else { return self.pivot };
        let s = self.s() * self.kart_olcek();
        let vx = (q.x - c.kart.raptiye.x) as f64 * s;
        let vy = (q.y - c.kart.raptiye.y) as f64 * s;
        let (sn, cs) = self.aci.sin_cos();
        V::new(self.pivot.x + vx * cs - vy * sn, self.pivot.y + vx * sn + vy * cs)
    }

    /// Panodaki bir noktanın kart üzerindeki yeri (gorunumde'nin tersi).
    pub fn kart_noktasi(&self, p: V) -> Nokta {
        let Some(c) = &self.cizim else { return n(0.0, 0.0) };
        let s = self.s() * self.kart_olcek();
        let (vx, vy) = (p.x - self.pivot.x, p.y - self.pivot.y);
        let (sn, cs) = (-self.aci).sin_cos();
        n(
            ((vx * cs - vy * sn) / s) as f32 + c.kart.raptiye.x,
            ((vx * sn + vy * cs) / s) as f32 + c.kart.raptiye.y,
        )
    }

    /// Raptiyenin şu anki (canlandırılan) yeri ve dibinin yarıçapı (px): ipler buraya dolanır.
    pub fn raptiye_yeri(&self) -> (V, f64) {
        let s = self.s();
        let z = self.raptiye_z.deger();
        let (yaricap, taban) = match &self.cizim {
            Some(c) => (c.tutucu.yaricap as f64, c.raptiye_taban as f64),
            None => (9.0, 1.0),
        };
        (V::new(self.pivot.x, self.pivot.y + z * 1.5 * s), (yaricap + 1.5) * taban * (1.0 + 0.14 * z) * s)
    }

    fn raptiye_yaricapi_px(&self) -> f64 {
        match &self.cizim {
            Some(c) => c.tutucu.yaricap as f64 * c.raptiye_taban as f64 * self.s(),
            None => 9.0,
        }
    }

    /// Nokta raptiyenin başının üstünde mi?
    pub fn raptiyede_mi(&self, p: V) -> bool {
        let taban = self.cizim.as_ref().map(|c| c.raptiye_taban as f64).unwrap_or(1.0);
        self.raptiyeli()
            && (p.x - self.pivot.x).hypot(p.y - self.pivot.y) <= self.raptiye_yaricapi_px() + 4.0 * taban * self.s()
    }

    /// Nokta kartın (ya da raptiyenin) üstünde mi? Döndürülmüş kart hesaba katılır.
    pub fn icerde(&self, p: V) -> bool {
        if self.gizli || self.dusus.is_some() {
            return false;
        }
        let taban = self.cizim.as_ref().map(|c| c.raptiye_taban as f64).unwrap_or(1.0);
        if self.raptiyeli() && (p.x - self.pivot.x).hypot(p.y - self.pivot.y) < self.raptiye_yaricapi_px() + 3.0 * taban * self.s() {
            return true;
        }
        let Some(c) = &self.cizim else { return false };
        c.kart.icerik_kutusu().ic(-2.0, -2.0).icerir(self.kart_noktasi(p))
    }

    /// Noktaya yakın köşe (0: sol alt, 1: sağ alt, 2: sol üst, 3: sağ üst).
    pub fn kose_bul(&self, p: V) -> Option<usize> {
        let c = self.cizim.as_ref()?;
        let ic = c.kart.icerik_kutusu();
        let koseler = [n(ic.x, ic.y), n(ic.max_x(), ic.y), n(ic.x, ic.max_y()), n(ic.max_x(), ic.max_y())];
        koseler.iter().position(|k| {
            let g = self.gorunumde(*k);
            (g.x - p.x).hypot(g.y - p.y) < 18.0 * self.s()
        })
    }

    /// Kartın düz dururkenki dikdörtgeni (pano px); boş yer ararken kullanılır.
    pub fn kutu(&self) -> Dikdortgen {
        match &self.cizim {
            Some(c) => {
                let s = c.s;
                let ic = c.kart.icerik_kutusu();
                let r = c.kart.raptiye;
                d(
                    self.oge.x as f32 + (ic.x - r.x) * s,
                    self.oge.y as f32 + (ic.y - r.y) * s,
                    ic.w * s,
                    ic.h * s,
                )
            }
            None => d(self.oge.x as f32 - 90.0, self.oge.y as f32 - 180.0, 180.0, 180.0),
        }
    }

    /// Kartın ekranda kapladığı alan (gölge, raptiye ve düşüş dahil; kirli alan hesabı için).
    pub fn sinirlar(&self) -> Dikdortgen {
        let Some(c) = &self.cizim else {
            return d(self.pivot.x as f32 - 200.0, self.pivot.y as f32 - 300.0, 400.0, 400.0);
        };
        let s = c.s as f64;
        let b = c.kart.boyut;
        let r = c.kart.raptiye;
        // Raptiyeden en uzak köşe: kart her açıda bu dairenin içinde kalır.
        let koseler = [(0.0, 0.0), (b.w, 0.0), (0.0, b.h), (b.w, b.h)];
        let mut yaricap: f64 = 0.0;
        for (x, y) in koseler {
            yaricap = yaricap.max(((x - r.x) as f64).hypot((y - r.y) as f64));
        }
        let tutucu = (c.tutucu.boyut.w.max(c.tutucu.boyut.h) as f64) * c.raptiye_taban as f64 * 1.8;
        yaricap = (yaricap * 1.06 + 30.0).max(tutucu) * s + c.golge_pay as f64 + 30.0 * s;
        let mut alan = d(
            (self.pivot.x - yaricap) as f32,
            (self.pivot.y - yaricap) as f32,
            (2.0 * yaricap) as f32,
            (2.0 * yaricap + 45.0 * s) as f32,
        );
        if self.dusus.is_some() || self.yaprak.is_some() {
            // Düşerken aşağı doğru uzar.
            alan = alan.birlesim(&alan.kaydir(0.0, -(800.0 * s) as f32));
            alan = alan.ic(-(80.0 * s) as f32, 0.0);
        }
        alan
    }

    // MARK: - Fizik

    pub fn canli(&self) -> bool {
        self.hal != Hal::Duruyor
            || self.pivot_hedef.is_some()
            || self.kalkma.suruyor()
            || self.raptiye_z.suruyor()
            || self.vurus.suruyor()
            || self.gorunurluk.suruyor()
            || self.ses_bekliyor.is_some()
            || self.belir_bekliyor.is_some()
            || self.dusus.is_some()
            || self.yaprak.is_some()
    }

    /// Bir kare ilerletir. Dönüş: (raptiye oynadı mı, çalınacak ses).
    pub fn tik(&mut self, gecen: f64) -> (bool, Option<SesTuru>) {
        let mut ses = None;
        if let Some((kalan, sesli, tur)) = self.belir_bekliyor {
            if kalan - gecen > 0.0 {
                self.belir_bekliyor = Some((kalan - gecen, sesli, tur));
                return (false, None);
            }
            self.belir_bekliyor = None;
            self.belirmeyi_baslat(sesli, tur);
        }
        if let Some(dusus) = &mut self.dusus {
            dusus.t += gecen;
            return (false, None);
        }
        if let Some(y) = &mut self.yaprak {
            y.t += gecen;
            if y.t >= YAPRAK_SURESI {
                self.yaprak = None;
            }
        }
        let oynadi = self.pivot_hedef.is_some() || self.raptiye_z.suruyor();
        let dt = gecen.min(1.0 / 30.0);
        let adim_sayisi = 8;
        let h = dt / adim_sayisi as f64;
        let s = self.s();
        let g = YER_CEKIMI * s;
        let w0 = (g / self.sarkac_boyu).sqrt();
        let dinlenme = self.dinlenme_acisi();
        let salinir = self.salinir();
        let sonum = self.sonum();
        let hava = self.hava_direnci();
        for _ in 0..adim_sayisi {
            // 1. Raptiye fareyi yumuşakça izler (fare olaylarının titreşimi süzülür, ivme düzgün çıkar).
            let mut ivme = V::default();
            if let Some(hedef) = self.pivot_hedef {
                let w = 40.0;
                let mut ax = -w * w * (self.pivot.x - hedef.x) - 2.0 * w * self.pivot_hiz.x;
                let mut ay = -w * w * (self.pivot.y - hedef.y) - 2.0 * w * self.pivot_hiz.y;
                let buyukluk = ax.hypot(ay);
                let sinir = g * 3.0;
                if buyukluk > sinir {
                    ax *= sinir / buyukluk;
                    ay *= sinir / buyukluk;
                }
                self.pivot_hiz.x += ax * h;
                self.pivot_hiz.y += ay * h;
                self.pivot.x += self.pivot_hiz.x * h;
                self.pivot.y += self.pivot_hiz.y * h;
                ivme = V::new(ax, ay);
            }
            // 2. Kart, hareket eden bir raptiyeden sarkan sarkaçtır: yer çekimi, raptiyenin ivmesi, hava direnci, sürtünme.
            if !salinir {
                continue;
            }
            let fark = self.aci - dinlenme;
            let etkin_g = (g * 0.3).max(g + ivme.y);
            let mut a = -(etkin_g / self.sarkac_boyu) * fark.sin() - (ivme.x / self.sarkac_boyu) * fark.cos();
            a -= (hava / self.sarkac_boyu) * (self.pivot_hiz.x * fark.cos() + self.pivot_hiz.y * fark.sin());
            a -= (2.0 * sonum * w0 + hava) * self.aci_hiz;
            self.aci_hiz += a * h;
            self.aci += self.aci_hiz * h;
            // Kart raptiyenin üstüne savrulamaz.
            let sinir_aci = if self.oge.tutucu == Tutucu::Ip { 1.3 } else { 1.0 };
            if (self.aci - dinlenme).abs() > sinir_aci {
                self.aci = dinlenme + if self.aci > dinlenme { sinir_aci } else { -sinir_aci };
                self.aci_hiz *= -0.3;
            }
        }
        if let Some(hedef) = self.pivot_hedef {
            if self.hal != Hal::Tutuluyor
                && (self.pivot.x - hedef.x).hypot(self.pivot.y - hedef.y) < 0.3 * s
                && self.pivot_hiz.uzunluk() < 4.0 * s
            {
                self.pivot = hedef;
                self.pivot_hiz = V::default();
                self.pivot_hedef = None;
            }
        }
        self.kalkma.ilerle(dt);
        self.raptiye_z.ilerle(dt);
        self.vurus.ilerle(dt);
        self.gorunurluk.ilerle(gecen);
        if self.gorunurluk.deger() <= 0.001 && !self.gorunurluk.suruyor() && self.hal == Hal::Duruyor {
            self.gizli = true;
        }
        if let Some((kalan, tur)) = self.ses_bekliyor {
            if kalan - dt <= 0.0 {
                self.ses_bekliyor = None;
                ses = Some(tur);
            } else {
                self.ses_bekliyor = Some((kalan - dt, tur));
            }
        }
        // 3. Her şey durunca saat de durur (boşta işlemci kullanılmaz).
        let durdu = !salinir || ((self.aci - dinlenme).abs() < 0.0015 && self.aci_hiz.abs() < 0.01);
        if self.hal != Hal::Tutuluyor
            && self.pivot_hedef.is_none()
            && !self.kalkma.suruyor()
            && !self.raptiye_z.suruyor()
            && !self.vurus.suruyor()
            && self.ses_bekliyor.is_none()
            && durdu
        {
            if salinir {
                self.aci = dinlenme;
                self.aci_hiz = 0.0;
            }
            self.hal = Hal::Duruyor;
        }
        (oynadi, ses)
    }

    /// Kart panodan alınır: raptiye çıkar (ya da çıkartma kalkar), kart elde raptiyesinden sarkar.
    pub fn ele_al(&mut self) -> Option<SesTuru> {
        self.hal = Hal::Tutuluyor;
        self.pivot = V::new(self.oge.x, self.oge.y);
        self.pivot_hiz = V::default();
        self.pivot_hedef = Some(self.pivot);
        if self.raptiyeli() {
            self.raptiye_z.git(1.0, 0.09, Egri::Yavaslayan);
        }
        self.kalkma.git(1.0, 0.12, Egri::Yavaslayan);
        self.vurus.ayarla(0.0);
        if self.oge.tur != Tur::Raptiye {
            Some(SesTuru::Kalkma)
        } else {
            None
        }
    }

    /// Kart bırakılır: raptiye hızlanarak batar, kart panoya yaslanır, raptiye oturunca ses gelir.
    pub fn cak(&mut self, hedef: V, tutturma_sesi: SesTuru) {
        self.hal = Hal::Oturuyor;
        self.pivot_hedef = Some(hedef);
        self.oge.x = hedef.x;
        self.oge.y = hedef.y;
        let basma = 0.1;
        if self.raptiyeli() {
            self.raptiye_z.git(0.0, basma, Egri::Hizlanan);
        }
        self.kalkma.git(0.0, basma + 0.03, Egri::Hizlanan);
        self.vurus.ayarla(0.0);
        self.vurus.bekle(basma);
        self.vurus.sonra(1.0, 0.03, Egri::Yavaslayan);
        self.vurus.sonra(0.0, 0.09, Egri::Yumusak);
        self.ses_bekliyor = Some((basma, tutturma_sesi));
    }

    /// Kartı hemen başka yere koyar (ekran değişince, testlerde).
    pub fn tasi(&mut self, p: V) {
        self.oge.x = p.x;
        self.oge.y = p.y;
        self.yerlestir();
    }

    pub fn yerlestir(&mut self) {
        self.pivot = V::new(self.oge.x, self.oge.y);
        self.pivot_hedef = None;
        self.pivot_hiz = V::default();
    }

    /// Kart panoya yerleştirilir: havadan iner, raptiye yukarıdan gelip batar (çıkartma bastırılır).
    pub fn belir(&mut self, gecikme: f64, animasyonlu: bool, sesli: bool, tutturma_sesi: SesTuru) {
        self.yerlestir();
        self.dusus = None;
        self.gizli = false;
        if !animasyonlu {
            self.aci = self.dinlenme_acisi();
            self.aci_hiz = 0.0;
            self.kalkma.ayarla(0.0);
            self.raptiye_z.ayarla(0.0);
            self.vurus.ayarla(0.0);
            self.gorunurluk.ayarla(1.0);
            self.hal = Hal::Duruyor;
            self.belir_bekliyor = None;
            return;
        }
        let sapma = match self.oge.tutucu {
            Tutucu::Ip => 0.32,
            Tutucu::Kiskac => 0.12,
            _ => 0.05,
        };
        self.aci = self.dinlenme_acisi() + if self.oge.id_bayti(1) % 2 == 0 { sapma } else { -sapma };
        self.aci_hiz = 0.0;
        self.kalkma.ayarla(1.0);
        self.raptiye_z.ayarla(if self.raptiyeli() { 2.4 } else { 0.0 });
        self.vurus.ayarla(0.0);
        self.hal = Hal::Oturuyor;
        self.gorunurluk.ayarla(0.0);
        self.belir_bekliyor = Some((gecikme, sesli, tutturma_sesi));
    }

    fn belirmeyi_baslat(&mut self, sesli: bool, tur: SesTuru) {
        self.gorunurluk.git(1.0, 0.1, Egri::Yumusak);
        let inis = 0.2;
        if self.raptiyeli() {
            self.raptiye_z.git(0.0, inis, Egri::Hizlanan);
        }
        self.kalkma.bekle(inis - 0.11);
        self.kalkma.sonra(0.0, 0.12, Egri::Hizlanan);
        self.vurus.bekle(inis);
        self.vurus.sonra(1.0, 0.03, Egri::Yavaslayan);
        self.vurus.sonra(0.0, 0.09, Egri::Yumusak);
        if sesli {
            self.ses_bekliyor = Some((inis, tur));
        }
    }

    /// Pano kapanırken: kart hafifçe solup kaybolur.
    pub fn kaybol(&mut self, animasyonlu: bool) {
        self.belir_bekliyor = None;
        self.hal = Hal::Duruyor;
        self.pivot_hedef = None;
        if animasyonlu && !self.gizli {
            self.gorunurluk.git(0.0, 0.22, Egri::Yumusak);
        } else {
            self.gorunurluk.ayarla(0.0);
            self.gizli = true;
        }
    }

    /// Raptiye çekilip atılır; kart, yer çekimi ve hava direnciyle dönerek düşer.
    pub fn sok(&mut self) {
        let isaret = if self.aci_hiz != 0.0 {
            self.aci_hiz.signum()
        } else if self.oge.id_bayti(2) % 2 == 0 {
            1.0
        } else {
            -1.0
        };
        self.dusus = Some(Dusus {
            t: 0.0,
            raptiyeli: self.raptiyeli(),
            donus: isaret * cizim::zar(1.6, 2.8) as f64,
            aci0: self.aci,
        });
        self.hal = Hal::Duruyor;
        self.pivot_hedef = None;
    }

    pub fn dustu_mu(&self) -> bool {
        self.dusus.as_ref().map(|d| d.t >= DUSUS_SURESI).unwrap_or(false)
    }

    /// Tutturma şekli değişti: kart hafifçe sallanır, raptiye batar.
    pub fn tutucu_degisti(&mut self, ses: SesTuru) -> SesTuru {
        self.aci = self.dinlenme_acisi() + if self.oge.tutucu == Tutucu::Ip { 0.28 } else { 0.04 };
        self.aci_hiz = 0.0;
        self.hal = Hal::Oturuyor;
        self.vurus.ayarla(0.0);
        self.vurus.sonra(1.0, 0.03, Egri::Yavaslayan);
        self.vurus.sonra(0.0, 0.09, Egri::Yumusak);
        ses
    }

    /// Kartın şu anki görünüm durumu (çizim için): kartın merkezi, açısı, ölçeği, saydamlığı.
    pub fn gorunum(&self) -> KartGorunumu {
        let s = self.s();
        let mut g = KartGorunumu {
            merkez: self.pivot,
            aci: self.aci,
            olcek: self.kart_olcek(),
            saydamlik: if self.gizli { 0.0 } else { self.gorunurluk.deger() },
            kalkma: self.kalkma.deger(),
            raptiye_z: self.raptiye_z.deger(),
            vurus: self.vurus.deger(),
            raptiye_kayma: V::default(),
            raptiye_buyume: 1.0,
            raptiye_saydamlik: 1.0,
        };
        if let Some(dusus) = &self.dusus {
            // Düşüş: v' = -g - k·v (hava direnciyle), hafif yalpalayarak dönme.
            let bekleme = if dusus.raptiyeli { 0.07 } else { 0.0 };
            let te = (dusus.t - bekleme).max(0.0);
            let (g_dus, k) = (9000.0, 4.5);
            let y = -(g_dus / k) * (te - (1.0 - (-k * te).exp()) / k);
            let x = (te * 7.0).sin() * 7.0 * te;
            g.merkez = V::new(self.pivot.x + x * s, self.pivot.y + y * s);
            g.aci = dusus.aci0 + dusus.donus * te + 0.07 * (te * 11.0).sin();
            let u = dusus.t / DUSUS_SURESI;
            g.saydamlik *= if u < 0.55 { 1.0 } else { (1.0 - (u - 0.55) / 0.45).max(0.0) };
            // Raptiye yukarı fırlar, büyür, kaybolur.
            let r = (dusus.t / 0.2).min(1.0);
            let e = 1.0 - (1.0 - r) * (1.0 - r);
            g.raptiye_kayma = V::new(16.0 * e * s, 26.0 * e * s);
            g.raptiye_buyume = 1.0 + 0.7 * e;
            g.raptiye_saydamlik = 1.0 - e;
        }
        g
    }
}

/// Bir kartın çizim anındaki durumu.
pub struct KartGorunumu {
    /// Raptiyenin (kartın döndüğü noktanın) panodaki yeri (px).
    pub merkez: V,
    pub aci: f64,
    pub olcek: f64,
    pub saydamlik: f64,
    pub kalkma: f64,
    pub raptiye_z: f64,
    pub vurus: f64,
    pub raptiye_kayma: V,
    pub raptiye_buyume: f64,
    pub raptiye_saydamlik: f64,
}
