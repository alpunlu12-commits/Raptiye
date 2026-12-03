//! Mantar panoyu yönetir (Mac'teki PanoDenetleyici + Kart'ın etkileşim kısmı + IpKatmani + MalzemeKutusu):
//! kartlar, iğneleme, kaldırma, ipler, malzeme rafı, not düzenleme, yaprak takvim ve kayıt.
//!
//! Platformdan bağımsızdır: ekranları ve fareyi `Ortam`dan sorar, yan etkileri (ses, menü, dosya açma,
//! arka planı gösterme...) `istekler` kuyruğuna koyar; Windows katmanı bunları yürütür. Böylece bütün
//! mantık Mac'te de çalıştırılıp denenebilir.

pub mod ciz;
mod duzenleme;
mod fare;
pub mod gecis;
mod iceri;
pub mod kart;
mod menu;

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

use chrono::NaiveDate;
use uuid::Uuid;

use crate::cizim::{self, b, d, kartlar, mantar, miknatis, Boyut, Dikdortgen, Resim};
use crate::model::{IpBaglantisi, Malzeme, PanoDeposu, PanoOgesi, PanoTuru, Stil, Tur, Tutucu};
use crate::ses::{self, SesSecici, SesTuru};
use crate::takvim::{TakvimGunu, TakvimSehri};

pub use duzenleme::{Duzenleme, DuzenlemeTuru, Tus};
pub use fare::{Imlec, IsabetHaritasi, Sekil, Tuslar};
pub use iceri::DisVeri;
pub use kart::{KartCizimi, KartDurumu, TutucuResmi, V};
pub use menu::MenuOgesi;
use menu::Komut;

/// Bir ekran (monitör): pano uzayında (px, y yukarı) çerçevesi, görev çubuğu dışındaki alanı ve ölçeği (DPI/96).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ekran {
    pub cerceve: Dikdortgen,
    pub gorunur: Dikdortgen,
    pub olcek: f32,
    pub ana: bool,
}

/// Panonun dünyayla ilgili sorduğu şeyler (Windows'ta gerçek ekranlar, Mac'teki denemelerde sahte).
pub trait Ortam {
    fn ekranlar(&self) -> Vec<Ekran>;
    /// Farenin pano uzayındaki yeri.
    fn fare(&self) -> V;
    fn bugun(&self) -> NaiveDate;
    /// Dosyanın küçük resmi ya da simgesi (yoksa None).
    fn dosya_onizlemesi(&self, yol: &Path) -> Option<Resim>;
}

/// Panonun platformdan istediği yan etkiler; Windows katmanı sırayla yürütür.
#[derive(Clone, Debug)]
pub enum Istek {
    Ses { tur: SesTuru, varyant: usize, duzey: f32 },
    Ac(String),
    KlasordeGoster(String),
    Kopyala(String),
    Menu { ogeler: Vec<MenuOgesi>, nokta: V },
    FotografSec { nokta: Option<V> },
    /// Evet/hayır sorusu; cevap `soru_cevaplandi(komut, evet)` ile gelir.
    Sor { baslik: String, mesaj: String, evet: String, hayir: String, komut: u32 },
    /// Not düzenlenirken klavye bu uygulamaya gelsin (true) / bıraksın (false).
    KlavyeAl(bool),
    TakvimAc,
    ArkaPlanGoster { animasyonlu: bool },
    ArkaPlanGizle { animasyonlu: bool },
    /// Ayar değişti, mantar yeniden çizilmeli.
    ArkaPlanYenile,
    /// Pano kendini açmak istiyor (menüdeki "Panoyu Göster" durumu da güncellensin).
    PanoyuAc,
}

/// Zamanı gelince yapılacak işler (Mac'teki DispatchQueue.main.asyncAfter karşılıkları).
enum Zamanli {
    Sok { id: Uuid, sesli: bool },
    Ekle(Box<PanoOgesi>),
    Duzenle(Uuid),
    YeniNot { nokta: Option<V>, malzeme: Malzeme },
    TakvimEkle,
    OrnekPano,
    BelirmeyiBaslat,
}

/// Sağ alttaki malzeme rafı.
pub struct Raf {
    pub resim: Resim,
    /// Rafın boyu (pt).
    pub boyut: Boyut,
    pub bolgeler: Vec<(Malzeme, Dikdortgen)>,
    pub s: f32,
    /// Rafın pano uzayındaki dikdörtgeni (px).
    pub alan: Dikdortgen,
    /// Açılırken aşağıdan kayarak gelir (0 → 1).
    pub gelis: gecis::Gecis,
}

pub struct Pano {
    pub depo: PanoDeposu,
    /// Z sırasıyla kartlar (sondaki en üstte); depodaki öğelerle aynı sırada tutulur.
    pub kartlar: Vec<KartDurumu>,
    pub acik: bool,
    ortam: Box<dyn Ortam>,
    pub istekler: Vec<Istek>,
    kirliler: Vec<Dikdortgen>,
    tumu_kirli: bool,
    pub raf: Option<Raf>,
    pub ipucu: Option<(String, f64)>,
    pub duzenleme: Option<Duzenleme>,
    etkilesim: fare::Etkilesim,
    /// Elde tutulan ip (kutudan ya da menüden): bir sonraki tıklanan raptiyeye bağlanır.
    pub eldeki_ip: Option<Uuid>,
    /// Çekilmekte olan ya da eldeki ipin ucu (pano px).
    pub ip_ucu: Option<V>,
    son_ip_rengi: i32,
    son_not_rengi: i32,
    komutlar: Vec<Komut>,
    resimler: HashMap<String, Rc<Resim>>,
    cikartmalar: HashMap<String, Rc<Resim>>,
    tutucular: HashMap<String, Rc<TutucuResmi>>,
    onizlemeler: HashMap<String, Option<Rc<Resim>>>,
    zamanlayicilar: Vec<(f64, Zamanli)>,
    /// Çekim için takvim bir gün ileri alınabilir (pano yeniden açılınca sıfırlanır).
    takvim_kaydirma: i64,
    son_gun: NaiveDate,
    ses_secici: SesSecici,
    /// Dışarıdan bir şey sürükleniyor: pano bütün ekranı bırakma alanı olarak kaplar.
    pub yakalayici: bool,
    /// Boyut tutamaçları görünen kart (Ctrl/Alt basılıyken üstünde gezinilen).
    tutamac: Option<Uuid>,
    /// Sürüklenen malzemenin hayaletinin son yeri (kirli alan için).
    son_hayalet: Option<Dikdortgen>,
}

const RASTGELE_ACI: f32 = 0.075;

fn rastgele_aci() -> f64 {
    cizim::zar(-RASTGELE_ACI, RASTGELE_ACI) as f64
}

impl Pano {
    pub fn new(depo: PanoDeposu, ortam: Box<dyn Ortam>) -> Pano {
        let bugun = ortam.bugun();
        let kartlar = depo.ogeler.iter().cloned().map(KartDurumu::new).collect();
        Pano {
            depo,
            kartlar,
            acik: false,
            ortam,
            istekler: Vec::new(),
            kirliler: Vec::new(),
            tumu_kirli: true,
            raf: None,
            ipucu: None,
            duzenleme: None,
            etkilesim: fare::Etkilesim::Yok,
            eldeki_ip: None,
            ip_ucu: None,
            son_ip_rengi: 0,
            son_not_rengi: -1,
            komutlar: Vec::new(),
            resimler: HashMap::new(),
            cikartmalar: HashMap::new(),
            tutucular: HashMap::new(),
            onizlemeler: HashMap::new(),
            zamanlayicilar: Vec::new(),
            takvim_kaydirma: 0,
            son_gun: bugun,
            ses_secici: SesSecici::new(),
            yakalayici: false,
            tutamac: None,
            son_hayalet: None,
        }
    }

    pub fn ayarlar(&self) -> &crate::model::Ayarlar {
        &self.depo.ayarlar
    }

    pub fn buzdolabi(&self) -> bool {
        self.depo.ayarlar.tur == PanoTuru::Buzdolabi
    }

    pub fn ekranlar(&self) -> Vec<Ekran> {
        self.ortam.ekranlar()
    }

    // MARK: - Kirli alanlar

    pub fn kirlet(&mut self, alan: Dikdortgen) {
        if !alan.bos_mu() {
            self.kirliler.push(alan);
        }
    }

    pub fn tumunu_kirlet(&mut self) {
        self.tumu_kirli = true;
    }

    /// Yeniden çizilmesi gereken alanlar (pano px). `None`: her yer.
    pub fn kirli_al(&mut self) -> Option<Vec<Dikdortgen>> {
        if self.tumu_kirli {
            self.tumu_kirli = false;
            self.kirliler.clear();
            return None;
        }
        Some(std::mem::take(&mut self.kirliler))
    }

    fn kart_kirlet(&mut self, i: usize) {
        if let Some((a, id)) = self.kartlar.get(i).map(|k| (k.sinirlar(), k.id())) {
            self.kirlet(a);
            // Ona bağlı ipler de.
            let alanlar: Vec<Dikdortgen> = self
                .depo
                .baglantilar
                .iter()
                .filter(|b| b.a == id || b.b == id)
                .filter_map(|b| self.ip_alani(b))
                .collect();
            for a in alanlar {
                self.kirlet(a);
            }
        }
    }

    // MARK: - Ses

    pub fn ses_cal(&mut self, tur: SesTuru) {
        if !self.depo.ayarlar.ses {
            return;
        }
        let varyant = self.ses_secici.sec(tur);
        let duzey = ses::ses_duzeyi(tur) * self.ses_secici.duzey_carpani();
        self.istekler.push(Istek::Ses { tur, varyant, duzey });
    }

    fn tutturma_sesi(&self, k: &KartDurumu) -> SesTuru {
        if !k.raptiyeli() {
            return SesTuru::Yapisma;
        }
        if self.buzdolabi() {
            SesTuru::Miknatis
        } else {
            SesTuru::Batma
        }
    }

    // MARK: - Aç / kapat

    pub fn goster(&mut self, animasyonlu: bool) {
        if self.acik {
            return;
        }
        self.acik = true;
        self.takvim_kaydirma = 0;
        self.kartlari_ekrana_sigdir();
        self.istekler.push(Istek::ArkaPlanGoster { animasyonlu: animasyonlu && self.depo.ayarlar.donusum });
        // Kartlar, arka plan dönüşürken belirir (Mac'te dönüşüm bitince başlıyordu).
        let gecikme = if animasyonlu && self.depo.ayarlar.donusum { 0.45 } else { 0.0 };
        self.zamanla(gecikme, Zamanli::BelirmeyiBaslat);
        if gecikme == 0.0 {
            self.zamanlayicilari_isle(0.0);
        }
    }

    fn kartlari_belirt(&mut self) {
        if !self.acik {
            return;
        }
        let animasyon = self.depo.ayarlar.donusum;
        let n = self.kartlar.len();
        let aralik = if n == 0 { 0.0 } else { (0.9 / n as f64).min(0.06) };
        for i in 0..n {
            self.kart_cizimini_yenile(i);
            let ses = self.tutturma_sesi(&self.kartlar[i]);
            self.kartlar[i].belir(if animasyon { i as f64 * aralik } else { 0.0 }, animasyon, false, ses);
        }
        if self.depo.ayarlar.malzeme_kutusu {
            self.rafi_goster(animasyon);
        }
        self.takvimleri_guncelle(false);
        // Takvim panoda hep dursun: ilk açılışta bir tane kendiliğinden asılır.
        if !self.depo.ayarlar.takvim_eklendi {
            self.depo.ayarlar.takvim_eklendi = true;
            self.depo.kirli = true;
            if !self.kartlar.iter().any(|k| k.oge.tur == Tur::Takvim) {
                self.zamanla(0.4, Zamanli::TakvimEkle);
            }
        }
        self.tumunu_kirlet();
    }

    pub fn gizle(&mut self, animasyonlu: bool) {
        if !self.acik {
            return;
        }
        self.duzenlemeyi_bitir();
        self.acik = false;
        self.ipi_birak();
        self.etkilesim = fare::Etkilesim::Yok;
        self.zamanlayicilar.retain(|(_, z)| matches!(z, Zamanli::Sok { .. }));
        for k in self.kartlar.iter_mut() {
            k.kaybol(animasyonlu);
        }
        self.raf = None;
        self.istekler.push(Istek::ArkaPlanGizle { animasyonlu: animasyonlu && self.depo.ayarlar.donusum });
        self.tumunu_kirlet();
    }

    /// Ayarlar değişti (pano türü, renk, doku, raf...): görünüm yenilenir.
    pub fn ayarlar_degisti(&mut self, arka_plan: bool, tutucular: bool) {
        if tutucular {
            self.tutucular.clear();
            for i in 0..self.kartlar.len() {
                self.kart_cizimini_yenile(i);
            }
            if self.raf.is_some() {
                self.rafi_goster(false);
            }
        }
        if arka_plan && self.acik {
            self.istekler.push(Istek::ArkaPlanYenile);
        }
        if self.acik {
            if self.depo.ayarlar.malzeme_kutusu && self.raf.is_none() {
                self.rafi_goster(true);
            } else if !self.depo.ayarlar.malzeme_kutusu {
                self.raf = None;
            }
        }
        self.depo.kirli = true;
        self.tumunu_kirlet();
    }

    /// Ekranlar değişti (monitör takıldı/çıkarıldı, çözünürlük, DPI).
    pub fn ekranlar_degisti(&mut self) {
        self.kartlari_ekrana_sigdir();
        for i in 0..self.kartlar.len() {
            let s = self.ekran_olcegi(self.kartlar[i].pivot);
            if self.kartlar[i].cizim.as_ref().map(|c| (c.s - s).abs() > 0.001).unwrap_or(true) {
                self.kart_cizimini_yenile(i);
            }
        }
        if self.raf.is_some() {
            self.rafi_goster(false);
        }
        self.tumunu_kirlet();
    }

    // MARK: - Zaman

    fn zamanla(&mut self, sure: f64, is: Zamanli) {
        self.zamanlayicilar.push((sure, is));
    }

    fn zamanlayicilari_isle(&mut self, dt: f64) {
        let mut hazir = Vec::new();
        let mut kalan = Vec::new();
        for (t, is) in std::mem::take(&mut self.zamanlayicilar) {
            if t - dt <= 0.0 {
                hazir.push(is);
            } else {
                kalan.push((t - dt, is));
            }
        }
        self.zamanlayicilar = kalan;
        for is in hazir {
            match is {
                Zamanli::Sok { id, sesli } => {
                    if let Some(i) = self.indeks(id) {
                        self.kaldir(i, true, sesli);
                    }
                }
                Zamanli::Ekle(oge) => {
                    if self.acik {
                        self.ekle(*oge, true);
                    }
                }
                Zamanli::Duzenle(id) => {
                    if let Some(i) = self.indeks(id) {
                        self.duzenlemeye_basla(i);
                    }
                }
                Zamanli::YeniNot { nokta, malzeme } => {
                    if self.acik {
                        self.yeni_not(nokta, malzeme);
                    }
                }
                Zamanli::TakvimEkle => {
                    if self.acik {
                        self.takvim_ekle(None);
                    }
                }
                Zamanli::OrnekPano => {
                    if self.acik {
                        self.ornek_pano_kur();
                    }
                }
                Zamanli::BelirmeyiBaslat => self.kartlari_belirt(),
            }
        }
    }

    /// Bir kare ilerletir. Dönüş: daha kare gerekiyor mu (animasyon sürüyor mu)?
    pub fn tik(&mut self, dt: f64) -> bool {
        self.zamanlayicilari_isle(dt);
        let mut sesler = Vec::new();
        let mut oynayanlar = Vec::new();
        let mut dusenler = Vec::new();
        for i in 0..self.kartlar.len() {
            if !self.kartlar[i].canli() {
                continue;
            }
            let once = self.kartlar[i].sinirlar();
            let (oynadi, ses) = self.kartlar[i].tik(dt);
            let sonra = self.kartlar[i].sinirlar();
            self.kirlet(once.birlesim(&sonra));
            if oynadi {
                oynayanlar.push(self.kartlar[i].id());
            }
            if let Some(s) = ses {
                sesler.push(s);
            }
            if self.kartlar[i].dustu_mu() {
                dusenler.push(self.kartlar[i].id());
            }
        }
        for id in oynayanlar {
            self.ipleri_kirlet(id);
        }
        for s in sesler {
            self.ses_cal(s);
        }
        for id in dusenler {
            if let Some(i) = self.indeks(id) {
                let a = self.kartlar[i].sinirlar();
                self.kirlet(a);
                self.kartlar.remove(i);
            }
        }
        if let Some(raf) = &mut self.raf {
            if raf.gelis.suruyor() {
                raf.gelis.ilerle(dt);
                let a = raf.alan.ic(0.0, -raf.alan.h * 1.5);
                self.kirliler.push(a);
            }
        }
        if let Some((_, kalan)) = &mut self.ipucu {
            *kalan -= dt;
            if *kalan <= 0.0 {
                self.ipucu = None;
                if let Some(a) = self.ipucu_alani() {
                    self.kirlet(a);
                }
            }
        }
        if let Some(dz) = &mut self.duzenleme {
            if dz.yanip_son(dt) {
                if let Some(a) = self.duzenleme_alani() {
                    self.kirlet(a);
                }
            }
        }
        self.canli_mi()
    }

    pub fn canli_mi(&self) -> bool {
        self.kartlar.iter().any(|k| k.canli())
            || !self.zamanlayicilar.is_empty()
            || self.raf.as_ref().map(|r| r.gelis.suruyor()).unwrap_or(false)
            || self.ipucu.is_some()
            || self.duzenleme.is_some()
    }

    /// Dakikada bir: gün değiştiyse takvim yaprakları koparılır.
    pub fn dakika(&mut self) {
        let bugun = self.ortam.bugun();
        if bugun != self.son_gun {
            self.son_gun = bugun;
            self.takvimleri_guncelle(true);
        }
    }

    // MARK: - Kartlar

    pub fn indeks(&self, id: Uuid) -> Option<usize> {
        self.kartlar.iter().position(|k| k.id() == id)
    }

    pub fn kaydet_oge(&mut self, i: usize) {
        let oge = self.kartlar[i].oge.clone();
        self.depo.guncelle(&oge);
    }

    pub fn ekle(&mut self, yeni: PanoOgesi, sesli: bool) -> usize {
        let mut oge = yeni;
        let p = self.ekranda_tut(V::new(oge.x, oge.y));
        oge.x = p.x;
        oge.y = p.y;
        self.depo.ekle(oge.clone());
        self.kartlar.push(KartDurumu::new(oge));
        let i = self.kartlar.len() - 1;
        self.kart_cizimini_yenile(i);
        if self.acik {
            let ses = self.tutturma_sesi(&self.kartlar[i]);
            self.kartlar[i].belir(0.0, true, sesli, ses);
        }
        self.kart_kirlet(i);
        i
    }

    /// Kartı kaldırır (animasyonluysa raptiye sökülür, kart düşer). İpleri de çözülür.
    pub fn kaldir(&mut self, i: usize, animasyonlu: bool, sesli: bool) {
        if i >= self.kartlar.len() {
            return;
        }
        if self.duzenleme.as_ref().map(|d| d.id == self.kartlar[i].id()).unwrap_or(false) {
            self.duzenleme = None;
            self.istekler.push(Istek::KlavyeAl(false));
        }
        let id = self.kartlar[i].id();
        let ip_alanlari: Vec<Dikdortgen> =
            self.depo.baglantilar.iter().filter(|b| b.a == id || b.b == id).filter_map(|b| self.ip_alani(b)).collect();
        for a in ip_alanlari {
            self.kirlet(a);
        }
        self.depo.kaldir(id);
        if self.eldeki_ip == Some(id) {
            self.ipi_birak();
        }
        self.kart_kirlet(i);
        if animasyonlu && self.acik && !self.kartlar[i].gizli {
            if sesli {
                let k = &self.kartlar[i];
                let raptiyeli = k.oge.tur == Tur::Raptiye || k.oge.tutucu != Tutucu::Yok;
                let ses = if !raptiyeli {
                    SesTuru::Kalkma
                } else if self.buzdolabi() {
                    SesTuru::MiknatisCekme
                } else {
                    SesTuru::Sokme
                };
                self.ses_cal(ses);
            }
            self.kartlar[i].sok();
        } else {
            self.kartlar.remove(i);
        }
    }

    pub fn hepsini_kaldir(&mut self, sadece_ornekler: bool) {
        let hedefler: Vec<Uuid> =
            self.kartlar.iter().filter(|k| !sadece_ornekler || k.oge.ornek).map(|k| k.id()).collect();
        for (i, id) in hedefler.into_iter().enumerate() {
            self.zamanla(i as f64 * 0.04, Zamanli::Sok { id, sesli: i % 3 == 0 });
        }
    }

    /// Kartı en üste alır (z sırası).
    pub fn ona_getir(&mut self, i: usize) -> usize {
        if i + 1 == self.kartlar.len() {
            return i;
        }
        let k = self.kartlar.remove(i);
        let id = k.id();
        self.kartlar.push(k);
        self.depo.en_uste(id);
        let son = self.kartlar.len() - 1;
        self.kart_kirlet(son);
        son
    }

    /// Ekran ölçeği (px/pt): noktanın bulunduğu ekranın.
    pub fn ekran_olcegi(&self, p: V) -> f32 {
        let ekranlar = self.ortam.ekranlar();
        let pn = p.nokta();
        ekranlar
            .iter()
            .find(|e| e.cerceve.icerir(pn))
            .or_else(|| ekranlar.iter().find(|e| e.ana))
            .or(ekranlar.first())
            .map(|e| e.olcek)
            .unwrap_or(1.0)
    }

    pub fn ana_ekran(&self) -> Ekran {
        let e = self.ortam.ekranlar();
        e.iter().find(|e| e.ana).or(e.first()).copied().unwrap_or(Ekran {
            cerceve: d(0.0, -1080.0, 1920.0, 1080.0),
            gorunur: d(0.0, -1040.0, 1920.0, 1040.0),
            olcek: 1.0,
            ana: true,
        })
    }

    fn farenin_ekrani(&self) -> Ekran {
        let f = self.ortam.fare().nokta();
        self.ortam.ekranlar().into_iter().find(|e| e.cerceve.icerir(f)).unwrap_or_else(|| self.ana_ekran())
    }

    /// Raptiye bağlı ekranlardan birinin üstünde kalsın; değilse en yakın ekranın içine alınır.
    pub fn ekranda_tut(&self, p: V) -> V {
        let ekranlar = self.ortam.ekranlar();
        let pn = p.nokta();
        if ekranlar.iter().any(|e| e.cerceve.ic(4.0, 4.0).icerir(pn)) {
            return p;
        }
        let uzaklik = |r: &Dikdortgen| -> f32 {
            let dx = (r.x - pn.x).max(0.0).max(pn.x - r.max_x());
            let dy = (r.y - pn.y).max(0.0).max(pn.y - r.max_y());
            dx.hypot(dy)
        };
        let Some(e) = ekranlar.iter().min_by(|a, b| uzaklik(&a.cerceve).partial_cmp(&uzaklik(&b.cerceve)).unwrap()) else {
            return p;
        };
        let s = e.olcek;
        let alan = e.gorunur.ic(60.0 * s, 40.0 * s);
        V::new(
            (p.x as f32).clamp(alan.x, alan.max_x()) as f64,
            (p.y as f32).clamp(alan.y + 160.0 * s, alan.max_y().max(alan.y + 160.0 * s)) as f64,
        )
    }

    /// Bağlı olmayan bir ekranda kalan kartlar kalan ekranda, başka kartların üstüne binmeyen boş yerlere taşınır.
    fn kartlari_ekrana_sigdir(&mut self) {
        let ekranlar = self.ortam.ekranlar();
        let disarida: Vec<usize> = (0..self.kartlar.len())
            .filter(|&i| {
                let p = n32(self.kartlar[i].oge.x, self.kartlar[i].oge.y);
                !ekranlar.iter().any(|e| e.cerceve.ic(4.0, 4.0).icerir(p))
            })
            .collect();
        if disarida.is_empty() {
            return;
        }
        let ana = self.ana_ekran();
        let alan = ana.gorunur.ic(12.0 * ana.olcek, 12.0 * ana.olcek);
        for i in disarida {
            if self.kartlar[i].cizim.is_none() {
                self.kart_cizimini_yenile(i);
            }
            let p = self.ekranda_tut(V::new(self.kartlar[i].oge.x, self.kartlar[i].oge.y));
            let boy = self.kartlar[i].kutu().boyut();
            let yeni = self.bos_yer(p, boy, alan);
            self.kartlar[i].tasi(yeni);
            self.kaydet_oge(i);
            self.kart_cizimini_yenile(i);
        }
    }

    /// `hedef`e en yakın, başka kartlarla çakışmayan raptiye yeri.
    pub fn bos_yer(&self, hedef: V, boyut: Boyut, alan: Dikdortgen) -> V {
        let s = self.ekran_olcegi(hedef);
        let kutu = |p: V| d(p.x as f32 - boyut.w / 2.0, p.y as f32 - boyut.h + 14.0 * s, boyut.w, boyut.h);
        let digerleri: Vec<Dikdortgen> =
            self.kartlar.iter().filter(|k| k.dusus.is_none()).map(|k| k.kutu().ic(-10.0 * s, -10.0 * s)).collect();
        let adim = 26.0 * s as f64;
        let mut adaylar = Vec::with_capacity(65 * 65);
        for i in -32..=32 {
            for j in -32..=32 {
                adaylar.push(V::new(hedef.x + i as f64 * adim, hedef.y + j as f64 * adim));
            }
        }
        adaylar.sort_by(|a, b| {
            let da = (a.x - hedef.x).hypot(a.y - hedef.y);
            let db = (b.x - hedef.x).hypot(b.y - hedef.y);
            da.partial_cmp(&db).unwrap()
        });
        for p in adaylar {
            let k = kutu(p);
            if alan.icerir_kutu(&k) && !digerleri.iter().any(|o| o.kesisir(&k)) {
                return p;
            }
        }
        self.ekranda_tut(hedef)
    }

    fn tahmini_boyut(tur: Tur) -> Boyut {
        match tur {
            Tur::Not => kartlar::NOT_BOYUTU,
            Tur::Foto => b(198.0, 220.0),
            Tur::Dosya => b(172.0, 156.0),
            Tur::Baglanti => b(204.0, 126.0),
            Tur::Raptiye => b(24.0, 24.0),
            Tur::Takvim => cizim::takvim::TAKVIM_BOYUTU,
        }
    }

    fn siradaki_raptiye_rengi(&self) -> i32 {
        // Beyaz (sonuncu) dışındaki renklerden, son kullanılanı tekrarlamadan.
        let n = (mantar::RAPTIYE_RENKLERI.len() - 1) as i32;
        let son = self.kartlar.last().map(|k| k.oge.raptiye_rengi).unwrap_or(-1);
        let mut r = (cizim::zar(0.0, n as f32) as i32).clamp(0, n - 1);
        if r == son {
            r = (r + 1) % n;
        }
        r
    }

    // MARK: - Çizim önbelleği

    fn resim(&mut self, ad: &str) -> Option<Rc<Resim>> {
        if let Some(r) = self.resimler.get(ad) {
            return Some(r.clone());
        }
        // Bellekte 1600 pikselden büyük tutulmaz (kart ekranda en çok birkaç yüz piksel).
        let yol = self.depo.resim_yolu(ad);
        let r = Rc::new(cizim::resim::dosyadan(&yol, 1600)?);
        self.resimler.insert(ad.to_string(), r.clone());
        Some(r)
    }

    /// Çıkartma kenarı eklenmiş resim (kenarı zaten beyazsa olduğu gibi).
    fn cikartma(&mut self, ad: &str) -> Option<Rc<Resim>> {
        if let Some(r) = self.cikartmalar.get(ad) {
            return Some(r.clone());
        }
        let ham = self.resim(ad)?;
        let r = if kartlar::kenari_acik_mi(&ham) { ham } else { Rc::new(kartlar::cikartma_kenari(&ham)) };
        self.cikartmalar.insert(ad.to_string(), r.clone());
        Some(r)
    }

    fn dosya_onizlemesi(&mut self, yol: &str) -> Option<Rc<Resim>> {
        if let Some(r) = self.onizlemeler.get(yol) {
            return r.clone();
        }
        let r = self.ortam.dosya_onizlemesi(Path::new(yol)).map(Rc::new);
        self.onizlemeler.insert(yol.to_string(), r.clone());
        r
    }

    /// Kağıdın ya da fotoğraf alanının büyütmeden önceki boyu (pt).
    pub fn taban_boyutu(&mut self, oge: &PanoOgesi) -> Boyut {
        if let Some((w, h)) = oge.ozel_boyut() {
            return b(w as f32, h as f32);
        }
        match oge.tur {
            Tur::Not => {
                if oge.cizgili {
                    kartlar::CIZGILI_BOYUTU
                } else {
                    kartlar::NOT_BOYUTU
                }
            }
            Tur::Foto => {
                let foto = oge.resim.as_deref().and_then(|a| self.resim(a));
                kartlar::varsayilan_foto_kutusu(foto.as_deref(), oge.stil.unwrap_or(Stil::Polaroid))
            }
            t => Self::tahmini_boyut(t),
        }
    }

    /// Raptiyenin boyu: tek başına raptiyede kendi büyütmesi, kartlarda kartın boyuyla hafifçe büyür.
    pub fn raptiye_tabani(oge: &PanoOgesi) -> f32 {
        if let Some(r) = oge.raptiye_olcek {
            return r as f32;
        }
        if oge.tur == Tur::Raptiye {
            return oge.olcek as f32;
        }
        (0.72 + 0.28 * oge.olcek as f32).clamp(0.8, 1.7)
    }

    /// Buzdolabında kartı tutan mıknatısın tasarımı: kartta seçildiyse o, yoksa karta göre (her kartta başka bir hediyelik).
    pub fn miknatis_turu(oge: &PanoOgesi) -> miknatis::MiknatisTuru {
        if let Some(t) = oge.miknatis.as_deref().and_then(miknatis::MiknatisTuru::koddan) {
            return t;
        }
        let hediyelikler: Vec<_> = miknatis::MiknatisTuru::HEPSI.iter().copied().filter(|t| *t != miknatis::MiknatisTuru::Duz).collect();
        hediyelikler[oge.id_bayti(3) as usize % hediyelikler.len()]
    }

    fn tutucu_resmi(&mut self, oge: &PanoOgesi, s: f32) -> Rc<TutucuResmi> {
        if self.buzdolabi() {
            let tur = Self::miknatis_turu(oge);
            // Yuvarlak mıknatısın rengi seçilir; renkli harfin harfi ve rengi karta göre.
            let renk_no = match tur {
                miknatis::MiknatisTuru::Duz => oge.raptiye_rengi,
                miknatis::MiknatisTuru::Harf => oge.id_bayti(4) as i32,
                _ => 0,
            };
            let anahtar = format!("{}#{}@{}", tur.kod(), renk_no, s);
            if let Some(t) = self.tutucular.get(&anahtar) {
                return t.clone();
            }
            let (resim, golge, boyut) = miknatis::miknatis_ciz(tur, renk_no, s);
            let govde = tur.govde_boyutu();
            let t = Rc::new(TutucuResmi { resim, golge, boyut, yaricap: govde.w.min(govde.h) / 2.0, buzdolabi: true });
            self.tutucular.insert(anahtar, t.clone());
            return t;
        }
        let anahtar = format!("r{}@{}", oge.raptiye_rengi, s);
        if let Some(t) = self.tutucular.get(&anahtar) {
            return t.clone();
        }
        let t = Rc::new(TutucuResmi {
            resim: mantar::raptiye(oge.raptiye_rengi, s, false),
            golge: mantar::tutucu_golgesi(s, false),
            boyut: mantar::RAPTIYE_BOYUTU,
            yaricap: 9.0,
            buzdolabi: false,
        });
        self.tutucular.insert(anahtar, t.clone());
        t
    }

    pub fn takvim_tarihi(&self) -> NaiveDate {
        self.ortam.bugun() + chrono::Duration::days(self.takvim_kaydirma)
    }

    fn takvim_sehri(&self) -> TakvimSehri {
        TakvimSehri::koddan(&self.depo.ayarlar.takvim_sehri).unwrap_or(TakvimSehri::HEPSI[0])
    }

    /// Kartın resmi: içerik, tutturma (ip, kıskaç), büyütme. Büyütülen kart o çözünürlükte yeniden çizilir.
    fn kart_resmi(&mut self, oge: &PanoOgesi, metinsiz: bool, canli: Option<&str>, s: f32) -> cizim::Kart {
        if oge.tur == Tur::Raptiye {
            return kartlar::tek_raptiye();
        }
        let sc = oge.olcek.max(0.2) as f32;
        let olcek = s * sc;
        let k = match oge.tur {
            Tur::Not => {
                let taban = self.taban_boyutu(oge);
                kartlar::not_karti(
                    if metinsiz { None } else { Some(oge.metin.as_str()) },
                    oge.not_rengi,
                    olcek,
                    Some(taban),
                    oge.cizgili,
                    if metinsiz { None } else { oge.liste.as_deref() },
                    if metinsiz { Some(canli.unwrap_or(&oge.metin)) } else { None },
                )
            }
            Tur::Foto => {
                let stil = oge.stil.unwrap_or(Stil::Polaroid);
                let foto = match oge.resim.as_deref() {
                    Some(ad) if stil == Stil::Cikartma => self.cikartma(ad),
                    Some(ad) => self.resim(ad),
                    None => None,
                };
                let kutu = oge.ozel_boyut().map(|(w, h)| b(w as f32, h as f32));
                kartlar::foto_karti(foto.as_deref(), if metinsiz { " " } else { &oge.metin }, stil, kutu, olcek, oge.raptiye_rengi)
            }
            Tur::Dosya => {
                let onizleme = match oge.resim.as_deref() {
                    Some(ad) => self.resim(ad),
                    None => oge.dosya_yolu.clone().and_then(|y| self.dosya_onizlemesi(&y)),
                };
                kartlar::dosya_karti(onizleme.as_deref(), &oge.metin, olcek)
            }
            Tur::Baglanti => {
                // Başlık zaten alan adıysa alt satırda adresin devamı görünsün (apple.com / apple.com/tr).
                let alan_adi = iceri::alan_adi(oge.adres.as_deref());
                let mut alt_satir = alan_adi.clone();
                if oge.metin == alan_adi {
                    if let Some(yol) = oge.adres.as_deref().and_then(iceri::adres_yolu) {
                        if yol.chars().count() > 1 {
                            alt_satir = alan_adi.clone() + yol.strip_suffix('/').unwrap_or(&yol);
                        }
                    }
                }
                kartlar::baglanti_karti(&oge.metin, &alt_satir, olcek)
            }
            Tur::Takvim => {
                let gun = TakvimGunu::new(self.takvim_tarihi(), self.takvim_sehri());
                cizim::takvim::takvim_karti(&gun, olcek)
            }
            Tur::Raptiye => kartlar::tek_raptiye(),
        };
        let k = kartlar::tuttur(k, oge.tutucu, olcek);
        k.olceklendi(sc)
    }

    /// Kartı yeniden çizer (içerik, büyütme ya da ekran değişince).
    pub fn kart_cizimini_yenile(&mut self, i: usize) {
        if i >= self.kartlar.len() {
            return;
        }
        let oge = self.kartlar[i].oge.clone();
        let s = self.ekran_olcegi(self.kartlar[i].pivot);
        let duzenlenen = self.duzenleme.as_ref().filter(|d| d.id == oge.id).map(|d| d.metin.clone());
        let kart = self.kart_resmi(&oge, duzenlenen.is_some(), duzenlenen.as_deref(), s);
        let tutucu = self.tutucu_resmi(&oge, s);
        let (golge, pay) = golgeleri_hazirla(&kart, s);
        let once = self.kartlar[i].sinirlar();
        self.kirlet(once);
        self.kartlar[i].cizimi_ayarla(KartCizimi {
            s,
            kart,
            golge,
            golge_pay: pay,
            tutucu,
            raptiye_taban: Self::raptiye_tabani(&oge),
        });
        if oge.tur == Tur::Takvim {
            self.kartlar[i].takvim_gunu = Some(self.takvim_tarihi());
        }
        self.kart_kirlet(i);
    }

    // MARK: - Not

    /// Yeni not açar ve yazmaya başlatır. `malzeme`: kutudan gelen boy (küçük, kare, çizgili).
    pub fn yeni_not(&mut self, nokta: Option<V>, malzeme: Malzeme) {
        if !self.acik {
            self.istekler.push(Istek::PanoyuAc);
            self.goster(true);
            self.zamanla(if self.depo.ayarlar.donusum { 1.0 } else { 0.3 }, Zamanli::YeniNot { nokta, malzeme });
            return;
        }
        self.duzenlemeyi_bitir();
        let mut oge = PanoOgesi::new(Tur::Not, 0.0, 0.0);
        match malzeme {
            Malzeme::KucukNot => oge.olcek = 0.72,
            Malzeme::Cizgili => oge.cizgili = true,
            _ => {}
        }
        let taban = self.taban_boyutu(&oge);
        let p = match nokta {
            Some(p) => p,
            None => {
                let e = self.farenin_ekrani();
                let v = e.gorunur;
                let s = e.olcek;
                self.bos_yer(
                    V::new(v.mid_x() as f64, (v.mid_y() + 140.0 * s) as f64),
                    taban.carp(oge.olcek as f32 * s),
                    v.ic(20.0 * s, 20.0 * s),
                )
            }
        };
        oge.x = p.x;
        oge.y = p.y;
        self.son_not_rengi = (self.son_not_rengi + 1) % (kartlar::NOT_RENKLERI.len() as i32 - 1);
        oge.not_rengi = if malzeme == Malzeme::KucukNot { 0 } else { self.son_not_rengi };
        oge.aci = if oge.cizgili { rastgele_aci() * 0.5 } else { rastgele_aci() };
        oge.raptiye_rengi = self.siradaki_raptiye_rengi();
        let id = oge.id;
        self.ekle(oge, true);
        self.zamanla(0.35, Zamanli::Duzenle(id));
    }

    // MARK: - Takvim

    /// Panoya yaprak takvim asar (yer verilmezse ana ekranın sağ üstüne yakın boş bir yere).
    pub fn takvim_ekle(&mut self, nokta: Option<V>) {
        if !self.acik {
            self.istekler.push(Istek::PanoyuAc);
            self.goster(true);
            self.zamanla(if self.depo.ayarlar.donusum { 1.0 } else { 0.3 }, Zamanli::TakvimEkle);
            return;
        }
        let e = self.ana_ekran();
        let v = e.gorunur;
        let s = e.olcek;
        let mut oge = PanoOgesi::new(Tur::Takvim, 0.0, 0.0);
        let p = nokta.unwrap_or_else(|| {
            self.bos_yer(
                V::new((v.max_x() - 360.0 * s) as f64, (v.max_y() - 40.0 * s) as f64),
                cizim::takvim::TAKVIM_BOYUTU.carp(s),
                v.ic(20.0 * s, 20.0 * s),
            )
        });
        oge.x = p.x;
        oge.y = p.y;
        oge.aci = rastgele_aci() * 0.5;
        oge.raptiye_rengi = self.siradaki_raptiye_rengi();
        self.ekle(oge, true);
    }

    /// Gün değiştiyse takvimlerin yaprağını koparır (pano açıksa yırtılarak düşer).
    pub fn takvimleri_guncelle(&mut self, animasyonlu: bool) {
        if !self.acik {
            return;
        }
        let tarih = self.takvim_tarihi();
        for i in 0..self.kartlar.len() {
            if self.kartlar[i].oge.tur != Tur::Takvim {
                continue;
            }
            let Some(eski) = self.kartlar[i].takvim_gunu else {
                self.kart_cizimini_yenile(i);
                continue;
            };
            if eski == tarih {
                continue;
            }
            let duzenleniyor = self.duzenleme.as_ref().map(|d| d.id == self.kartlar[i].id()).unwrap_or(false);
            if animasyonlu && !self.kartlar[i].gizli && !duzenleniyor {
                self.yapragi_kopar(i, eski);
            } else {
                self.kart_cizimini_yenile(i);
            }
        }
    }

    /// Eski günün yaprağı üst şeritten yırtılır; önce bir an kalkar, sonra dönerek düşer.
    fn yapragi_kopar(&mut self, i: usize, eski: NaiveDate) {
        let s = self.kartlar[i].s() as f32;
        let sc = self.kartlar[i].oge.olcek as f32;
        let sayfa = cizim::takvim::takvim_sayfasi(&TakvimGunu::new(eski, self.takvim_sehri()), s * sc);
        self.kart_cizimini_yenile(i);
        let alan = cizim::takvim::TAKVIM_SAYFA_ALANI;
        let r = d(alan.x * sc, alan.y * sc, alan.w * sc, alan.h * sc);
        let yon = if self.kartlar[i].oge.id_bayti(5) % 2 == 0 { 1.0 } else { -1.0 };
        self.kartlar[i].yaprak = Some(kart::Yaprak { t: 0.0, sayfa, alan: r, yon });
        self.ses_cal(SesTuru::Yirtilma);
        self.kart_kirlet(i);
    }

    /// Çekim için: takvimin yaprağı koparılır, altından ertesi gün çıkar (pano yeniden açılınca bugüne döner).
    pub fn takvim_yaprak_kopar(&mut self) {
        self.takvim_kaydirma += 1;
        self.takvimleri_guncelle(true);
    }

    // MARK: - İpler

    /// Bir kartın raptiyesinin şu anki yeri ve yarıçapı (px); kart görünmüyorsa ya da raptiyesizse None.
    pub fn raptiye_yeri(&self, id: Uuid) -> Option<(V, f64)> {
        let k = self.kartlar.iter().find(|k| k.id() == id)?;
        if !k.raptiyeli() || k.gizli || k.dusus.is_some() {
            return None;
        }
        Some(k.raptiye_yeri())
    }

    pub fn ip_alani(&self, ip: &IpBaglantisi) -> Option<Dikdortgen> {
        let (a, ra) = self.raptiye_yeri(ip.a)?;
        let (bb, rb) = self.raptiye_yeri(ip.b)?;
        let pay = (ra.max(rb) + 40.0) as f32;
        let x0 = a.x.min(bb.x) as f32 - pay;
        let y0 = a.y.min(bb.y) as f32 - pay - 30.0;
        let x1 = a.x.max(bb.x) as f32 + pay;
        let y1 = a.y.max(bb.y) as f32 + pay;
        Some(d(x0, y0, x1 - x0, y1 - y0))
    }

    fn ipleri_kirlet(&mut self, id: Uuid) {
        let alanlar: Vec<Dikdortgen> = self
            .depo
            .baglantilar
            .iter()
            .filter(|b| b.a == id || b.b == id)
            .filter_map(|b| self.ip_alani(b))
            .collect();
        for a in alanlar {
            self.kirlet(a);
        }
    }

    fn baglanti_kur(&mut self, a: Uuid, b_: Uuid) {
        if a == b_ || self.depo.baglantilar.iter().any(|x| (x.a == a && x.b == b_) || (x.a == b_ && x.b == a)) {
            return;
        }
        let ip = IpBaglantisi { id: Uuid::new_v4(), a, b: b_, renk: self.son_ip_rengi };
        let alan = self.ip_alani(&ip);
        self.depo.baglanti_ekle(ip);
        if let Some(al) = alan {
            self.kirlet(al);
        }
        self.ses_cal(SesTuru::Kalkma);
    }

    pub fn ip_kaldir(&mut self, id: Uuid) {
        if let Some(ip) = self.depo.baglantilar.iter().find(|b| b.id == id).cloned() {
            if let Some(a) = self.ip_alani(&ip) {
                self.kirlet(a);
            }
        }
        self.depo.baglanti_kaldir(id);
        self.ses_cal(SesTuru::Sokme);
    }

    /// Elde ip: kartın raptiyesinden çıkan ip fareyi izler; tıklanan bir sonraki raptiyeye bağlanır.
    pub fn ipi_ele_al(&mut self, id: Uuid) {
        self.ipi_birak();
        self.eldeki_ip = Some(id);
        self.ip_ucu = Some(self.ortam.fare());
        self.ipucu_goster("İpi bağlamak için başka bir raptiyeye tıkla");
        self.gecici_ipi_kirlet();
    }

    pub fn ipi_birak(&mut self) {
        if self.eldeki_ip.is_none() {
            return;
        }
        self.gecici_ipi_kirlet();
        self.eldeki_ip = None;
        self.ip_ucu = None;
    }

    pub fn elde_ip_var(&self) -> bool {
        self.eldeki_ip.is_some()
    }

    /// Fare panonun dışında da gezinirken (elde ip varken) platform çağırır.
    pub fn fare_her_yerde(&mut self, p: V) {
        if self.eldeki_ip.is_some() {
            self.gecici_ipi_kirlet();
            self.ip_ucu = Some(p);
            self.gecici_ipi_kirlet();
        }
    }

    /// Çekilen ya da eldeki ipin başı (raptiye) ve ucu.
    pub fn gecici_ip(&self) -> Option<(V, f64, V)> {
        let kaynak = match &self.etkilesim {
            fare::Etkilesim::IpCekiyor { id } => Some(*id),
            _ => self.eldeki_ip,
        }?;
        let (bas, r) = self.raptiye_yeri(kaynak)?;
        Some((bas, r, self.ip_ucu?))
    }

    fn gecici_ipi_kirlet(&mut self) {
        if let Some((bas, r, uc)) = self.gecici_ip() {
            let pay = (r + 40.0) as f32;
            let x0 = bas.x.min(uc.x) as f32 - pay;
            let y0 = bas.y.min(uc.y) as f32 - pay - 30.0;
            let x1 = bas.x.max(uc.x) as f32 + pay;
            let y1 = bas.y.max(uc.y) as f32 + pay;
            self.kirlet(d(x0, y0, x1 - x0, y1 - y0));
        }
    }

    // MARK: - Malzeme rafı

    fn rafi_goster(&mut self, animasyonlu: bool) {
        let e = self.ana_ekran();
        let s = e.olcek;
        let (resim, boyut, bolgeler) = kartlar::malzeme_rafi(s, self.buzdolabi());
        let v = e.gorunur;
        let alan = d(v.max_x() - boyut.w * s - 10.0 * s, v.y + 6.0 * s, boyut.w * s, boyut.h * s);
        let mut gelis = gecis::Gecis::new(if animasyonlu { 0.0 } else { 1.0 });
        if animasyonlu {
            gelis.git(1.0, 0.35, gecis::Egri::Yavaslayan);
        }
        if let Some(eski) = &self.raf {
            let a = eski.alan;
            self.kirlet(a.ic(0.0, -a.h));
        }
        self.raf = Some(Raf { resim, boyut, bolgeler, s, alan, gelis });
        self.kirlet(alan.ic(-4.0, -alan.h));
    }

    pub fn ipucu_goster(&mut self, yazi: &str) {
        if let Some(a) = self.ipucu_alani() {
            self.kirlet(a);
        }
        self.ipucu = Some((yazi.to_string(), 2.4));
        if let Some(a) = self.ipucu_alani() {
            self.kirlet(a);
        }
    }

    /// İpucu baloncuğunun yeri (rafın üstünde, sağa yaslı).
    pub fn ipucu_alani(&self) -> Option<Dikdortgen> {
        let raf = self.raf.as_ref()?;
        let s = raf.s;
        Some(d(raf.alan.x, raf.alan.max_y() + 2.0 * s, raf.alan.w, 34.0 * s))
    }

    /// Kutudan panoya bırakılan malzeme.
    pub fn malzeme_birak(&mut self, malzeme: Malzeme, nokta: V) -> bool {
        if !self.acik {
            return false;
        }
        match malzeme {
            Malzeme::Raptiye => {
                let mut oge = PanoOgesi::new(Tur::Raptiye, nokta.x, nokta.y);
                oge.raptiye_rengi = self.siradaki_raptiye_rengi();
                self.ekle(oge, true);
            }
            Malzeme::KucukNot | Malzeme::Not | Malzeme::Cizgili => self.yeni_not(Some(nokta), malzeme),
            Malzeme::Polaroid => self.istekler.push(Istek::FotografSec { nokta: Some(nokta) }),
            Malzeme::Ip | Malzeme::Kiskac => {
                let tur = self.depo.ayarlar.tur;
                self.ipucu_goster(malzeme.ipucu(tur));
                return false;
            }
        }
        true
    }

    /// Bir kartın üstüne bırakılan malzeme: raptiye, ip ve kıskaç kartın tutturmasını değiştirir; diğerleri yeni kart açar.
    pub fn malzeme_karta(&mut self, i: usize, malzeme: Malzeme, nokta: V) -> bool {
        let tur = self.kartlar[i].oge.tur;
        match malzeme {
            Malzeme::Raptiye if tur != Tur::Raptiye => self.tutucuyu_degistir(i, Tutucu::Raptiye),
            Malzeme::Ip => {
                // Raptiyenin başına (ya da tek raptiyeye) bırakılan ip: oradan başka bir raptiyeye gerilir. Kartın üstüne: kart iple asılır.
                let (r, yaricap) = self.kartlar[i].raptiye_yeri();
                if tur == Tur::Raptiye
                    || (self.kartlar[i].raptiyeli() && (r.x - nokta.x).hypot(r.y - nokta.y) <= yaricap + 10.0 * self.kartlar[i].s())
                {
                    let id = self.kartlar[i].id();
                    self.ipi_ele_al(id);
                } else {
                    self.tutucuyu_degistir(i, Tutucu::Ip);
                }
            }
            Malzeme::Kiskac if tur != Tur::Raptiye => self.tutucuyu_degistir(i, Tutucu::Kiskac),
            _ => return self.malzeme_birak(malzeme, nokta),
        }
        true
    }

    /// Kutudaki malzemeye tıklandı (sürüklemeden): kutunun yakınında boş bir yere konur.
    pub fn malzeme_tiklandi(&mut self, malzeme: Malzeme) {
        if !self.acik {
            return;
        }
        let e = self.ana_ekran();
        let (v, s) = (e.gorunur, e.olcek);
        let yakin = V::new((v.max_x() - 330.0 * s) as f64, (v.y + 360.0 * s) as f64);
        match malzeme {
            Malzeme::Raptiye => {
                let p = self.bos_yer(yakin, b(30.0 * s, 30.0 * s), v.ic(30.0 * s, 30.0 * s));
                self.malzeme_birak(Malzeme::Raptiye, p);
            }
            Malzeme::KucukNot | Malzeme::Not | Malzeme::Cizgili => {
                let mut ornek = PanoOgesi::new(Tur::Not, 0.0, 0.0);
                ornek.cizgili = malzeme == Malzeme::Cizgili;
                ornek.olcek = if malzeme == Malzeme::KucukNot { 0.72 } else { 1.0 };
                let bt = self.taban_boyutu(&ornek).carp(ornek.olcek as f32 * s);
                let p = self.bos_yer(yakin, bt, v.ic(20.0 * s, 20.0 * s));
                self.yeni_not(Some(p), malzeme);
            }
            Malzeme::Polaroid => self.istekler.push(Istek::FotografSec { nokta: None }),
            Malzeme::Ip | Malzeme::Kiskac => {
                let tur = self.depo.ayarlar.tur;
                self.ipucu_goster(malzeme.ipucu(tur));
            }
        }
    }

    // MARK: - Tutturma ve boyut

    pub fn tutucuyu_degistir(&mut self, i: usize, tutucu: Tutucu) {
        if self.kartlar[i].oge.tur == Tur::Raptiye || self.kartlar[i].oge.tutucu == tutucu {
            return;
        }
        self.kartlar[i].oge.tutucu = tutucu;
        self.kaydet_oge(i);
        self.kart_cizimini_yenile(i);
        let ses = self.tutturma_sesi(&self.kartlar[i]);
        let ses = self.kartlar[i].tutucu_degisti(ses);
        self.ses_cal(ses);
        self.kart_kirlet(i);
    }

    pub fn boyutu_ayarla(&mut self, i: usize, olcek: f64) {
        self.kartlar[i].oge.olcek = olcek;
        self.kaydet_oge(i);
        self.kart_cizimini_yenile(i);
    }

    // MARK: - Çekim

    /// Çekim için örnek pano: notlar, bir bağlantı ve fotoğraflar (kişisel hiçbir şey kameraya girmez).
    pub fn ornek_pano_kur(&mut self) {
        if !self.acik {
            self.istekler.push(Istek::PanoyuAc);
            self.goster(true);
            self.zamanla(if self.depo.ayarlar.donusum { 1.1 } else { 0.3 }, Zamanli::OrnekPano);
            return;
        }
        let e = self.ana_ekran();
        let v = e.gorunur;
        let nokta = |fx: f32, fy: f32| (v.x + v.w * fx, v.y + v.h * fy);
        let mut ogeler = Vec::new();
        let notlar: [(&str, i32, f32, f32, f64); 4] = [
            ("Abacus videosu 🎬\nCuma 14:00", 0, 0.16, 0.86, -0.06),
            ("Süt, yumurta,\nbir de kar küreği ❄️", 1, 0.31, 0.9, 0.05),
            ("Masaüstünü halının altına süpür 🧹", 2, 0.21, 0.5, 0.04),
            ("Fikirler:\n• mantar pano ✓\n• kardan adam ✓\n• canlı duvar ✓", 3, 0.47, 0.82, -0.04),
        ];
        for (metin, renk_no, fx, fy, aci) in notlar {
            let (x, y) = nokta(fx, fy);
            let mut o = PanoOgesi::new(Tur::Not, x as f64, y as f64);
            o.metin = metin.into();
            o.not_rengi = renk_no;
            o.aci = aci;
            ogeler.push(o);
        }
        let foto_adi = self.depo.resim_yaz(&kartlar::ornek_foto(), true);
        let (x, y) = nokta(0.62, 0.62);
        let mut foto = PanoOgesi::new(Tur::Foto, x as f64, y as f64);
        foto.metin = "İstanbul 🌇".into();
        foto.resim = foto_adi.clone();
        foto.aci = 0.06;
        ogeler.push(foto);
        let (x, y) = nokta(0.4, 0.45);
        let mut bag = PanoOgesi::new(Tur::Baglanti, x as f64, y as f64);
        bag.adres = Some("https://abacus.ai".into());
        bag.metin = "Abacus AI ile 4 uygulama yaptım".into();
        bag.aci = -0.05;
        ogeler.push(bag);
        let (x, y) = nokta(0.76, 0.84);
        let mut yaka = PanoOgesi::new(Tur::Foto, x as f64, y as f64);
        yaka.metin = "Raptiye Ekibi".into();
        yaka.resim = self.depo.resim_yaz(&kartlar::ornek_foto(), true);
        yaka.stil = Some(Stil::YakaKarti);
        yaka.tutucu = Tutucu::Ip;
        ogeler.push(yaka);
        let (x, y) = nokta(0.58, 0.36);
        let mut yaprak = PanoOgesi::new(Tur::Not, x as f64, y as f64);
        yaprak.cizgili = true;
        yaprak.tutucu = Tutucu::Kiskac;
        yaprak.metin = "Çekim listesi:\n– kar yağsın\n– halıyı süpür\n– panoya iğnele\n– duvar canlansın".into();
        yaprak.aci = 0.02;
        ogeler.push(yaprak);
        let (x, y) = nokta(0.3, 0.66);
        let mut cikartma = PanoOgesi::new(Tur::Foto, x as f64, y as f64);
        cikartma.resim = self.depo.resim_yaz(&kartlar::ornek_cikartma(), false);
        cikartma.stil = Some(Stil::Cikartma);
        cikartma.tutucu = Tutucu::Yok;
        cikartma.aci = -0.12;
        ogeler.push(cikartma);
        for (fx, fy) in [(0.09, 0.34), (0.115, 0.3), (0.86, 0.5)] {
            let (x, y) = nokta(fx, fy);
            ogeler.push(PanoOgesi::new(Tur::Raptiye, x as f64, y as f64));
        }
        let n = mantar::RAPTIYE_RENKLERI.len() as i32 - 1;
        for (i, mut o) in ogeler.into_iter().enumerate() {
            o.ornek = true;
            o.raptiye_rengi = i as i32 % n;
            self.zamanla(i as f64 * 0.18, Zamanli::Ekle(Box::new(o)));
        }
    }
}

fn n32(x: f64, y: f64) -> cizim::Nokta {
    cizim::n(x as f32, y as f32)
}

/// Kartın gölgeleri: kalkma 0 ve 1 için önceden bulanıklaştırılmış maskeler.
/// Şeffaf kartta (çıkartma, nesne) resmin şeklinden; diğerlerinde kağıdın dikdörtgeninden.
fn golgeleri_hazirla(k: &cizim::Kart, s: f32) -> ([Resim; 2], f32) {
    let (w, h) = (k.resim.width() as usize, k.resim.height() as usize);
    let (r0, r1) = if k.seffaf { (2.0, 10.0) } else { (2.5, 11.5) };
    let sigma = |r: f32| r / 2.0 * s;
    let pay = (sigma(r1) * 3.0).ceil() + 2.0;
    let p = pay as usize;
    let (gw, gh) = (w + 2 * p, h + 2 * p);
    let mut taban = vec![0u8; gw * gh];
    if k.seffaf {
        for (i, px) in k.resim.pixels().iter().enumerate() {
            let (x, y) = (i % w, i / w);
            taban[(y + p) * gw + x + p] = px.alpha();
        }
    } else {
        // İçerik kutusu (pt, y yukarı) → resim pikseli (yukarıdan).
        let ic = k.icerik_kutusu();
        let olcek_x = w as f32 / k.boyut.w.max(0.001);
        let olcek_y = h as f32 / k.boyut.h.max(0.001);
        let x0 = (ic.x * olcek_x).round().max(0.0) as usize;
        let x1 = ((ic.max_x() * olcek_x).round() as usize).min(w);
        let y0 = ((k.boyut.h - ic.max_y()) * olcek_y).round().max(0.0) as usize;
        let y1 = (((k.boyut.h - ic.y) * olcek_y).round() as usize).min(h);
        for y in y0..y1 {
            for x in x0..x1 {
                taban[(y + p) * gw + x + p] = 255;
            }
        }
    }
    let mut sonuc = Vec::with_capacity(2);
    for r in [r0, r1] {
        let mut a = taban.clone();
        cizim::resim::alfa_bulaniklastir(&mut a, gw, gh, sigma(r));
        sonuc.push(cizim::resim::alfadan_renkli(&a, gw as u32, gh as u32, 0x000000, 1.0));
    }
    let ikinci = sonuc.pop().unwrap();
    let birinci = sonuc.pop().unwrap();
    ([birinci, ikinci], pay)
}
