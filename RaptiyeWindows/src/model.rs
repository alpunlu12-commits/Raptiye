//! Panodakiler ve ayarlar (Mac'teki PanoOgesi.swift). Kayıt: `%APPDATA%\Raptiye\` altında pano.json, ipler.json,
//! ayarlar.json ve Resimler\ klasörü. Test için `RAPTIYE_KLASOR` ortam değişkeni başka bir klasör gösterebilir.
//!
//! Koordinatlar: pano uzayı = ekran pikseli, **y yukarı** (y_pano = −y_ekran). Böylece Mac'teki (y yukarı)
//! fizik ve çizim kodu aynen taşınır. Kartların kendi ölçüleri (en, boy) nokta (pt) cinsindendir;
//! ekranda `pt × ekran ölçeği (DPI/96)` piksel yer kaplar.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tur {
    Not,
    Foto,
    Dosya,
    Baglanti,
    Raptiye,
    Takvim,
}

/// Kartın panoya nasıl tutturulduğu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum Tutucu {
    /// Raptiyeyle (buzdolabında mıknatısla).
    #[default]
    Raptiye,
    /// Raptiyeden sarkan bir iple: sarkaç gibi sallanır.
    Ip,
    /// Raptiyeye asılı bir kıskaçla.
    Kiskac,
    /// Raptiyesiz, panoya yapışık (çıkartma gibi).
    Yok,
}

/// Fotoğrafın görünümü.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Stil {
    Polaroid,
    Baski,
    Kenarsiz,
    YakaKarti,
    Cikartma,
    Nesne,
}

impl Stil {
    pub const HEPSI: [Stil; 6] = [Stil::Polaroid, Stil::Baski, Stil::Kenarsiz, Stil::YakaKarti, Stil::Cikartma, Stil::Nesne];
    pub fn ad(self) -> &'static str {
        match self {
            Stil::Polaroid => "Polaroid",
            Stil::Baski => "Baskı",
            Stil::Kenarsiz => "Kenarsız",
            Stil::YakaKarti => "Yaka Kartı",
            Stil::Cikartma => "Çıkartma",
            Stil::Nesne => "Nesne (kesik resim)",
        }
    }
    /// Alt ile en-boy oranı değiştirilebilir mi (fotoğraf kırpılır)?
    pub fn oran_degisir(self) -> bool {
        matches!(self, Stil::Polaroid | Stil::Baski | Stil::Kenarsiz)
    }
}

fn bir() -> f64 {
    1.0
}
fn yeni_id() -> Uuid {
    Uuid::new_v4()
}

/// Panoya iğnelenmiş tek bir şey: not, fotoğraf, dosya, bağlantı, tek başına bir raptiye ya da yaprak takvim.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanoOgesi {
    #[serde(default = "yeni_id")]
    pub id: Uuid,
    pub tur: Tur,
    /// Raptiyenin yeri (pano uzayı: ekran pikseli, y yukarı).
    pub x: f64,
    pub y: f64,
    /// Kartın raptiyeden sarkarken durduğu açı (radyan, y yukarı uzayda saat yönünün tersine).
    #[serde(default)]
    pub aci: f64,
    #[serde(default)]
    pub raptiye_rengi: i32,
    #[serde(default)]
    pub not_rengi: i32,
    /// Notun yazısı, fotoğrafın başlığı, dosyanın adı ya da bağlantının başlığı.
    #[serde(default)]
    pub metin: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adres: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dosya_yolu: Option<String>,
    /// Raptiye'nin kendi klasöründeki resim (fotoğrafın kopyası ya da dosyanın önizlemesi).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resim: Option<String>,
    /// Çekim için eklenen örnek kart.
    #[serde(default)]
    pub ornek: bool,
    /// Büyütme (1 = normal).
    #[serde(default = "bir")]
    pub olcek: f64,
    /// Kağıdın ya da fotoğraf alanının kendi en ve boyu (pt, büyütmeden önce).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boy: Option<f64>,
    #[serde(default)]
    pub tutucu: Tutucu,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stil: Option<Stil>,
    /// Not: yapışkan not yerine çizgili defter yaprağı.
    #[serde(default)]
    pub cizgili: bool,
    /// Raptiyenin boyu (yoksa kartın boyuna göre).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raptiye_olcek: Option<f64>,
    /// Yapılacaklar listesi: her satırın durumu (-1 başlık, 0 yapılacak, 1 yapıldı). Yoksa düz not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub liste: Option<Vec<i32>>,
    /// Buzdolabında kartı tutan mıknatısın tasarımı (MiknatisTuru adı). Yoksa karta göre seçilir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub miknatis: Option<String>,
}

impl PanoOgesi {
    pub fn new(tur: Tur, x: f64, y: f64) -> Self {
        PanoOgesi {
            id: Uuid::new_v4(),
            tur,
            x,
            y,
            aci: 0.0,
            raptiye_rengi: 0,
            not_rengi: 0,
            metin: String::new(),
            adres: None,
            dosya_yolu: None,
            resim: None,
            ornek: false,
            olcek: 1.0,
            en: None,
            boy: None,
            tutucu: Tutucu::Raptiye,
            stil: None,
            cizgili: false,
            raptiye_olcek: None,
            liste: None,
            miknatis: None,
        }
    }
    /// Kağıdın ya da fotoğraf alanının özel boyu (Alt ile değiştirildiyse).
    pub fn ozel_boyut(&self) -> Option<(f64, f64)> {
        Some((self.en?, self.boy?))
    }
    /// Swift'teki `id.uuid.N` baytı (kartlara göre sabit seçimler için).
    pub fn id_bayti(&self, i: usize) -> u8 {
        self.id.as_bytes()[i.min(15)]
    }
}

/// İki raptiye arasına gerilmiş ip (dedektif panosu gibi). Uçlar kartların kimlikleri.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IpBaglantisi {
    #[serde(default = "yeni_id")]
    pub id: Uuid,
    pub a: Uuid,
    pub b: Uuid,
    #[serde(default)]
    pub renk: i32,
}

pub const IP_RENKLERI: [(&str, u32); 5] =
    [("Kırmızı", 0xD32F2F), ("Kendir", 0xD8C49A), ("Beyaz", 0xF4F1EA), ("Siyah", 0x2B2B2B), ("Mavi", 0x1E5BB8)];

/// Panonun türü: mantar pano (raptiyeler) ya da buzdolabı kapağı (mıknatıslar).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum PanoTuru {
    #[default]
    Mantar,
    Buzdolabi,
}

impl PanoTuru {
    pub fn ad(self) -> &'static str {
        match self {
            PanoTuru::Mantar => "Mantar pano",
            PanoTuru::Buzdolabi => "Buzdolabı",
        }
    }
    pub fn ton_adi(self, ton: MantarTonu) -> &'static str {
        match self {
            PanoTuru::Mantar => ton.ad(),
            PanoTuru::Buzdolabi => ["Beyaz", "Krem", "Nane"][ton.no()],
        }
    }
    pub fn tutucu(self) -> &'static str {
        match self {
            PanoTuru::Mantar => "Raptiye",
            PanoTuru::Buzdolabi => "Mıknatıs",
        }
    }
}

/// Sağ alttaki malzeme kutusundan sürüklenebilenler.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Malzeme {
    Raptiye,
    KucukNot,
    Not,
    Cizgili,
    Polaroid,
    Ip,
    Kiskac,
}

impl Malzeme {
    pub fn ipucu(self, tur: PanoTuru) -> &'static str {
        match self {
            Malzeme::Raptiye => {
                if tur == PanoTuru::Buzdolabi {
                    "Mıknatıs: panoya ya da bir kartın üstüne sürükle"
                } else {
                    "Raptiye: panoya ya da bir kartın üstüne sürükle"
                }
            }
            Malzeme::KucukNot => "Küçük not: panoya sürükle ya da tıkla",
            Malzeme::Not => "Not: panoya sürükle ya da tıkla",
            Malzeme::Cizgili => "Çizgili yaprak: panoya sürükle ya da tıkla",
            Malzeme::Polaroid => "Polaroid: tıkla ya da sürükle, fotoğrafı seç",
            Malzeme::Ip => "İp: bir kartın üstüne sürükle, kart iple asılsın",
            Malzeme::Kiskac => "Kıskaç: bir kartın üstüne sürükle",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum MantarDokusu {
    Ince,
    #[default]
    Iri,
}

impl MantarDokusu {
    pub fn ad(self) -> &'static str {
        match self {
            MantarDokusu::Ince => "İnce taneli",
            MantarDokusu::Iri => "İri taneli",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum MantarTonu {
    Acik,
    #[default]
    Dogal,
    Koyu,
}

impl MantarTonu {
    pub const HEPSI: [MantarTonu; 3] = [MantarTonu::Acik, MantarTonu::Dogal, MantarTonu::Koyu];
    pub fn ad(self) -> &'static str {
        match self {
            MantarTonu::Acik => "Açık",
            MantarTonu::Dogal => "Doğal",
            MantarTonu::Koyu => "Koyu",
        }
    }
    pub fn no(self) -> usize {
        match self {
            MantarTonu::Acik => 0,
            MantarTonu::Dogal => 1,
            MantarTonu::Koyu => 2,
        }
    }
}

fn dogru() -> bool {
    true
}
fn istanbul() -> String {
    "istanbul".into()
}

/// Ayarlar (Mac'teki RaptiyeAyarlari).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ayarlar {
    #[serde(default)]
    pub tur: PanoTuru,
    #[serde(default)]
    pub ton: MantarTonu,
    #[serde(default = "dogru")]
    pub cerceve: bool,
    /// Açılırken masaüstünün mantara dönüşme animasyonu.
    #[serde(default = "dogru")]
    pub donusum: bool,
    /// Masaüstünden sürüklenen dosyalar da panoya iğnelenir.
    #[serde(default = "dogru")]
    pub masaustune_ignele: bool,
    #[serde(default = "dogru")]
    pub ses: bool,
    #[serde(default)]
    pub doku: MantarDokusu,
    /// Yaprak takvimdeki güneş saatleri için şehir (TakvimSehri adı).
    #[serde(default = "istanbul")]
    pub takvim_sehri: String,
    /// Sağ altta raptiye, not kağıtları, ip ve kıskaç kutusu.
    #[serde(default = "dogru")]
    pub malzeme_kutusu: bool,
    /// İlk açılışta takvim bir kez kendiliğinden asılır.
    #[serde(default)]
    pub takvim_eklendi: bool,
    /// Pano, Raptiye açılınca hemen açılsın.
    #[serde(default = "dogru")]
    pub acilista_goster: bool,
    /// Mantar, duvar kağıdı katmanı yerine gerçek duvar kağıdı olarak uygulansın (eski/uyumsuz Windows'lar için).
    #[serde(default)]
    pub duvar_kagidi_yontemi: bool,
}

impl Default for Ayarlar {
    fn default() -> Self {
        serde_json::from_str("{}").expect("varsayılan ayarlar")
    }
}

/// Panodakileri ve ayarları klasörde tutar. Dizideki sıra, kartların üst üste binme sırasıdır (sondaki en üstte).
pub struct PanoDeposu {
    pub klasor: PathBuf,
    pub resim_klasoru: PathBuf,
    /// Tarayıcı gibi yerlerden sürüklenen dosya içeriklerinin kopyaları.
    pub gelen_klasoru: PathBuf,
    pub ogeler: Vec<PanoOgesi>,
    pub baglantilar: Vec<IpBaglantisi>,
    pub ayarlar: Ayarlar,
    /// Kaydedilmemiş değişiklik var (uygulama kısa aralıklarla kaydeder).
    pub kirli: bool,
}

pub fn veri_klasoru() -> PathBuf {
    if let Ok(t) = std::env::var("RAPTIYE_KLASOR") {
        return PathBuf::from(t);
    }
    #[cfg(windows)]
    {
        if let Ok(a) = std::env::var("APPDATA") {
            return Path::new(&a).join("Raptiye");
        }
    }
    let ev = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    Path::new(&ev).join(".raptiye-onizleme")
}

impl PanoDeposu {
    pub fn ac(klasor: PathBuf) -> PanoDeposu {
        let resim_klasoru = klasor.join("Resimler");
        let gelen_klasoru = klasor.join("Gelen");
        for k in [&klasor, &resim_klasoru, &gelen_klasoru] {
            let _ = std::fs::create_dir_all(k);
        }
        let mut depo = PanoDeposu {
            klasor,
            resim_klasoru,
            gelen_klasoru,
            ogeler: Vec::new(),
            baglantilar: Vec::new(),
            ayarlar: Ayarlar::default(),
            kirli: false,
        };
        if let Ok(v) = std::fs::read(depo.klasor.join("ayarlar.json")) {
            if let Ok(a) = serde_json::from_slice(&v) {
                depo.ayarlar = a;
            }
        }
        if let Ok(v) = std::fs::read(depo.klasor.join("ipler.json")) {
            if let Ok(i) = serde_json::from_slice(&v) {
                depo.baglantilar = i;
            }
        }
        let dosya = depo.klasor.join("pano.json");
        if let Ok(v) = std::fs::read(&dosya) {
            match serde_json::from_slice::<Vec<PanoOgesi>>(&v) {
                Ok(o) => depo.ogeler = o,
                Err(_) => {
                    // Okunamayan dosyanın üstüne yazılmasın: kenara al.
                    let zaman = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    let _ = std::fs::rename(&dosya, depo.klasor.join(format!("pano-okunamayan-{zaman}.json")));
                }
            }
        }
        depo
    }

    pub fn oge(&self, id: Uuid) -> Option<&PanoOgesi> {
        self.ogeler.iter().find(|o| o.id == id)
    }

    pub fn ekle(&mut self, oge: PanoOgesi) {
        self.ogeler.push(oge);
        self.kirli = true;
    }

    pub fn guncelle(&mut self, oge: &PanoOgesi) {
        if let Some(o) = self.ogeler.iter_mut().find(|o| o.id == oge.id) {
            *o = oge.clone();
            self.kirli = true;
        }
    }

    /// Kartı kaldırır. Raptiye'nin kendi klasöründeki kopyaları da siler; kullanıcının dosyalarına dokunmaz.
    pub fn kaldir(&mut self, id: Uuid) -> Option<PanoOgesi> {
        let i = self.ogeler.iter().position(|o| o.id == id)?;
        let oge = self.ogeler.remove(i);
        // Raptiyesi sökülen kartın ipleri de çözülür.
        self.baglantilar.retain(|b| b.a != id && b.b != id);
        if let Some(ad) = &oge.resim {
            if !self.ogeler.iter().any(|o| o.resim.as_deref() == Some(ad)) {
                self.resmi_sil(ad);
            }
        }
        if let Some(yol) = &oge.dosya_yolu {
            let p = Path::new(yol);
            if p.starts_with(&self.gelen_klasoru) {
                if let Some(ust) = p.parent() {
                    if ust != self.gelen_klasoru.as_path() {
                        let _ = std::fs::remove_dir_all(ust);
                    }
                }
            }
        }
        self.kirli = true;
        Some(oge)
    }

    pub fn en_uste(&mut self, id: Uuid) {
        if let Some(i) = self.ogeler.iter().position(|o| o.id == id) {
            if i != self.ogeler.len() - 1 {
                let o = self.ogeler.remove(i);
                self.ogeler.push(o);
                self.kirli = true;
            }
        }
    }

    pub fn baglanti_ekle(&mut self, ip: IpBaglantisi) {
        self.baglantilar.push(ip);
        self.kirli = true;
    }
    pub fn baglanti_guncelle(&mut self, ip: &IpBaglantisi) {
        if let Some(b) = self.baglantilar.iter_mut().find(|b| b.id == ip.id) {
            *b = ip.clone();
            self.kirli = true;
        }
    }
    pub fn baglanti_kaldir(&mut self, id: Uuid) {
        self.baglantilar.retain(|b| b.id != id);
        self.kirli = true;
    }

    /// Hemen diske yazar (atomik: önce geçici dosya, sonra yeniden adlandırma).
    pub fn kaydet(&mut self) {
        self.kirli = false;
        let yaz = |ad: &str, veri: Vec<u8>| {
            let gecici = self.klasor.join(format!("{ad}.yaziliyor"));
            if std::fs::write(&gecici, veri).is_ok() {
                let _ = std::fs::rename(&gecici, self.klasor.join(ad));
            }
        };
        if let Ok(v) = serde_json::to_vec_pretty(&self.ogeler) {
            yaz("pano.json", v);
        }
        if let Ok(v) = serde_json::to_vec_pretty(&self.baglantilar) {
            yaz("ipler.json", v);
        }
        if let Ok(v) = serde_json::to_vec_pretty(&self.ayarlar) {
            yaz("ayarlar.json", v);
        }
    }

    // MARK: - Resimler

    /// Resmi Raptiye'nin klasörüne yazar (JPEG ya da şeffaflık için PNG); adını döndürür.
    pub fn resim_yaz(&self, r: &crate::cizim::Resim, jpeg: bool) -> Option<String> {
        let ad = format!("{}{}", Uuid::new_v4().to_string().to_uppercase(), if jpeg { ".jpg" } else { ".png" });
        let veri = if jpeg { crate::cizim::resim::jpeg_veri(r, 86) } else { crate::cizim::resim::png_veri(r) };
        if veri.is_empty() {
            return None;
        }
        std::fs::write(self.resim_klasoru.join(&ad), veri).ok()?;
        Some(ad)
    }

    pub fn resim_oku(&self, ad: &str) -> Option<crate::cizim::Resim> {
        if ad.contains('/') || ad.contains('\\') {
            return None;
        }
        crate::cizim::resim::dosyadan(&self.resim_klasoru.join(ad), 0)
    }

    pub fn resim_yolu(&self, ad: &str) -> PathBuf {
        self.resim_klasoru.join(ad)
    }

    pub fn resmi_sil(&self, ad: &str) {
        if ad.is_empty() || ad.contains('/') || ad.contains('\\') {
            return;
        }
        let _ = std::fs::remove_file(self.resim_klasoru.join(ad));
    }
}
