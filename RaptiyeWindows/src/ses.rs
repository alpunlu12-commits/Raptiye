//! Sesler.swift'in karşılığı: raptiye sesleri koddan sentezlenir (hazır ses dosyası yok): gürültü, filtreler
//! ve sönümlü titreşimler. Her sesin birkaç çeşidi üretilir; art arda iğnelerken hep aynısı duyulmaz.
//!
//! Platformdan bağımsızdır: burada yalnızca WAV baytları üretilir, çalma Windows katmanındadır.
//! Sentez Mac sürümüyle örnek örnek aynıdır (aynı sözde rastgele üreteç, aynı filtre ve zarf hesapları).
//!
//! Ses düzeyi Mac'te WAV'a gömülmez, çalarken uygulanır (`NSSound.volume = düzey × rastgele(0.85...1.0)`).
//! Bu yüzden [`wav`] Mac'teki baytların aynısını, [`wav_duzeyli`] ise türün düzeyi örneklere gömülmüş hâlini verir
//! (ses başına düzey ayarı olmayan basit Windows çalma arayüzleri için). Çalış başına rastgele pay
//! [`SesSecici::duzey_carpani`] ile alınır.

use std::f64::consts::PI;

/// Örnekleme hızı (Hz). WAV: 16 bit PCM, tek kanal.
pub const ORNEKLEME: f64 = 44_100.0;

/// Her ses türünün çeşit sayısı (Mac'te `1...5`).
pub const VARYANT_SAYISI: usize = 5;

/// Mac'teki `RaptiyeSesleri.Tur`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SesTuru {
    Batma,
    Sokme,
    Miknatis,
    MiknatisCekme,
    Yapisma,
    Kalkma,
    Isaret,
    Yirtilma,
}

impl SesTuru {
    pub const HEPSI: [SesTuru; 8] = [
        SesTuru::Batma,
        SesTuru::Sokme,
        SesTuru::Miknatis,
        SesTuru::MiknatisCekme,
        SesTuru::Yapisma,
        SesTuru::Kalkma,
        SesTuru::Isaret,
        SesTuru::Yirtilma,
    ];
}

/// Her türün varsayılan ses düzeyi (Mac'te `RaptiyeSesleri.duzey`, `NSSound.volume` olarak uygulanır).
pub fn ses_duzeyi(tur: SesTuru) -> f32 {
    match tur {
        SesTuru::Batma => 0.55,
        SesTuru::Sokme => 0.45,
        SesTuru::Miknatis => 0.5,
        SesTuru::MiknatisCekme => 0.35,
        SesTuru::Yapisma => 0.4,
        SesTuru::Kalkma => 0.22,
        SesTuru::Isaret => 0.3,
        SesTuru::Yirtilma => 0.5,
    }
}

/// Çeşidin tohumu: Mac'te `UInt64(n) &* 7919`, n = 1...5 (burada `varyant` = n - 1).
pub fn tohum(varyant: usize) -> u64 {
    (varyant as u64 + 1).wrapping_mul(7919)
}

/// Mac'teki `RaptiyeSesleri.uret`: türün verilen tohumla sentezlenmiş ham örnekleri (ölçeklenmemiş).
pub fn uret(tur: SesTuru, tohum: u64) -> Vec<f64> {
    match tur {
        SesTuru::Batma => ses_sentezi::batma(tohum),
        SesTuru::Sokme => ses_sentezi::sokme(tohum),
        SesTuru::Miknatis => ses_sentezi::miknatis(tohum),
        SesTuru::MiknatisCekme => ses_sentezi::miknatis_cekme(tohum),
        SesTuru::Yapisma => ses_sentezi::yapisma(tohum),
        SesTuru::Kalkma => ses_sentezi::kalkma(tohum),
        SesTuru::Isaret => ses_sentezi::isaret(tohum),
        SesTuru::Yirtilma => ses_sentezi::yirtilma(tohum),
    }
}

/// Çeşidin ham örnekleri. `varyant` 0..VARYANT_SAYISI (Mac'teki n = varyant + 1).
pub fn ornekler(tur: SesTuru, varyant: usize) -> Vec<f64> {
    uret(tur, tohum(varyant))
}

/// Çeşidin tam RIFF WAV dosyası (44.1 kHz, 16 bit, tek kanal); Mac'te `NSSound(data:)`a verilen baytların aynısı.
/// Ses düzeyi gömülü değildir.
pub fn wav(tur: SesTuru, varyant: usize) -> Vec<u8> {
    ses_sentezi::wav(&ornekler(tur, varyant), ses_sentezi::TEPE)
}

/// [`wav`] ile aynı, ama türün düzeyi ([`ses_duzeyi`]) örneklere gömülü: Mac'te bu baytları
/// `volume = ses_duzeyi(tur)` ile çalmanın karşılığı.
pub fn wav_duzeyli(tur: SesTuru, varyant: usize) -> Vec<u8> {
    ses_sentezi::wav_kazancli(&ornekler(tur, varyant), ses_sentezi::TEPE, ses_duzeyi(tur) as f64)
}

/// Mac'teki `RaptiyeSesleri.cal`ın seçimi: her çalışta türün çeşitlerinden biri eşit olasılıkla rastgele seçilir
/// (`randomElement()`; art arda aynı çeşit gelebilir, Mac'te tekrar engellenmez) ve düzey her çalışta
/// `0.85...1.0` arası rastgele bir payla çarpılır.
#[derive(Clone, Debug)]
pub struct SesSecici {
    durum: u64,
}

impl Default for SesSecici {
    fn default() -> Self {
        Self::new()
    }
}

impl SesSecici {
    /// Süreçe özgü rastgele tohumla.
    pub fn new() -> Self {
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        let an = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        h.write_u128(an);
        Self::tohumla(h.finish())
    }

    /// Belirli tohumla (testler için tekrarlanabilir).
    pub fn tohumla(tohum: u64) -> Self {
        SesSecici { durum: tohum }
    }

    /// SplitMix64.
    fn sonraki(&mut self) -> u64 {
        self.durum = self.durum.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.durum;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Bu çalışta kullanılacak çeşit (0..VARYANT_SAYISI), eşit olasılıklı.
    pub fn sec(&mut self, tur: SesTuru) -> usize {
        let _ = tur; // Mac'te her türün kendi çeşit listesi var ama seçim türden bağımsız.
        (((self.sonraki() >> 32) * VARYANT_SAYISI as u64) >> 32) as usize
    }

    /// Bu çalışın rastgele düzey payı, 0.85...1.0 (Mac: `Float.random(in: 0.85...1.0)`).
    /// [`wav`] baytlarıyla çalarken düzey `ses_duzeyi(tur) * pay`, [`wav_duzeyli`] baytlarıyla yalnızca `pay`.
    pub fn duzey_carpani(&mut self) -> f32 {
        let birim = (self.sonraki() >> 11) as f64 / ((1u64 << 53) - 1) as f64; // 0...1
        (0.85 + 0.15 * birim) as f32
    }
}

/// Mac'teki `SesSentezi`: gürültü, filtreler, titreşimler ve WAV kodlayıcı.
pub mod ses_sentezi {
    use super::{ORNEKLEME, PI};

    /// WAV'da tepe değeri (tam ölçeğe göre).
    pub const TEPE: f64 = 0.85;
    /// `titresim`in varsayılan atak süresi.
    const ATAK: f64 = 0.0007;

    /// Tekrarlanabilir beyaz gürültü (-1...1).
    #[derive(Clone, Copy, Debug)]
    pub struct Gurultu {
        durum: u64,
    }

    impl Gurultu {
        pub fn new(tohum: u64) -> Self {
            Gurultu { durum: tohum.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1) }
        }

        pub fn sonraki(&mut self) -> f64 {
            self.durum = self.durum.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.durum as i64) >> 11) as f64 / (1u64 << 52) as f64
        }

        pub fn aralik(&mut self, a: f64, b: f64) -> f64 {
            a + (b - a) * (self.sonraki() * 0.5 + 0.5)
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum FiltreTuru {
        Alcak,
        Yuksek,
        Bant,
    }

    /// İkinci dereceden filtre (RBJ): alçak, yüksek ve bant geçiren.
    #[derive(Clone, Copy, Debug)]
    pub struct Filtre {
        pub tur: FiltreTuru,
        pub q: f64,
        b0: f64,
        b1: f64,
        b2: f64,
        a1: f64,
        a2: f64,
        x1: f64,
        x2: f64,
        y1: f64,
        y2: f64,
    }

    impl Filtre {
        /// Varsayılan q = 0.707.
        pub fn new(tur: FiltreTuru, frekans: f64) -> Self {
            Self::q_ile(tur, frekans, 0.707)
        }

        pub fn q_ile(tur: FiltreTuru, frekans: f64, q: f64) -> Self {
            let mut f = Filtre { tur, q, b0: 0.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0 };
            f.ayarla(frekans);
            f
        }

        pub fn ayarla(&mut self, frekans: f64) {
            let w = 2.0 * PI * frekans.min(ORNEKLEME * 0.45) / ORNEKLEME;
            let alfa = w.sin() / (2.0 * self.q);
            let cw = w.cos();
            let a0 = 1.0 + alfa;
            match self.tur {
                FiltreTuru::Alcak => {
                    self.b0 = (1.0 - cw) / 2.0;
                    self.b1 = 1.0 - cw;
                    self.b2 = (1.0 - cw) / 2.0;
                }
                FiltreTuru::Yuksek => {
                    self.b0 = (1.0 + cw) / 2.0;
                    self.b1 = -(1.0 + cw);
                    self.b2 = (1.0 + cw) / 2.0;
                }
                FiltreTuru::Bant => {
                    self.b0 = alfa;
                    self.b1 = 0.0;
                    self.b2 = -alfa;
                }
            }
            self.b0 /= a0;
            self.b1 /= a0;
            self.b2 /= a0;
            self.a1 = -2.0 * cw / a0;
            self.a2 = (1.0 - alfa) / a0;
        }

        pub fn isle(&mut self, x: f64) -> f64 {
            let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
            self.x2 = self.x1;
            self.x1 = x;
            self.y2 = self.y1;
            self.y1 = y;
            y
        }
    }

    use FiltreTuru::{Alcak, Bant, Yuksek};

    fn tampon(saniye: f64) -> Vec<f64> {
        vec![0.0; (saniye * ORNEKLEME) as usize]
    }

    /// `t0` anında başlayan, `tau` ile sönen sinüs (yumuşak başlangıçlı).
    fn titresim(t: &mut [f64], t0: f64, frekans: f64, tau: f64, genlik: f64, atak: f64) {
        let bas = (t0 * ORNEKLEME) as usize;
        if bas >= t.len() {
            return;
        }
        let faz = (bas % 97) as f64 * 0.37;
        for i in bas..t.len() {
            let s = (i - bas) as f64 / ORNEKLEME;
            let zarf = (-s / tau).exp() * (1.0 - (-s / atak).exp());
            if zarf < 0.0005 && s > tau {
                break;
            }
            t[i] += genlik * zarf * (2.0 * PI * frekans * s + faz).sin();
        }
    }

    /// `t0` anında süzülmüş gürültü patlaması.
    fn patlama(t: &mut [f64], t0: f64, tau: f64, genlik: f64, filtre: Filtre, gurultu: &mut Gurultu) {
        let mut f = filtre;
        let bas = (t0 * ORNEKLEME) as usize;
        if bas >= t.len() {
            return;
        }
        for i in bas..t.len() {
            let s = (i - bas) as f64 / ORNEKLEME;
            let zarf = (-s / tau).exp() * (1.0 - (-s / 0.00015).exp());
            if zarf < 0.0003 && s > tau {
                break;
            }
            t[i] += genlik * zarf * f.isle(gurultu.sonraki());
        }
    }

    /// İğnenin mantara kayarken çıkardığı sürtünme: bant geçiren gürültü, frekansı kayabilir.
    #[allow(clippy::too_many_arguments)]
    fn surtunme(t: &mut [f64], t0: f64, sure: f64, genlik: f64, bas_frekans: f64, son_frekans: f64, q: f64,
                gurultu: &mut Gurultu) {
        let mut f = Filtre::q_ile(Bant, bas_frekans, q);
        let bas = (t0 * ORNEKLEME) as usize;
        let son = t.len().min(((t0 + sure) * ORNEKLEME) as usize);
        if bas >= son {
            return;
        }
        let mut titreme = 1.0;
        for i in bas..son {
            let u = (i - bas) as f64 / (son - bas) as f64;
            if i % 32 == 0 {
                f.ayarla(bas_frekans + (son_frekans - bas_frekans) * u);
            }
            if i % 90 == 0 {
                titreme = gurultu.aralik(0.55, 1.0);
            }
            let zarf = (u * 5.0).min(1.0) * ((1.0 - u) * 8.0).min(1.0) * titreme;
            t[i] += genlik * zarf * f.isle(gurultu.sonraki());
        }
    }

    /// Raptiye batar: önce iğne kâğıdı delip mantara kayar, sonra plastik baş kâğıda oturur ("tok").
    pub fn batma(tohum: u64) -> Vec<f64> {
        let mut g = Gurultu::new(tohum);
        let mut t = tampon(0.16);
        // Kâğıdın delindiği an
        patlama(&mut t, 0.002, 0.0006, 0.16, Filtre::new(Yuksek, 3200.0), &mut g);
        // İğne mantara kayıyor
        let kayma = g.aralik(0.018, 0.03);
        surtunme(&mut t, 0.003, kayma, 0.11, 2100.0, 1500.0, 0.9, &mut g);
        // Baş oturur: çarpma tıkı, plastik başın tınısı, mantar ve duvarın boğuk gövdesi
        let t0 = 0.003 + kayma;
        patlama(&mut t, t0, 0.0005, 0.5, Filtre::new(Yuksek, 1500.0), &mut g);
        let bas = g.aralik(2300.0, 3000.0);
        titresim(&mut t, t0, bas, 0.0035, 0.18, ATAK);
        titresim(&mut t, t0, bas * 1.62, 0.002, 0.07, ATAK);
        let fr = g.aralik(150.0, 185.0);
        titresim(&mut t, t0, fr, 0.0095, 0.3, 0.0009);
        let fr = g.aralik(390.0, 460.0);
        titresim(&mut t, t0, fr, 0.0065, 0.2, ATAK);
        patlama(&mut t, t0, 0.012, 0.55, Filtre::new(Alcak, 1200.0), &mut g);
        t
    }

    /// Raptiye sökülür: yükselen kısa bir sürtünme, iğne çıkınca hafif bir "pıt".
    pub fn sokme(tohum: u64) -> Vec<f64> {
        let mut g = Gurultu::new(tohum);
        let mut t = tampon(0.16);
        let sure = g.aralik(0.055, 0.075);
        surtunme(&mut t, 0.004, sure, 0.2, 1400.0, 3800.0, 2.4, &mut g);
        let t0 = 0.004 + sure;
        patlama(&mut t, t0, 0.0004, 0.32, Filtre::new(Yuksek, 2000.0), &mut g);
        let fr = g.aralik(900.0, 1100.0);
        titresim(&mut t, t0, fr, 0.007, 0.2, ATAK);
        let fr = g.aralik(200.0, 240.0);
        titresim(&mut t, t0, fr, 0.01, 0.15, ATAK);
        t
    }

    /// Mıknatıs buzdolabı kapağına yapışır: sert plastik "klak" ve kapağın boğuk "güm"ü.
    pub fn miknatis(tohum: u64) -> Vec<f64> {
        let mut g = Gurultu::new(tohum);
        let mut t = tampon(0.14);
        let t0 = 0.003;
        patlama(&mut t, t0, 0.00035, 0.7, Filtre::new(Yuksek, 1000.0), &mut g);
        let fr = g.aralik(1800.0, 2100.0);
        titresim(&mut t, t0, fr, 0.005, 0.3, ATAK);
        let fr = g.aralik(3200.0, 3700.0);
        titresim(&mut t, t0, fr, 0.003, 0.18, ATAK);
        let fr = g.aralik(95.0, 120.0);
        titresim(&mut t, t0, fr, 0.02, 0.25, 0.001);
        let fr = g.aralik(240.0, 280.0);
        titresim(&mut t, t0, fr, 0.018, 0.15, ATAK);
        t
    }

    /// Mıknatıs çekilir: kapaktan ayrılırken küçük, boğuk bir tık.
    pub fn miknatis_cekme(tohum: u64) -> Vec<f64> {
        let mut g = Gurultu::new(tohum);
        let mut t = tampon(0.08);
        patlama(&mut t, 0.002, 0.0006, 0.25, Filtre::new(Yuksek, 800.0), &mut g);
        let fr = g.aralik(130.0, 150.0);
        titresim(&mut t, 0.002, fr, 0.015, 0.2, ATAK);
        t
    }

    /// Çıkartma bastırılır: yumuşak bir "pat" ve hafif yapışkan çıtırtı.
    pub fn yapisma(tohum: u64) -> Vec<f64> {
        let mut g = Gurultu::new(tohum);
        let mut t = tampon(0.12);
        patlama(&mut t, 0.002, 0.018, 0.5, Filtre::new(Alcak, 700.0), &mut g);
        for _ in 0..6 {
            let an = g.aralik(0.004, 0.045);
            patlama(&mut t, an, 0.0003, 0.05, Filtre::new(Yuksek, 3000.0), &mut g);
        }
        t
    }

    /// Kalemle kutucuk işaretlenir: kısa, kuru bir "çıt" ve kağıtta kalem sürtünmesi.
    pub fn isaret(tohum: u64) -> Vec<f64> {
        let mut g = Gurultu::new(tohum);
        let mut t = tampon(0.09);
        surtunme(&mut t, 0.002, 0.035, 0.12, 2600.0, 3600.0, 1.2, &mut g);
        patlama(&mut t, 0.036, 0.0005, 0.28, Filtre::new(Yuksek, 2200.0), &mut g);
        let fr = g.aralik(700.0, 900.0);
        titresim(&mut t, 0.036, fr, 0.006, 0.08, ATAK);
        t
    }

    /// Takvim yaprağı koparılır: art arda kâğıt lifi çıtırtıları ve gazete kâğıdı hışırtısı ("cırt").
    pub fn yirtilma(tohum: u64) -> Vec<f64> {
        let mut g = Gurultu::new(tohum);
        let mut t = tampon(0.34);
        let sure = g.aralik(0.2, 0.26);
        surtunme(&mut t, 0.005, sure, 0.16, 1800.0, 3400.0, 0.8, &mut g);
        let mut an = 0.006;
        while an < 0.006 + sure {
            let u = (an - 0.006) / sure;
            let guc = 0.12 + 0.5 * (PI * u).sin();
            // Swift'teki argüman sırası: tau, genlik, filtre frekansı.
            let tau = g.aralik(0.0002, 0.0006);
            let genlik = guc * g.aralik(0.4, 1.0);
            let filtre = Filtre::new(Yuksek, g.aralik(1500.0, 3500.0));
            patlama(&mut t, an, tau, genlik, filtre, &mut g);
            an += g.aralik(0.0015, 0.007);
        }
        // Son kopuş
        patlama(&mut t, 0.006 + sure, 0.0012, 0.55, Filtre::q_ile(Bant, 2600.0, 0.9), &mut g);
        t
    }

    /// Kart panodan kalkarken kağıdın hafif hışırtısı.
    pub fn kalkma(tohum: u64) -> Vec<f64> {
        let mut g = Gurultu::new(tohum);
        let mut t = tampon(0.1);
        surtunme(&mut t, 0.002, 0.075, 0.07, 3200.0, 4200.0, 0.7, &mut g);
        t
    }

    /// Örnekleri tepe değeri `tepe` olacak şekilde ölçekler, sonunu yumuşatır ve 16 bit WAV yapar.
    pub fn wav(ornekler: &[f64], tepe: f64) -> Vec<u8> {
        wav_kazancli(ornekler, tepe, 1.0)
    }

    /// [`wav`] ile aynı; ayrıca örnekler nicemlemeden önce `kazanc` ile çarpılır (1.0 → Mac'teki baytların aynısı).
    pub fn wav_kazancli(ornekler: &[f64], tepe: f64, kazanc: f64) -> Vec<u8> {
        let mut o = ornekler.to_vec();
        let en_buyuk = o.iter().map(|x| x.abs()).fold(None, |m: Option<f64>, x| Some(m.map_or(x, |m| m.max(x)))).unwrap_or(1.0);
        let carpan = if en_buyuk > 0.0 { tepe / en_buyuk } else { 1.0 };
        let sonum = o.len().min((0.006 * ORNEKLEME) as usize);
        let n = o.len();
        for (i, x) in o.iter_mut().enumerate() {
            *x *= carpan;
            let kalan = n - i;
            if kalan < sonum {
                *x *= kalan as f64 / sonum as f64;
            }
        }
        let baytlar = (n * 2) as u32;
        let mut veri = Vec::with_capacity(44 + n * 2);
        veri.extend_from_slice(b"RIFF");
        veri.extend_from_slice(&(36 + baytlar).to_le_bytes());
        veri.extend_from_slice(b"WAVE");
        veri.extend_from_slice(b"fmt ");
        veri.extend_from_slice(&16u32.to_le_bytes());
        veri.extend_from_slice(&1u16.to_le_bytes()); // PCM
        veri.extend_from_slice(&1u16.to_le_bytes()); // tek kanal
        veri.extend_from_slice(&(ORNEKLEME as u32).to_le_bytes());
        veri.extend_from_slice(&(ORNEKLEME as u32 * 2).to_le_bytes());
        veri.extend_from_slice(&2u16.to_le_bytes());
        veri.extend_from_slice(&16u16.to_le_bytes());
        veri.extend_from_slice(b"data");
        veri.extend_from_slice(&baytlar.to_le_bytes());
        for x in o {
            let x = x * kazanc;
            veri.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes());
        }
        veri
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn wav_basligi_ve_boyu() {
        for tur in SesTuru::HEPSI {
            for v in 0..VARYANT_SAYISI {
                let w = wav(tur, v);
                assert_eq!(&w[0..4], b"RIFF");
                assert_eq!(&w[8..16], b"WAVEfmt ");
                assert_eq!(u32::from_le_bytes(w[24..28].try_into().unwrap()), 44_100);
                let veri = u32::from_le_bytes(w[40..44].try_into().unwrap()) as usize;
                assert_eq!(w.len(), 44 + veri);
                assert_eq!(veri, ornekler(tur, v).len() * 2);
                // Tepe 0.85 × 32767 ≈ 27851.
                let tepe = w[44..].chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs()).max().unwrap();
                assert!((27_800..=27_852).contains(&tepe), "{tur:?} {v}: tepe {tepe}");
            }
        }
    }

    #[test]
    fn duzeyli_daha_kisik() {
        let a = wav(SesTuru::Kalkma, 0);
        let b = wav_duzeyli(SesTuru::Kalkma, 0);
        assert_eq!(a.len(), b.len());
        let tepe = |w: &[u8]| w[44..].chunks(2).map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs()).max().unwrap();
        let oran = tepe(&b) as f32 / tepe(&a) as f32;
        assert!((oran - 0.22).abs() < 0.001, "{oran}");
    }

    #[test]
    fn secici_araligi() {
        let mut s = SesSecici::tohumla(42);
        let mut sayac = [0usize; VARYANT_SAYISI];
        for _ in 0..5000 {
            sayac[s.sec(SesTuru::Batma)] += 1;
            let p = s.duzey_carpani();
            assert!((0.85..=1.0).contains(&p));
        }
        assert!(sayac.iter().all(|&n| n > 800), "{sayac:?}");
    }
}
