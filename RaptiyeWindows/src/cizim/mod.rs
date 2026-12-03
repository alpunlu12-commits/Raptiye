//! Raptiye'nin bütün çizimleri: Mac sürümündeki MantarCizici, KartCizici, Miknatislar ve Takvim çizimlerinin karşılığı.
//! Hazır görsel kullanılmaz, hepsi koddan üretilir.

pub mod baglam;
pub mod kartlar;
pub mod mantar;
pub mod miknatis;
pub mod resim;
pub mod takvim;
pub mod temel;
pub mod yazi;

pub use baglam::{gradyan, sigdir, Baglam, Donusum, Gradyan, GradyanSecenek, Yol, GRADYAN_UZAT, GRADYAN_UZATMA};
pub use resim::Resim;
pub use temel::*;
pub use tiny_skia::{BlendMode, Color, FilterQuality, LineCap, LineJoin};
pub use yazi::{font, sistem_fontu, dar_sistem_fontu, sigan, yaz, yaz_stil, yazi_olcusu, metin_yolu, tek_satir_genisligi, satir_yaz, Agirlik, Font, Hizalama, YaziStili};

/// Not yazılarının mürekkebi.
pub const MUREKKEP: u32 = 0x1F2A44;
/// Notların el yazısı fontu (Mac'te Noteworthy-Bold).
pub const NOT_FONTU: &str = "Noteworthy-Bold";

/// Çizilmiş bir kart (MantarCizici.Kart): resmi, boyutu ve raptiyenin kart üzerindeki yeri (sol alt köşeden, y yukarı).
#[derive(Clone)]
pub struct Kart {
    pub resim: Resim,
    pub boyut: Boyut,
    pub raptiye: Nokta,
    /// Asıl kartın (kağıt, fotoğraf) resim içindeki yeri; ip ya da kıskaç eklenince resim yukarı uzar.
    pub icerik: Option<Dikdortgen>,
    /// Raptiye (ya da mıknatıs) çizilsin mi? Yapışık kartlarda çizilmez.
    pub raptiyeli: bool,
    /// Kartın şekli şeffaf (çıkartma, nesne, tek raptiye): gölge resmin kendisinden alınır.
    pub seffaf: bool,
    /// Yapılacaklar listesinin kutucukları: hangi satır, kart üzerinde nerede.
    pub kutucuklar: Vec<(usize, Dikdortgen)>,
}

impl Kart {
    pub fn new(resim: Resim, boyut: Boyut, raptiye: Nokta) -> Kart {
        Kart { resim, boyut, raptiye, icerik: None, raptiyeli: true, seffaf: false, kutucuklar: Vec::new() }
    }
    pub fn icerik_kutusu(&self) -> Dikdortgen {
        self.icerik.unwrap_or(Dikdortgen::boyuttan(self.boyut))
    }
    /// Aynı resim, `s` kat büyük gösterilecek (resim zaten `s` kat çözünürlükte çizilmiş olmalı).
    pub fn olceklendi(mut self, s: f32) -> Kart {
        let ic = self.icerik_kutusu();
        self.boyut = self.boyut.carp(s);
        self.raptiye = n(self.raptiye.x * s, self.raptiye.y * s);
        self.icerik = Some(d(ic.x * s, ic.y * s, ic.w * s, ic.h * s));
        self.kutucuklar = self.kutucuklar.iter().map(|(i, r)| (*i, d(r.x * s, r.y * s, r.w * s, r.h * s))).collect();
        self
    }
}

/// Kağıtlara hafif doku vermek için bir kez üretilen gren (MantarCizici.kagitGreni: 512×512, bulanıklık 0.6).
pub fn kagit_greni() -> &'static Resim {
    static GREN: std::sync::OnceLock<Resim> = std::sync::OnceLock::new();
    GREN.get_or_init(|| resim::gurultu(512, 512, 0.6, 1.1, 7))
}

/// MantarCizici.greniUygula: grenı `alan`a "overlay" karışımıyla, `alfa` saydamlığında serer.
pub fn greni_uygula(c: &mut Baglam, alan: Dikdortgen, alfa: f32) {
    c.save_gstate();
    c.set_blend_mode(BlendMode::Overlay);
    c.set_alpha(alfa);
    c.draw_image(kagit_greni(), alan);
    c.restore_gstate();
}
