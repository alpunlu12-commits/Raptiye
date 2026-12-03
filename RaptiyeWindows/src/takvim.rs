//! Yaprak takvimin verisi (Mac'teki Takvim.swift'in TakvimSehri ve TakvimGunu kısmı): Türkçe gün ve ay
//! adları, Hicrî tarih (Ümmü'l-Kurâ), resmî tatiller, özel günler, şehre göre güneş doğuşu/batışı ve günün sözü.
//! Platformdan bağımsızdır; çizimi `cizim::takvim`'dedir.

use chrono::{Datelike, Local, NaiveDate, Offset, TimeZone};

/// Güneş doğuşu ve batışı hesaplanırken kullanılan şehir.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TakvimSehri {
    #[default]
    Istanbul,
    Ankara,
    Izmir,
    Bursa,
    Antalya,
    Adana,
    Konya,
    Trabzon,
    Diyarbakir,
    Erzurum,
}

impl TakvimSehri {
    /// Bütün şehirler, ayarlardaki sırayla (Swift'te `allCases`).
    pub const HEPSI: [TakvimSehri; 10] = [
        TakvimSehri::Istanbul,
        TakvimSehri::Ankara,
        TakvimSehri::Izmir,
        TakvimSehri::Bursa,
        TakvimSehri::Antalya,
        TakvimSehri::Adana,
        TakvimSehri::Konya,
        TakvimSehri::Trabzon,
        TakvimSehri::Diyarbakir,
        TakvimSehri::Erzurum,
    ];

    /// Ayarlarda saklanan ad (Swift'teki rawValue: "istanbul", "diyarbakir"...).
    pub fn kod(self) -> &'static str {
        match self {
            TakvimSehri::Istanbul => "istanbul",
            TakvimSehri::Ankara => "ankara",
            TakvimSehri::Izmir => "izmir",
            TakvimSehri::Bursa => "bursa",
            TakvimSehri::Antalya => "antalya",
            TakvimSehri::Adana => "adana",
            TakvimSehri::Konya => "konya",
            TakvimSehri::Trabzon => "trabzon",
            TakvimSehri::Diyarbakir => "diyarbakir",
            TakvimSehri::Erzurum => "erzurum",
        }
    }

    /// `TakvimSehri(rawValue:)`: bilinmeyen kodda `None` (Mac sürümü o zaman İstanbul'u seçer: `unwrap_or_default()`).
    pub fn koddan(kod: &str) -> Option<TakvimSehri> {
        Self::HEPSI.into_iter().find(|s| s.kod() == kod)
    }

    pub fn ad(self) -> &'static str {
        match self {
            TakvimSehri::Istanbul => "İstanbul",
            TakvimSehri::Ankara => "Ankara",
            TakvimSehri::Izmir => "İzmir",
            TakvimSehri::Bursa => "Bursa",
            TakvimSehri::Antalya => "Antalya",
            TakvimSehri::Adana => "Adana",
            TakvimSehri::Konya => "Konya",
            TakvimSehri::Trabzon => "Trabzon",
            TakvimSehri::Diyarbakir => "Diyarbakır",
            TakvimSehri::Erzurum => "Erzurum",
        }
    }

    /// Enlem ve boylam (derece).
    pub fn konum(self) -> (f64, f64) {
        match self {
            TakvimSehri::Istanbul => (41.008, 28.978),
            TakvimSehri::Ankara => (39.933, 32.860),
            TakvimSehri::Izmir => (38.423, 27.143),
            TakvimSehri::Bursa => (40.188, 29.061),
            TakvimSehri::Antalya => (36.897, 30.713),
            TakvimSehri::Adana => (37.000, 35.321),
            TakvimSehri::Konya => (37.871, 32.485),
            TakvimSehri::Trabzon => (41.003, 39.717),
            TakvimSehri::Diyarbakir => (37.914, 40.230),
            TakvimSehri::Erzurum => (39.904, 41.267),
        }
    }
}

/// Gün doğumu ve batımı, yerel saatle "07.12" biçiminde.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GunesSaatleri {
    pub dogus: String,
    pub batis: String,
}

/// Yaprak takvimin bir günü: tarih, Hicri tarih, tatil, günün sözü, güneş saatleri.
#[derive(Clone, Debug, PartialEq)]
pub struct TakvimGunu {
    pub gun: i32,
    pub ay: i32,
    pub yil: i32,
    pub ay_adi: &'static str,
    pub hafta_gunu: &'static str,
    /// Pazar ya da resmî tatil: gün kırmızı basılır.
    pub kirmizi: bool,
    /// Resmî tatil ya da anma/kutlama günü.
    pub ozel_gun: Option<String>,
    pub hicri: String,
    pub yilin_gunu: i32,
    pub kalan_gun: i32,
    pub soz: &'static str,
    pub gunes: Option<GunesSaatleri>,
    pub sehir: &'static str,
}

const AYLAR: [&str; 12] = ["OCAK", "ŞUBAT", "MART", "NİSAN", "MAYIS", "HAZİRAN", "TEMMUZ", "AĞUSTOS", "EYLÜL", "EKİM", "KASIM", "ARALIK"];
const GUNLER: [&str; 7] = ["PAZAR", "PAZARTESİ", "SALI", "ÇARŞAMBA", "PERŞEMBE", "CUMA", "CUMARTESİ"];
const HICRI_AYLAR: [&str; 12] = [
    "Muharrem", "Safer", "Rebiülevvel", "Rebiülahir", "Cemaziyelevvel", "Cemaziyelahir",
    "Recep", "Şaban", "Ramazan", "Şevval", "Zilkade", "Zilhicce",
];

impl TakvimGunu {
    /// `TakvimGunu(tarih, sehir:)`: güneş saatleri bilgisayarın saat dilimine göre (Swift'te `TimeZone.current`,
    /// o günün öğlesindeki UTC farkı; Türkiye 2016'dan beri bütün yıl UTC+3).
    pub fn new(tarih: NaiveDate, sehir: TakvimSehri) -> TakvimGunu {
        Self::utc_farkiyla(tarih, sehir, yerel_utc_farki(tarih))
    }

    /// Saat dilimi farkı (saniye) verilerek: testler ve önizlemeler bilgisayarın saat diliminden bağımsız olsun diye.
    pub fn utc_farkiyla(tarih: NaiveDate, sehir: TakvimSehri, utc_farki_sn: i32) -> TakvimGunu {
        let gun = tarih.day() as i32;
        let ay = tarih.month() as i32;
        let yil = tarih.year();
        let ay_adi = AYLAR[((ay - 1 + 12) % 12) as usize];
        let hafta_no = tarih.weekday().num_days_from_sunday() as i32;
        let hafta_gunu = GUNLER[hafta_no as usize];
        let yilin_gunu = tarih.ordinal() as i32;
        let yil_gun_sayisi = if tarih.leap_year() { 366 } else { 365 };
        let kalan_gun = yil_gun_sayisi - yilin_gunu;

        let (h_yil, h_ay, h_gun) = hicri_tarih(tarih);
        let hicri = format!("Hicrî {} {} {}", h_gun, HICRI_AYLAR[((h_ay - 1 + 12) % 12) as usize], h_yil);
        let yarin = tarih.succ_opt().unwrap_or(tarih);
        let (_, hy_ay, hy_gun) = hicri_tarih(yarin);

        let tatil = resmi_tatil(gun, ay, h_gun, h_ay);
        let kirmizi = hafta_no == 0 || tatil.is_some();
        let ozel_gun = tatil.or_else(|| ozel(gun, ay, hafta_no, h_gun, h_ay, hy_gun, hy_ay));
        let soz = SOZLER[((yil * 367 + yilin_gunu).rem_euclid(SOZLER.len() as i32)) as usize];
        TakvimGunu {
            gun,
            ay,
            yil,
            ay_adi,
            hafta_gunu,
            kirmizi,
            ozel_gun,
            hicri,
            yilin_gunu,
            kalan_gun,
            soz,
            gunes: gunes_saatleri(yilin_gunu, sehir, utc_farki_sn),
            sehir: sehir.ad(),
        }
    }
}

/// Bilgisayarın saat diliminin o günkü UTC farkı (saniye), günün öğlesinde (Mac'te takvim "şimdi"yle çizilir).
fn yerel_utc_farki(tarih: NaiveDate) -> i32 {
    let ogle = tarih.and_hms_opt(12, 0, 0).unwrap_or_default();
    match Local.from_local_datetime(&ogle).earliest() {
        Some(t) => t.offset().fix().local_minus_utc(),
        None => Local::now().offset().fix().local_minus_utc(),
    }
}

fn resmi_tatil(gun: i32, ay: i32, hicri_gun: i32, hicri_ay: i32) -> Option<String> {
    let sabit = match (ay, gun) {
        (1, 1) => Some("Yılbaşı"),
        (4, 23) => Some("Ulusal Egemenlik ve Çocuk Bayramı"),
        (5, 1) => Some("Emek ve Dayanışma Günü"),
        (5, 19) => Some("Atatürk'ü Anma, Gençlik ve Spor Bayramı"),
        (7, 15) => Some("Demokrasi ve Millî Birlik Günü"),
        (8, 30) => Some("Zafer Bayramı"),
        (10, 29) => Some("Cumhuriyet Bayramı"),
        _ => None,
    };
    if let Some(s) = sabit {
        return Some(s.to_string());
    }
    if hicri_ay == 10 && (1..=3).contains(&hicri_gun) {
        return Some(format!("Ramazan Bayramı {hicri_gun}. gün"));
    }
    if hicri_ay == 12 && (10..=13).contains(&hicri_gun) {
        return Some(format!("Kurban Bayramı {}. gün", hicri_gun - 9));
    }
    None
}

fn ozel(gun: i32, ay: i32, hafta_no: i32, hicri_gun: i32, hicri_ay: i32, yarin_hicri_gun: i32, yarin_hicri_ay: i32) -> Option<String> {
    let s = match (ay, gun) {
        (3, 8) => Some("Dünya Kadınlar Günü"),
        (3, 18) => Some("Çanakkale Zaferi"),
        (11, 10) => Some("Atatürk'ü Anma Günü"),
        (11, 24) => Some("Öğretmenler Günü"),
        (10, 28) => Some("Cumhuriyet Bayramı arifesi"),
        _ => None,
    };
    let s = s.or_else(|| {
        if ay == 5 && hafta_no == 0 && (8..=14).contains(&gun) {
            Some("Anneler Günü")
        } else if ay == 6 && hafta_no == 0 && (15..=21).contains(&gun) {
            Some("Babalar Günü")
        } else if yarin_hicri_ay == 10 && yarin_hicri_gun == 1 {
            Some("Ramazan Bayramı arifesi")
        } else if hicri_ay == 12 && hicri_gun == 9 {
            Some("Kurban Bayramı arifesi")
        } else if hicri_ay == 9 && hicri_gun == 1 {
            Some("Ramazan'ın ilk günü")
        } else {
            None
        }
    });
    s.map(str::to_string)
}

/// Gün doğumu ve batımı (NOAA'nın yaklaşık formülü, birkaç dakika hassasiyetle). `n`: yılın günü.
/// İşlem sırası Swift'tekiyle aynıdır (kayan nokta sonuçları birebir tutsun).
fn gunes_saatleri(n: i32, sehir: TakvimSehri, utc_farki_sn: i32) -> Option<GunesSaatleri> {
    use std::f64::consts::PI;
    let (enlem, boylam) = sehir.konum();
    let g = 2.0 * PI / 365.0 * (n - 1) as f64;
    let zaman_denklemi =
        229.18 * (0.000075 + 0.001868 * g.cos() - 0.032077 * g.sin() - 0.014615 * (2.0 * g).cos() - 0.040849 * (2.0 * g).sin());
    let egim = 0.006918 - 0.399912 * g.cos() + 0.070257 * g.sin() - 0.006758 * (2.0 * g).cos() + 0.000907 * (2.0 * g).sin()
        - 0.002697 * (3.0 * g).cos()
        + 0.00148 * (3.0 * g).sin();
    let e = enlem * PI / 180.0;
    let x = (90.833 * PI / 180.0).cos() / (e.cos() * egim.cos()) - e.tan() * egim.tan();
    if x.abs() > 1.0 {
        return None;
    }
    let saat_acisi = x.acos() * 180.0 / PI;
    let fark = utc_farki_sn as f64 / 60.0;
    let yaz = |dakika_utc: f64| -> String {
        let d = (dakika_utc + fark).round() as i64;
        let gun_dakika = d.rem_euclid(1440);
        format!("{:02}.{:02}", gun_dakika / 60, gun_dakika % 60)
    };
    Some(GunesSaatleri {
        dogus: yaz(720.0 - 4.0 * (boylam + saat_acisi) - zaman_denklemi),
        batis: yaz(720.0 - 4.0 * (boylam - saat_acisi) - zaman_denklemi),
    })
}

// MARK: - Hicrî tarih

/// 1970-01-01'den bu yana gün.
fn epoch_gunu(t: NaiveDate) -> i64 {
    t.num_days_from_ce() as i64 - 719_163
}

/// Ümmü'l-Kurâ tablosunun ilk yılı (1 Muharrem 1441 = 2019-08-31).
const HICRI_TABLO_ILK_YIL: i32 = 1441;
/// 1 Muharrem 1441'in 1970-01-01'den bu yana günü.
const HICRI_TABLO_BASLANGIC: i64 = 18_139;
/// Hicrî 1441–1499 yıllarının ay uzunlukları: k. bit (0'dan) 1 ise (k+1). ay 30, değilse 29 gün.
/// Tablo 2019-08-31 ile 2076-11-27 arasını (Gregoryen 2020–2075'in tamamı) kapsar.
///
/// Mac'teki `Calendar(identifier: .islamicUmmAlQura)` ile üretildi: Gregoryen 2019-08-01'den 2077-06-01'e kadar her gün için
/// `dateComponents([.year, .month, .day])` alınıp ayın 1. günleri yazdırıldı, ardışık ay başlarının farkı ay uzunluğudur.
/// (1 Muharrem 1500 = 2076-11-28 = 39048. gün; tablo toplamıyla tutar.)
const HICRI_AY_UZUNLUKLARI: [u16; 59] = [
    0x5B5, 0x5AA, 0xD55, 0xA9A, 0x92E, 0x26E, 0x55D, 0xADA, 0x6D4, 0x6A5, 0xB27, 0xA4D, 0x4AD, 0x56D, 0xB5A, 0x754, 0xF49, 0xE92,
    0xD26, 0xA56, 0x356, 0x6B5, 0xBAA, 0xB92, 0xB25, 0x68B, 0xA9B, 0x55A, 0xADA, 0x5B4, 0xDA9, 0xB52, 0xA9A, 0x536, 0x276, 0x575,
    0xAF2, 0x6D4, 0x6A9, 0x555, 0x2AD, 0x4BD, 0x9BA, 0x574, 0xB69, 0xB52, 0xA95, 0x52D, 0xA5D, 0x4DA, 0xAD9, 0x6B2, 0xE95, 0xE2A,
    0xC96, 0x92E, 0xAAD, 0x56A, 0xD65,
];

fn hicri_ay_uzunlugu(maske: u16, ay0: u32) -> i64 {
    if maske >> ay0 & 1 == 1 {
        30
    } else {
        29
    }
}

/// Gregoryen tarihin Hicrî karşılığı (yıl, ay 1–12, gün): tablo aralığında Ümmü'l-Kurâ (Mac'le birebir),
/// dışında aritmetik (tabular, "islamic-civil") takvim.
pub fn hicri_tarih(tarih: NaiveDate) -> (i32, i32, i32) {
    let gun = epoch_gunu(tarih);
    if gun >= HICRI_TABLO_BASLANGIC {
        let mut bas = HICRI_TABLO_BASLANGIC;
        for (i, &maske) in HICRI_AY_UZUNLUKLARI.iter().enumerate() {
            let yil_boyu: i64 = (0..12).map(|a| hicri_ay_uzunlugu(maske, a)).sum();
            if gun < bas + yil_boyu {
                for a in 0..12 {
                    let l = hicri_ay_uzunlugu(maske, a);
                    if gun < bas + l {
                        return (HICRI_TABLO_ILK_YIL + i as i32, a as i32 + 1, (gun - bas) as i32 + 1);
                    }
                    bas += l;
                }
            }
            bas += yil_boyu;
        }
    }
    hicri_aritmetik(gun)
}

/// Aritmetik Hicrî takvim (ICU'nun "islamic-civil"i: başlangıç 16 Temmuz 622 Cuma, 30 yılda 11 artık yıl).
fn hicri_aritmetik(epoch_gunu: i64) -> (i32, i32, i32) {
    let yil_basi = |y: i64| (y - 1) * 354 + (3 + 11 * y).div_euclid(30);
    let ay_basi = |y: i64, a0: i64| (29.5 * a0 as f64).ceil() as i64 + yil_basi(y);
    let gunler = epoch_gunu + 492_148; // 1 Muharrem 1 = 0
    let yil = (30 * gunler + 10_646).div_euclid(10_631);
    let ay0 = (((gunler - 29 - yil_basi(yil)) as f64 / 29.5).ceil() as i64).clamp(0, 11);
    let gun = gunler - ay_basi(yil, ay0) + 1;
    (yil as i32, ay0 as i32 + 1, gun as i32)
}

/// Günün sözü: halk atasözleri (her gün bir başkası).
pub const SOZLER: [&str; 100] = [
    "Damlaya damlaya göl olur.", "Sakla samanı, gelir zamanı.", "Ak akçe kara gün içindir.",
    "Bugünün işini yarına bırakma.", "Acele işe şeytan karışır.", "Bin ölç, bir biç.", "Söz gümüşse sükût altındır.",
    "Ağaç yaşken eğilir.", "Komşu komşunun külüne muhtaçtır.", "Tatlı dil yılanı deliğinden çıkarır.",
    "Yuvayı dişi kuş yapar.", "Ayağını yorganına göre uzat.", "Az veren candan, çok veren maldan.",
    "Bir elin nesi var, iki elin sesi var.", "Birlikten kuvvet doğar.", "Dost acı söyler.",
    "Emek olmadan yemek olmaz.", "Gülme komşuna, gelir başına.", "İşleyen demir ışıldar.",
    "Keskin sirke küpüne zarardır.", "Meyve veren ağacı taşlarlar.", "Rüzgâr eken fırtına biçer.",
    "Sabır acıdır, meyvesi tatlıdır.", "Su testisi su yolunda kırılır.", "Üzüm üzüme baka baka kararır.",
    "Yalancının mumu yatsıya kadar yanar.", "Akıl akıldan üstündür.", "Aç ayı oynamaz.",
    "Ağlamayan çocuğa meme vermezler.", "Ateş düştüğü yeri yakar.", "Az olsun, öz olsun.", "Balık baştan kokar.",
    "Bal tutan parmağını yalar.", "Bilmemek ayıp değil, öğrenmemek ayıp.", "Bir musibet bin nasihatten yeğdir.",
    "Boş çuval dik durmaz.", "Çok bilen çok yanılır.", "Dağ dağa kavuşmaz, insan insana kavuşur.",
    "Davulun sesi uzaktan hoş gelir.", "Denize düşen yılana sarılır.", "Derdini söylemeyen derman bulamaz.",
    "Eğri otur, doğru söyle.", "El elden üstündür.", "Eski dost düşman olmaz.", "Görünen köy kılavuz istemez.",
    "Güneş balçıkla sıvanmaz.", "Hatasız kul olmaz.", "Her işte bir hayır vardır.",
    "Her yiğidin bir yoğurt yiyişi vardır.", "İki gönül bir olunca samanlık seyran olur.",
    "İyilik eden iyilik bulur.", "Kervan yolda düzülür.", "Kaz gelecek yerden tavuk esirgenmez.",
    "Lafla peynir gemisi yürümez.", "Mum dibine ışık vermez.", "Nerede birlik, orada dirlik.",
    "Ne ekersen onu biçersin.", "Öfkeyle kalkan zararla oturur.", "Perşembenin gelişi çarşambadan bellidir.",
    "Sabreden derviş muradına ermiş.", "Sağlık varlıktan iyidir.", "Tok, açın hâlinden bilmez.",
    "Üzümünü ye, bağını sorma.", "Yol yürümekle, borç ödemekle biter.", "Zararın neresinden dönülse kârdır.",
    "Bir fincan kahvenin kırk yıl hatırı vardır.", "Çocuktan al haberi.", "Dereyi görmeden paçaları sıvama.",
    "Ateş olmayan yerden duman çıkmaz.", "Kul sıkışmayınca Hızır yetişmez.", "Her şeyin yenisi, dostun eskisi.",
    "Su uyur, düşman uyumaz.", "Gün doğmadan neler doğar.", "Bugün bana ise yarın sana.", "Yerin kulağı vardır.",
    "Gülü seven dikenine katlanır.", "Ne doğrarsan aşına, o çıkar kaşığına.", "Ummadık taş baş yarar.",
    "Kendi düşen ağlamaz.", "Bin bilsen de bir bilene danış.", "Dost başa, düşman ayağa bakar.",
    "Gönül ne kahve ister ne kahvehane; gönül sohbet ister, kahve bahane.", "Komşunun tavuğu komşuya kaz görünür.",
    "Ak koyunun kara kuzusu da olur.", "Ağır kazan geç kaynar.", "Atın ölümü arpadan olsun.",
    "Kimse ayranım ekşi demez.", "Bakarsan bağ olur, bakmazsan dağ olur.",
    "Elden gelen öğün olmaz, o da vaktinde bulunmaz.", "Her kuşun eti yenmez.",
    "İnsan yedisinde neyse yetmişinde de odur.", "Kazın ayağı öyle değil.", "Kırk yıllık Kâni olur mu Yani?",
    "Koyun bulunmayan yerde keçiye Abdurrahman Çelebi derler.", "Mart kapıdan baktırır, kazma kürek yaktırır.",
    "Misafir umduğunu değil, bulduğunu yer.", "Sütten ağzı yanan yoğurdu üfleyerek yer.",
    "Tavşan dağa küsmüş, dağın haberi olmamış.", "Yağmur yağarken küpleri doldur.", "Zaman her şeyin ilacıdır.",
];

#[cfg(test)]
mod testler {
    use super::*;

    fn gun(y: i32, a: u32, g: u32) -> TakvimGunu {
        TakvimGunu::utc_farkiyla(NaiveDate::from_ymd_opt(y, a, g).unwrap(), TakvimSehri::Istanbul, 3 * 3600)
    }

    #[test]
    fn sehir_kodlari() {
        for s in TakvimSehri::HEPSI {
            assert_eq!(TakvimSehri::koddan(s.kod()), Some(s));
        }
        assert_eq!(TakvimSehri::koddan("yok"), None);
    }

    #[test]
    fn hicri_tablo_tutarli() {
        // Tablonun sonu 1 Muharrem 1500 (2076-11-28) ile tutmalı; sonrası aritmetik takvime geçer.
        let toplam: i64 = HICRI_AY_UZUNLUKLARI.iter().map(|&m| (0..12).map(|a| hicri_ay_uzunlugu(m, a)).sum::<i64>()).sum();
        assert_eq!(HICRI_TABLO_BASLANGIC + toplam, 39_048);
        assert_eq!(hicri_tarih(NaiveDate::from_ymd_opt(2019, 8, 31).unwrap()), (1441, 1, 1));
        assert_eq!(hicri_tarih(NaiveDate::from_ymd_opt(2026, 12, 2).unwrap()), (1448, 6, 22));
    }

    #[test]
    fn mac_ile_ayni() {
        // Mac'teki Takvim.swift'in çıktısından (İstanbul, UTC+3).
        let t = gun(2026, 12, 2);
        assert_eq!((t.ay_adi, t.hafta_gunu, t.kirmizi), ("ARALIK", "ÇARŞAMBA", false));
        assert_eq!(t.hicri, "Hicrî 22 Cemaziyelahir 1448");
        assert_eq!((t.yilin_gunu, t.kalan_gun, t.soz), (336, 29, "Kendi düşen ağlamaz."));
        assert_eq!(t.gunes, Some(GunesSaatleri { dogus: "08.10".into(), batis: "17.37".into() }));
        assert_eq!(gun(2026, 3, 20).ozel_gun.as_deref(), Some("Ramazan Bayramı 1. gün"));
        assert_eq!(gun(2026, 5, 27).ozel_gun.as_deref(), Some("Kurban Bayramı 1. gün"));
        assert!(gun(2026, 10, 29).kirmizi);
    }
}
