//! Kartlar: MantarCizici'nin not, polaroid, dosya ve bağlantı kartları, cep ve örnek fotoğraf; KartCizici.swift'in
//! fotoğraf görünümleri, tutturma (ip, kıskaç), çıkartmalar ve malzeme rafı. Hepsi koddan çizilir.
//!
//! Ölçüler nokta (pt), y yukarı (sol alt köşe 0,0); `olcek` resmin pt başına piksel sayısıdır.

use super::mantar::{self, RAPTIYE_BOYUTU};
use super::miknatis::{miknatis_ciz, MiknatisTuru};
use super::resim;
use super::*;
use crate::model::{Malzeme, Stil, Tutucu};

// MARK: - Notlar

pub const NOT_RENKLERI: [(&str, u32); 6] = [
    ("Sarı", 0xFFE873),
    ("Pembe", 0xFFB8CB),
    ("Mavi", 0xAEDCFF),
    ("Yeşil", 0xC6F0A9),
    ("Turuncu", 0xFFCB8E),
    ("Beyaz", 0xFAF8F2),
];
pub const NOT_BOYUTU: Boyut = b(188.0, 188.0);
pub const CIZGILI_BOYUTU: Boyut = b(220.0, 280.0);
pub const SATIR_ARALIGI: f32 = 22.0;

/// Yapılacaklar listesinin bir satırı: yazı, yeri, kutucuğun yeri (başlık satırında yok), durumu (-1 başlık, 0 açık, 1 bitti).
#[derive(Clone, Debug, PartialEq)]
pub struct NotSatiri {
    pub metin: String,
    pub alan: Dikdortgen,
    pub kutu: Option<Dikdortgen>,
    pub durum: i32,
}

/// Notun yazı düzeni: kağıdın (yazı sığmıyorsa uzamış) boyu, yazı alanı, yazı tipi ve yapılacaklar satırları.
/// Kart çizilirken de düzenlenirken de aynısı kullanılır.
#[derive(Clone, Debug)]
pub struct NotDuzeni {
    pub boyut: Boyut,
    pub alan: Dikdortgen,
    pub font: Font,
    pub satir: Option<f32>,
    pub satirlar: Vec<NotSatiri>,
}

/// MantarCizici.notDuzeni
pub fn not_duzeni(metin: &str, liste: Option<&[i32]>, taban: Boyut, cizgili: bool) -> NotDuzeni {
    let w = taban.w;
    let yazi_alani = |h: f32| {
        if cizgili {
            d(32.0, 8.0, w - 44.0, h - 50.0)
        } else {
            d(w * 0.09, h * 0.085, w * 0.82, h * 0.915 - 36.0)
        }
    };
    let ilk = yazi_alani(taban.h);
    let satir_metinleri: Vec<&str> = metin.split('\n').collect();
    let listeli = liste.is_some();
    let durum = |i: usize| -> i32 { liste.and_then(|l| l.get(i).copied()).unwrap_or(0) };
    // Yazı tipi: çizgili yaprakta sabit; yapışkan notta sığan en büyük punto, en küçük 14'e kadar. Daha da sığmazsa kağıt uzar.
    let f = if cizgili {
        font(NOT_FONTU, 16.0)
    } else {
        let carpan = ((w * taban.h).sqrt() / 188.0).clamp(0.75, 2.0);
        sigan(
            if metin.is_empty() { "A" } else { metin },
            NOT_FONTU,
            b(ilk.w - if listeli { 22.0 } else { 0.0 }, ilk.h),
            (24.0 * carpan).round(),
            (14.0 * carpan.min(1.3)).round(),
        )
    };
    let satir_yuksekligi = if cizgili { Some(SATIR_ARALIGI) } else { None };
    let yukseklik = |s: &str, genislik: f32| -> f32 {
        yazi_olcusu(if s.is_empty() { " " } else { s }, &f, genislik.max(10.0), satir_yuksekligi).h.ceil()
    };
    let girinti = if listeli { (f.point_size() * 1.25).ceil() } else { 0.0 };
    let mut olculer: Vec<f32> = Vec::new();
    let mut toplam: f32 = 0.0;
    if listeli {
        for (i, s) in satir_metinleri.iter().enumerate() {
            let y = yukseklik(s, if durum(i) >= 0 { ilk.w - girinti } else { ilk.w });
            olculer.push(y);
            toplam += y;
        }
    } else if !metin.is_empty() {
        toplam = yukseklik(metin, ilk.w);
    }
    let mut h = taban.h;
    if toplam > ilk.h {
        h = if cizgili { (toplam + 50.0 + 6.0).ceil() } else { ((toplam + 6.0 + 36.0) / 0.915).ceil() };
    }
    let alan = yazi_alani(h);
    let mut satirlar = Vec::new();
    if listeli {
        let mut ust = alan.max_y();
        let ilk_satir = satir_yuksekligi.unwrap_or_else(|| ((f.ascender() - f.descender() + f.leading()) * 0.9).ceil());
        let k = (f.point_size() * 0.72).ceil();
        for (i, s) in satir_metinleri.iter().enumerate() {
            let dr = durum(i);
            let x0 = if dr >= 0 { alan.min_x() + girinti } else { alan.min_x() };
            let yazi_yeri = d(x0, ust - olculer[i], alan.max_x() - x0, olculer[i]);
            let kutu = if dr >= 0 {
                Some(d(alan.min_x() + 1.0, ust - ilk_satir / 2.0 - k / 2.0 - if cizgili { 2.0 } else { 0.0 }, k, k))
            } else {
                None
            };
            satirlar.push(NotSatiri { metin: s.to_string(), alan: yazi_yeri, kutu, durum: dr });
            ust -= olculer[i];
        }
    }
    NotDuzeni { boyut: b(w, h), alan, font: f, satir: satir_yuksekligi, satirlar }
}

/// El çizimi kutucuk; işaretliyse kırmızı kalemle tik.
fn kutucuk_ciz(c: &mut Baglam, k: Dikdortgen, isaretli: bool, tohum: u64) {
    let mut r = Rastgele::new(tohum);
    c.save_gstate();
    c.set_line_cap(LineCap::Round);
    c.set_line_join(LineJoin::Round);
    c.set_stroke_color(renk(MUREKKEP, 0.85));
    c.set_line_width((k.w * 0.11).max(1.2));
    let koseler: Vec<Nokta> = [n(k.min_x(), k.min_y()), n(k.max_x(), k.min_y()), n(k.max_x(), k.max_y()), n(k.min_x(), k.max_y())]
        .iter()
        .map(|p| {
            let dx = r.sayi(-0.6, 0.6);
            let dy = r.sayi(-0.6, 0.6);
            n(p.x + dx, p.y + dy)
        })
        .collect();
    c.move_to(koseler[0]);
    for p in &koseler[1..] {
        c.add_line_to(*p);
    }
    c.add_line_to(n(koseler[0].x + 0.5, koseler[0].y + 0.4));
    c.stroke_path();
    if isaretli {
        c.set_stroke_color(renk(0xC62828, 0.9));
        c.set_line_width((k.w * 0.16).max(1.6));
        c.move_to(n(k.min_x() + k.w * 0.15, k.mid_y()));
        c.add_line_to(n(k.min_x() + k.w * 0.42, k.min_y() + k.h * 0.12));
        c.add_quad_curve_to(
            n(k.max_x() + k.w * 0.35, k.max_y() + k.h * 0.45),
            n(k.min_x() + k.w * 0.7, k.mid_y() + k.h * 0.2),
        );
        c.stroke_path();
    }
    c.restore_gstate();
}

/// Defter yaprağı: üst kenarı koparılmış gibi tırtıklı.
fn yaprak_yolu(bb: Boyut) -> Yol {
    let mut yol = Yol::new();
    yol.move_to(n(0.0, 0.0));
    yol.add_line_to(n(bb.w, 0.0));
    let mut x = bb.w;
    let mut r = Rastgele::new((bb.w as f64 * 7.0 + bb.h as f64) as u64);
    yol.add_line_to(n(x, bb.h - 5.0));
    while x > 0.0 {
        x -= r.sayi(3.0, 6.0);
        let y = bb.h - r.sayi(1.0, 6.0);
        yol.add_line_to(n(x.max(0.0), y));
    }
    yol.close_subpath();
    yol
}

/// Not kağıdı: yapışkan not ya da çizgili defter yaprağı. `metin` yoksa yazısız (düzenlenirken).
/// Kağıdın boyu `olcu_metni`ne (yoksa `metin`e) göre uzar. `liste` verilirse satırlar yapılacaklar listesi olarak çizilir.
pub fn not_karti(
    metin: Option<&str>,
    renk_no: i32,
    olcek: f32,
    boyut: Option<Boyut>,
    cizgili: bool,
    liste: Option<&[i32]>,
    olcu_metni: Option<&str>,
) -> Kart {
    let taban = boyut.unwrap_or(if cizgili { CIZGILI_BOYUTU } else { NOT_BOYUTU });
    let duzen = not_duzeni(olcu_metni.or(metin).unwrap_or(""), liste, taban, cizgili);
    let bb = duzen.boyut;
    let mut c = Baglam::new(bb, olcek);
    let tum = Dikdortgen::boyuttan(bb);
    if cizgili {
        c.save_gstate();
        c.add_path(&yaprak_yolu(bb));
        c.clip(false);
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFC, 1.0), renk(0xF6F5EE, 1.0)], &[0.0, 1.0]),
            n(0.0, bb.h),
            n(bb.w, 0.0),
            GRADYAN_UZATMA,
        );
        let mut y = duzen.alan.max_y() - 19.0;
        c.set_fill_color(renk(0x6FA8DC, 0.5));
        while y > 6.0 {
            c.fill_rect(d(0.0, y, bb.w, 0.8));
            y -= SATIR_ARALIGI;
        }
        c.set_fill_color(renk(0xE06666, 0.55));
        c.fill_rect(d(25.0, 0.0, 1.0, bb.h));
        greni_uygula(&mut c, tum, 0.06);
        c.restore_gstate();
    } else {
        let ana = NOT_RENKLERI[renk_no.rem_euclid(NOT_RENKLERI.len() as i32) as usize].1;
        c.draw_linear_gradient(
            &gradyan(
                &[renk(karistir(ana, 0xFFFFFF, 0.22), 1.0), renk(ana, 1.0), renk(karistir(ana, 0x000000, 0.05), 1.0)],
                &[0.0, 0.45, 1.0],
            ),
            n(0.0, bb.h),
            n(bb.w, 0.0),
            GRADYAN_UZATMA,
        );
        // Üstteki yapışkan şerit biraz daha koyu.
        c.set_fill_color(renk(0x000000, 0.035));
        c.fill_rect(d(0.0, bb.h - 30.0, bb.w, 30.0));
        // Sağ alt köşe hafifçe kalkık.
        c.draw_linear_gradient(
            &gradyan(&[renk(0x000000, 0.0), renk(0x000000, 0.09)], &[0.0, 1.0]),
            n(bb.w * 0.72, bb.h * 0.28),
            n(bb.w, 0.0),
            GRADYAN_UZATMA,
        );
        greni_uygula(&mut c, tum, 0.08);
    }
    let mut kutucuklar = Vec::new();
    if let Some(metin) = metin.filter(|m| !m.is_empty()) {
        if liste.is_some() {
            let ayri;
            let gercek = if metin == olcu_metni.unwrap_or(metin) {
                &duzen
            } else {
                ayri = not_duzeni(metin, liste, taban, cizgili);
                &ayri
            };
            for (i, satir) in gercek.satirlar.iter().enumerate() {
                let bitti = satir.durum == 1;
                if let Some(k) = satir.kutu {
                    kutucuk_ciz(&mut c, k, bitti, (i * 31 + 7) as u64);
                    kutucuklar.push((i, k.ic(-6.0, -6.0)));
                }
                let alfa = if bitti { 0.45 } else { 0.92 };
                yaz(&mut c, &satir.metin, satir.alan, &gercek.font, MUREKKEP, alfa, Hizalama::Sol, false, gercek.satir, bitti);
            }
        } else {
            yaz(&mut c, metin, duzen.alan, &duzen.font, MUREKKEP, 0.92, Hizalama::Sol, false, duzen.satir, false);
        }
    }
    let mut k = Kart::new(c.resim(), bb, n(bb.w / 2.0, bb.h - if cizgili { 18.0 } else { 14.0 }));
    k.kutucuklar = kutucuklar;
    k
}

// MARK: - Polaroid, dosya ve bağlantı

/// Polaroidin başlık alanı (kart üzerinde): düzenleyici de burayı kullanır.
pub fn polaroid_baslik_alani(ic: Boyut) -> Dikdortgen {
    let kenar = (ic.w * 0.0625).round();
    let alt = (ic.w * 0.261).max(40.0).round();
    d(10.0, 5.0, ic.w + 2.0 * kenar - 20.0, alt - 9.0)
}

/// Fotoğrafı alanı dolduracak kadar büyüten dikdörtgen (taşan kısım kırpılır).
fn dolduran(foto: &Resim, alan: Dikdortgen) -> Dikdortgen {
    let fo = foto.width() as f32 / foto.height().max(1) as f32;
    if fo > alan.w / alan.h {
        let w = alan.h * fo;
        d(alan.mid_x() - w / 2.0, alan.min_y(), w, alan.h)
    } else {
        let h = alan.w / fo;
        d(alan.min_x(), alan.mid_y() - h / 2.0, alan.w, h)
    }
}

/// Polaroid fotoğraf: beyaz çerçeve, altında el yazısıyla başlık.
/// `ic_boyu`: fotoğraf alanının boyu (verilmezse 176 genişlik, fotoğrafın oranı). Fotoğraf alanı doldurur, taşanı kırpılır.
fn polaroid(foto: Option<&Resim>, baslik: &str, olcek: f32, ic_boyu: Option<Boyut>) -> Kart {
    let oran = foto.map(|f| f.width() as f32 / f.height().max(1) as f32).unwrap_or(4.0 / 3.0);
    let ic_g = ic_boyu.map(|i| i.w).unwrap_or(176.0);
    let ic_y = ic_boyu.map(|i| i.h).unwrap_or_else(|| (ic_g / oran.clamp(0.72, 1.6)).round());
    let kenar = (ic_g * 0.0625).round();
    let alt = (ic_g * 0.261).max(40.0).round();
    let bb = b(ic_g + 2.0 * kenar, ic_y + kenar + alt);
    let mut c = Baglam::new(bb, olcek);
    c.draw_linear_gradient(
        &gradyan(&[renk(0xFFFFFF, 1.0), renk(0xF1EEE6, 1.0)], &[0.0, 1.0]),
        n(0.0, bb.h),
        n(bb.w, 0.0),
        GRADYAN_UZATMA,
    );
    let ic = d(kenar, alt, ic_g, ic_y);
    c.set_fill_color(renk(0x26262A, 1.0));
    c.fill_rect(ic);
    if let Some(foto) = foto {
        c.save_gstate();
        c.clip_to_rect(ic);
        c.draw_image(foto, dolduran(foto, ic));
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFF, 0.1), renk(0xFFFFFF, 0.0)], &[0.0, 1.0]),
            n(ic.min_x(), ic.max_y()),
            n(ic.mid_x(), ic.mid_y()),
            GRADYAN_UZATMA,
        );
        c.restore_gstate();
    }
    cerceve_ciz(&mut c, ic.ic(0.5, 0.5), renk(0x000000, 0.12), 1.0);
    if !baslik.is_empty() {
        let alan = d(10.0, 5.0, bb.w - 20.0, alt - 9.0);
        let f = sigan(baslik, NOT_FONTU, alan.boyut(), 16.0, 11.0);
        yaz_kirparak(&mut c, baslik, alan, &f, MUREKKEP, 0.92, Hizalama::Orta, true);
    }
    greni_uygula(&mut c, Dikdortgen::boyuttan(bb), 0.05);
    Kart::new(c.resim(), bb, n(bb.w / 2.0, bb.h - (kenar * 0.65).max(7.0)))
}

/// CGContext.stroke(_:width:): dikdörtgenin çevresini verilen kalınlıkta çizer.
fn cerceve_ciz(c: &mut Baglam, r: Dikdortgen, renk_: Color, kalinlik: f32) {
    c.save_gstate();
    c.set_stroke_color(renk_);
    c.set_line_width(kalinlik);
    c.stroke_rect(r);
    c.restore_gstate();
}

/// MantarCizici.yaz, alana sığmayan yazıda da Mac'teki gibi: TextKit bütün satırları dizer ve alana kırpar
/// (son satır kısmen görünebilir). Temeldeki `yaz` sığmayan satırı hiç çizmediği için alan aşağı uzatılıp kırpılır.
#[allow(clippy::too_many_arguments)]
fn yaz_kirparak(c: &mut Baglam, metin: &str, alan: Dikdortgen, f: &Font, renk_kodu: u32, alfa: f32, hiza: Hizalama, dikey_ortala: bool) {
    if metin.is_empty() {
        return;
    }
    let h = yazi_olcusu(metin, f, alan.w, None).h.ceil();
    if h < alan.h {
        yaz(c, metin, alan, f, renk_kodu, alfa, hiza, dikey_ortala, None, false);
        return;
    }
    c.save_gstate();
    c.clip_to_rect(alan);
    let uzun = d(alan.x, alan.max_y() - h - 2.0, alan.w, h + 2.0);
    yaz(c, metin, uzun, f, renk_kodu, alfa, hiza, false, None, false);
    c.restore_gstate();
}

/// Fiş kağıdı: krem kağıt, mavi çizgiler, üstte kırmızı çizgi.
fn fis_kagidi(c: &mut Baglam, bb: Boyut) {
    c.set_fill_color(renk(0xFDFBF4, 1.0));
    c.fill_rect(Dikdortgen::boyuttan(bb));
    c.set_fill_color(renk(0x6FA8DC, 0.22));
    let mut y = bb.h - 26.0 - 16.0;
    while y > 6.0 {
        c.fill_rect(d(0.0, y, bb.w, 0.8));
        y -= 16.0;
    }
    c.set_fill_color(renk(0xE06666, 0.55));
    c.fill_rect(d(0.0, bb.h - 26.0, bb.w, 1.2));
    greni_uygula(c, Dikdortgen::boyuttan(bb), 0.06);
}

/// Dosya fişi: önizleme ya da dosya ikonu, altında dosyanın adı.
pub fn dosya_karti(onizleme: Option<&Resim>, ad: &str, olcek: f32) -> Kart {
    let bb = b(172.0, 156.0);
    let mut c = Baglam::new(bb, olcek);
    fis_kagidi(&mut c, bb);
    if let Some(onizleme) = onizleme {
        let r = sigdir(onizleme, d((bb.w - 100.0) / 2.0, 50.0, 100.0, 72.0));
        c.save_gstate();
        c.set_shadow(0.0, -1.5, 3.0, renk(0x000000, 0.25));
        c.draw_image(onizleme, r);
        c.restore_gstate();
    }
    let alan = d(10.0, 6.0, bb.w - 20.0, 40.0);
    let f = sigan(ad, NOT_FONTU, alan.boyut(), 14.0, 10.0);
    yaz_kirparak(&mut c, ad, alan, &f, MUREKKEP, 0.92, Hizalama::Orta, true);
    Kart::new(c.resim(), bb, n(bb.w / 2.0, bb.h - 13.0))
}

/// SF Symbols'taki "link" simgesinin (11 pt, yarı kalın) karşılığı: çapraz duran, birbirinin içinden geçen iki halka.
fn baglanti_simgesi(c: &mut Baglam, r: Dikdortgen, renk_kodu: u32) {
    let m = r.merkez();
    // Çapraz eksende ±kayma kadar kaydırılmış iki halka; iç uçları birbirinin içinde kesişir.
    let (uzun, en, kalin, kayma) = (7.2_f32, 4.1_f32, 1.4_f32, 2.55_f32);
    let yr = en / 2.0;
    let halka = |dx: f32| Yol::yuvarlak(d(dx - uzun / 2.0, -yr, uzun, en), yr, yr);
    let (a, b_) = (halka(-kayma), halka(kayma));
    // Uçların kesiştiği iki nokta (eksenin iki yanında): birinde a üstten, ötekinde b üstten geçer.
    let uc = uzun / 2.0 - yr - kayma; // a'nın sağ ucunun merkezi (eksen boyunca); b'ninki -uc
    let ky = (yr * yr - uc * uc).max(0.0).sqrt();
    let bosluk = kalin * 0.5 + 0.75;
    let daire = |y: f32| d(-bosluk, y - bosluk, 2.0 * bosluk, 2.0 * bosluk);
    c.save_gstate();
    c.translate_by(m.x - 0.5, m.y);
    c.rotate_by(std::f32::consts::FRAC_PI_4);
    c.set_stroke_color(renk(renk_kodu, 1.0));
    c.set_fill_color(renk(0x000000, 1.0));
    c.set_line_width(kalin);
    c.begin_transparency_layer();
    // (Silmek için .clear değil .destinationOut: temeldeki katman birleştirmesi .clear'da şeffaf yerleri de siliyor.)
    c.ciz(&a);
    c.save_gstate();
    c.set_blend_mode(BlendMode::DestinationOut);
    c.fill_ellipse_in(daire(-ky));
    c.restore_gstate();
    c.ciz(&b_);
    c.save_gstate();
    c.set_blend_mode(BlendMode::DestinationOut);
    c.fill_ellipse_in(daire(ky));
    c.restore_gstate();
    c.save_gstate();
    c.clip_to_path(&Yol::elips(daire(ky)), false);
    c.ciz(&a);
    c.restore_gstate();
    c.end_transparency_layer();
    c.restore_gstate();
}

/// Bağlantı fişi: sayfanın başlığı ve alan adı.
pub fn baglanti_karti(baslik: &str, alan_adi: &str, olcek: f32) -> Kart {
    let bb = b(204.0, 126.0);
    let mut c = Baglam::new(bb, olcek);
    fis_kagidi(&mut c, bb);
    let alan = d(12.0, 34.0, bb.w - 24.0, 60.0);
    let f = sigan(baslik, NOT_FONTU, alan.boyut(), 18.0, 11.0);
    yaz_kirparak(&mut c, baslik, alan, &f, MUREKKEP, 0.92, Hizalama::Orta, true);
    let mavi: u32 = 0x2F5DA8;
    baglanti_simgesi(&mut c, d(14.0, 11.0, 14.0, 14.0), mavi);
    yaz_kirparak(&mut c, alan_adi, d(32.0, 7.0, bb.w - 44.0, 22.0), &font("MarkerFelt-Thin", 14.0), mavi, 1.0, Hizalama::Sol, false);
    Kart::new(c.resim(), bb, n(bb.w / 2.0, bb.h - 13.0))
}

// MARK: - Cep

pub const CEP_BOYUTU: Boyut = b(190.0, 138.0);

/// Sürüklerken sağ alt köşede beliren küçük mantar cep.
pub fn cep(olcek: f32, buzdolabi: bool) -> Resim {
    let bb = CEP_BOYUTU;
    let mut c = Baglam::new(bb, olcek);
    let dis = Dikdortgen::boyuttan(bb).ic(8.0, 8.0);
    let dis_yol = Yol::yuvarlak(dis, 10.0, 10.0);
    c.save_gstate();
    c.set_shadow(0.0, -4.0, 10.0, renk(0x000000, 0.45));
    c.add_path(&dis_yol);
    c.set_fill_color(renk(if buzdolabi { 0x55575A } else { 0x8A5A30 }, 1.0));
    c.fill_path(false);
    c.restore_gstate();
    c.save_gstate();
    c.add_path(&dis_yol);
    c.clip(false);
    let (ust_renk, alt_renk) = if buzdolabi { (0x6A6D71, 0x45474A) } else { (0xA8703F, 0x7E4F28) };
    c.draw_linear_gradient(
        &gradyan(&[renk(ust_renk, 1.0), renk(alt_renk, 1.0)], &[0.0, 1.0]),
        n(0.0, dis.max_y()),
        n(0.0, dis.min_y()),
        GRADYAN_UZATMA,
    );
    c.restore_gstate();
    let pay = if buzdolabi { 5.0 } else { 9.0 };
    let ic = dis.ic(pay, pay);
    let kose = if buzdolabi { 8.0 } else { 3.0 };
    c.save_gstate();
    c.add_path(&Yol::yuvarlak(ic, kose, kose));
    c.clip(false);
    let zemin = if buzdolabi {
        mantar::buzdolabi(ic.boyut(), olcek, 0, None)
    } else {
        mantar::mantar(ic.boyut(), olcek, 1, 3, None, false)
    };
    c.draw_image(&zemin, ic);
    let mut halka = Yol::new();
    halka.add_rect(ic.ic(-30.0, -30.0));
    halka.add_rect(ic);
    c.set_shadow(0.0, -1.5, 5.0, renk(0x000000, 0.55));
    c.add_path(&halka);
    c.set_fill_color(renk(0x000000, 1.0));
    c.fill_path(true);
    c.restore_gstate();

    c.save_gstate();
    c.translate_by(bb.w / 2.0, bb.h / 2.0 - 4.0);
    c.rotate_by(-0.05);
    let not = d(-60.0, -37.0, 120.0, 74.0);
    c.save_gstate();
    c.set_shadow(1.0, -2.0, 3.0, renk(0x000000, 0.35));
    c.set_fill_color(renk(0xFFE873, 1.0));
    c.fill_rect(not);
    c.restore_gstate();
    // Yazı raptiyenin altında kalsın.
    let yazi = if buzdolabi { "Buraya bırak,\nyapıştırayım" } else { "Buraya bırak,\niğneleyeyim" };
    let alan = d(not.min_x() + 6.0, not.min_y() + 3.0, not.w - 12.0, not.h - 20.0);
    yaz(&mut c, yazi, alan, &font(NOT_FONTU, 13.0), MUREKKEP, 0.92, Hizalama::Orta, true, None, false);
    let tutucu = if buzdolabi { mantar::miknatis(1, olcek, true) } else { mantar::raptiye(0, olcek, true) };
    c.draw_image(
        &tutucu,
        d(-RAPTIYE_BOYUTU.w / 2.0, not.max_y() - 8.0 - RAPTIYE_BOYUTU.h / 2.0, RAPTIYE_BOYUTU.w, RAPTIYE_BOYUTU.h),
    );
    c.restore_gstate();
    c.resim()
}

// MARK: - Örnek fotoğraf

/// Çekim için örnek panoya konan fotoğraf: Boğaz'da gün batımı (koddan çizilir). 360×270 pt, 2x.
pub fn ornek_foto() -> Resim {
    let bb = b(360.0, 270.0);
    let mut c = Baglam::new(bb, 2.0);
    let ufuk: f32 = 112.0;
    c.draw_linear_gradient(
        &gradyan(
            &[renk(0x2B1E5A, 1.0), renk(0xB64F7A, 1.0), renk(0xF59A5B, 1.0), renk(0xFFD38A, 1.0)],
            &[0.0, 0.45, 0.8, 1.0],
        ),
        n(0.0, bb.h),
        n(0.0, ufuk),
        GRADYAN_UZAT,
    );
    c.set_fill_color(renk(0xFFF1C9, 1.0));
    c.fill_ellipse_in(d(236.0, ufuk - 6.0, 52.0, 52.0));
    c.draw_linear_gradient(
        &gradyan(&[renk(0xE38B6A, 1.0), renk(0x5A3D7A, 1.0), renk(0x24204A, 1.0)], &[0.0, 0.4, 1.0]),
        n(0.0, ufuk),
        n(0.0, 0.0),
        GRADYAN_UZATMA,
    );
    for i in 0..10 {
        let i = i as f32;
        c.set_fill_color(renk(0xFFE3A6, 0.55 - i * 0.045));
        let g = 34.0 - i * 2.6;
        c.fill_rect(d(262.0 - g / 2.0, ufuk - 6.0 - i * 10.0, g, 2.4));
    }
    // Karşı kıyı: tepeler, kubbeler, minareler.
    c.set_fill_color(renk(0x3A2350, 1.0));
    let mut kiyi = Yol::new();
    kiyi.move_to(n(0.0, ufuk));
    kiyi.add_line_to(n(0.0, ufuk + 14.0));
    kiyi.add_quad_curve_to(n(120.0, ufuk + 10.0), n(60.0, ufuk + 28.0));
    kiyi.add_quad_curve_to(n(360.0, ufuk + 8.0), n(250.0, ufuk + 22.0));
    kiyi.add_line_to(n(360.0, ufuk));
    kiyi.close_subpath();
    c.add_path(&kiyi);
    c.fill_path(false);
    c.fill_ellipse_in(d(52.0, ufuk + 14.0, 30.0, 26.0));
    c.fill_ellipse_in(d(40.0, ufuk + 12.0, 14.0, 12.0));
    c.fill_ellipse_in(d(80.0, ufuk + 12.0, 14.0, 12.0));
    for x in [32.0_f32, 100.0] {
        c.fill_rect(d(x, ufuk + 10.0, 3.4, 40.0));
        c.move_to(n(x - 0.6, ufuk + 50.0));
        c.add_line_to(n(x + 1.7, ufuk + 58.0));
        c.add_line_to(n(x + 4.0, ufuk + 50.0));
        c.fill_path(false);
    }
    // Köprü: iki kule, yol ve asma halatlar.
    let kopru = renk(0x2A1A40, 1.0);
    c.set_fill_color(kopru);
    c.fill_rect(d(0.0, ufuk + 30.0, bb.w, 3.0));
    for x in [150.0_f32, 300.0] {
        c.fill_rect(d(x, ufuk + 30.0, 5.0, 58.0));
    }
    c.set_stroke_color(kopru);
    c.set_line_width(1.4);
    c.move_to(n(0.0, ufuk + 60.0));
    c.add_quad_curve_to(n(152.0, ufuk + 88.0), n(90.0, ufuk + 34.0));
    c.add_quad_curve_to(n(302.0, ufuk + 88.0), n(227.0, ufuk + 32.0));
    c.add_quad_curve_to(n(360.0, ufuk + 70.0), n(334.0, ufuk + 60.0));
    c.stroke_path();
    c.set_line_width(0.5);
    let mut x: f32 = 160.0;
    while x < 296.0 {
        let t = (x - 152.0) / 150.0;
        let y = ufuk + 88.0 - 4.0 * 56.0 * t * (1.0 - t) * 0.98;
        c.stroke_line_segments(&[n(x, ufuk + 33.0), n(x, y)]);
        x += 9.0;
    }
    c.resim()
}

// MARK: - Fotoğraf görünümleri (KartCizici)

/// Görünüme göre fotoğraf alanının varsayılan boyu (fotoğrafın oranıyla).
pub fn varsayilan_foto_kutusu(foto: Option<&Resim>, stil: Stil) -> Boyut {
    let oran = foto.map(|f| f.width() as f32 / f.height().max(1) as f32).unwrap_or(4.0 / 3.0);
    let sig = |uzun: f32, o: f32| if o >= 1.0 { b(uzun, (uzun / o).round()) } else { b((uzun * o).round(), uzun) };
    match stil {
        Stil::Polaroid => b(176.0, (176.0 / oran.clamp(0.72, 1.6)).round()),
        Stil::Baski | Stil::Kenarsiz => sig(230.0, oran),
        Stil::YakaKarti => b(90.0, 100.0),
        Stil::Cikartma | Stil::Nesne => sig(190.0, oran),
    }
}

/// KartCizici.fotoKarti: fotoğrafı seçilen görünümle çizer. `kutu` fotoğraf alanının boyu (yoksa varsayılan).
pub fn foto_karti(foto: Option<&Resim>, baslik: &str, stil: Stil, kutu: Option<Boyut>, olcek: f32, renk_no: i32) -> Kart {
    let k = kutu.unwrap_or_else(|| varsayilan_foto_kutusu(foto, stil));
    match stil {
        Stil::Polaroid => polaroid(foto, baslik, olcek, Some(k)),
        Stil::Baski => baski(foto, k, olcek),
        Stil::Kenarsiz => kenarsiz(foto, k, olcek),
        Stil::YakaKarti => yaka_karti(foto, baslik, olcek, renk_no),
        Stil::Cikartma | Stil::Nesne => serbest(foto, k, olcek),
    }
}

/// Resmi alanı dolduracak kadar büyütüp ortalar; taşan kısım kırpılır.
fn doldur(c: &mut Baglam, foto: Option<&Resim>, alan: Dikdortgen) {
    c.set_fill_color(renk(0x26262A, 1.0));
    c.fill_rect(alan);
    let Some(foto) = foto else { return };
    c.save_gstate();
    c.clip_to_rect(alan);
    c.draw_image(foto, dolduran(foto, alan));
    c.restore_gstate();
}

/// Beyaz kenarlı fotoğraf baskısı.
fn baski(foto: Option<&Resim>, k: Boyut, olcek: f32) -> Kart {
    let kenar = (k.w.min(k.h) * 0.045).round().max(5.0);
    let bb = b(k.w + 2.0 * kenar, k.h + 2.0 * kenar);
    let mut c = Baglam::new(bb, olcek);
    let tum = Dikdortgen::boyuttan(bb);
    c.set_fill_color(renk(0xFBFAF6, 1.0));
    c.fill_rect(tum);
    doldur(&mut c, foto, d(kenar, kenar, k.w, k.h));
    greni_uygula(&mut c, tum, 0.04);
    Kart::new(c.resim(), bb, n(bb.w / 2.0, bb.h - (kenar * 0.9).max(8.0)))
}

/// Kenarsız fotoğraf.
fn kenarsiz(foto: Option<&Resim>, k: Boyut, olcek: f32) -> Kart {
    let mut c = Baglam::new(k, olcek);
    let tum = Dikdortgen::boyuttan(k);
    doldur(&mut c, foto, tum);
    cerceve_ciz(&mut c, tum.ic(0.5, 0.5), renk(0x000000, 0.18), 1.0);
    Kart::new(c.resim(), k, n(k.w / 2.0, k.h - 11.0))
}

/// Yaka kartındaki ismin yeri (düzenleyici de burayı kullanır).
pub const YAKA_KARTI_ISIM_ALANI: Dikdortgen = d(8.0, 22.0, 134.0, 20.0);

/// Yaka kartı: plastik kart, üstte renkli bant ve askı yuvası, fotoğraf, isim ve barkod.
fn yaka_karti(foto: Option<&Resim>, baslik: &str, olcek: f32, renk_no: i32) -> Kart {
    let bb = b(150.0, 214.0);
    let mut c = Baglam::new(bb, olcek);
    let tum = Dikdortgen::boyuttan(bb);
    c.save_gstate();
    c.add_path(&Yol::yuvarlak(tum, 11.0, 11.0));
    c.clip(false);
    c.set_fill_color(renk(0xFFFFFF, 1.0));
    c.fill_rect(tum);
    let renkler = &mantar::RAPTIYE_RENKLERI;
    let mut bant_rengi = renkler[renk_no.rem_euclid(renkler.len() as i32) as usize].1;
    if bant_rengi == 0xF2F2F2 || bant_rengi == 0xFDD835 {
        bant_rengi = 0x1E88E5;
    }
    let bant = d(0.0, bb.h - 64.0, bb.w, 64.0);
    c.draw_linear_gradient(
        &gradyan(
            &[renk(karistir(bant_rengi, 0xFFFFFF, 0.15), 1.0), renk(karistir(bant_rengi, 0x000000, 0.12), 1.0)],
            &[0.0, 1.0],
        ),
        n(0.0, bant.max_y()),
        n(0.0, bant.min_y()),
        GRADYAN_UZATMA,
    );
    yaz(
        &mut c,
        "ZİYARETÇİ",
        d(8.0, bant.min_y() + 8.0, bb.w - 16.0, 20.0),
        &sistem_fontu(13.0, Agirlik::Agir),
        0xFFFFFF,
        1.0,
        Hizalama::Orta,
        false,
        None,
        false,
    );
    let foto_alani = d((bb.w - 90.0) / 2.0, 46.0, 90.0, 100.0);
    doldur(&mut c, foto, foto_alani);
    cerceve_ciz(&mut c, foto_alani, renk(0x000000, 0.15), 1.0);
    let isim = if baslik.is_empty() { "Misafir" } else { baslik };
    let f = sigan(isim, "HelveticaNeue-Bold", YAKA_KARTI_ISIM_ALANI.boyut(), 13.0, 8.0);
    yaz_kirparak(&mut c, isim, YAKA_KARTI_ISIM_ALANI, &f, 0x222222, 1.0, Hizalama::Orta, false);
    // Barkod
    let tohum = isim.chars().fold(0u64, |t, h| t.wrapping_add(h as u64));
    let mut r = Rastgele::new(tohum);
    let mut x: f32 = 36.0;
    c.set_fill_color(renk(0x222222, 1.0));
    while x < bb.w - 36.0 {
        let k = r.sayi(0.6, 2.4);
        c.fill_rect(d(x, 7.0, k, 11.0));
        x += k + r.sayi(0.8, 2.2);
    }
    // Plastik kılıfın parlaması
    c.draw_linear_gradient(
        &gradyan(&[renk(0xFFFFFF, 0.0), renk(0xFFFFFF, 0.22), renk(0xFFFFFF, 0.0)], &[0.3, 0.45, 0.6]),
        n(0.0, bb.h),
        n(bb.w, 0.0),
        GRADYAN_UZATMA,
    );
    c.restore_gstate();
    // Askı yuvası (delik) ve kenar
    let yuva = d(bb.w / 2.0 - 17.0, bb.h - 21.0, 34.0, 8.0);
    let yuva_yolu = Yol::yuvarlak(yuva, 4.0, 4.0);
    c.save_gstate();
    // Mac'te .clear; burada .destinationOut (temeldeki katman birleştirmesi .clear'da yolun dışını da siliyor).
    c.set_blend_mode(BlendMode::DestinationOut);
    c.set_fill_color(renk(0x000000, 1.0));
    c.add_path(&yuva_yolu);
    c.fill_path(false);
    c.restore_gstate();
    c.set_stroke_color(renk(0x000000, 0.35));
    c.set_line_width(1.0);
    c.add_path(&yuva_yolu);
    c.stroke_path();
    c.set_stroke_color(renk(0x000000, 0.18));
    c.add_path(&Yol::yuvarlak(tum.ic(0.5, 0.5), 10.5, 10.5));
    c.stroke_path();
    Kart::new(c.resim(), bb, n(bb.w / 2.0, bb.h - 17.0))
}

/// Kesik resim (çıkartma ya da nesne): olduğu gibi, şeffaf yerleriyle. Raptiye üst kenarına batar.
fn serbest(foto: Option<&Resim>, k: Boyut, olcek: f32) -> Kart {
    let mut c = Baglam::new(k, olcek);
    let tum = Dikdortgen::boyuttan(k);
    let Some(foto) = foto else {
        let mut kart = Kart::new(c.resim(), k, n(k.w / 2.0, k.h - 12.0));
        kart.seffaf = true;
        return kart;
    };
    let r = sigdir(foto, tum);
    c.draw_image(foto, r);
    let mut ust = ust_nokta(foto, r);
    ust.y = (r.min_y() + 4.0).max(ust.y - 10.0);
    let mut kart = Kart::new(c.resim(), k, ust);
    kart.icerik = Some(r);
    kart.seffaf = true;
    kart
}

// MARK: - Tutturma

/// Kartı tutucuya göre hazırlar: raptiye olduğu gibi, ip ve kıskaç resme eklenir, "yok"ta raptiye çizilmez.
pub fn tuttur(k: Kart, tutucu: Tutucu, olcek: f32) -> Kart {
    match tutucu {
        Tutucu::Raptiye => k,
        Tutucu::Yok => {
            let mut y = k;
            y.raptiyeli = false;
            let ic = y.icerik_kutusu();
            y.raptiye = n(ic.mid_x(), ic.mid_y());
            y
        }
        Tutucu::Ip => iple_as(k, olcek),
        Tutucu::Kiskac => kiskacla(k, olcek),
    }
}

/// Kart, raptiyeye bağlı bir iple asılır: kartın tutma noktasında küçük bir kuşgözü, oradan yukarı ip.
fn iple_as(k: Kart, olcek: f32) -> Kart {
    let ip_boyu: f32 = 62.0;
    let tutma = k.raptiye;
    let ust = n(tutma.x, tutma.y + ip_boyu);
    let bb = b(k.boyut.w, k.boyut.h.max(ust.y + 8.0));
    let mut c = Baglam::new(bb, olcek);
    c.draw_image(&k.resim, Dikdortgen::boyuttan(k.boyut));
    if !k.seffaf {
        // Kuşgözü: metal halka, ortası delik.
        c.set_fill_color(renk(0xB9BDC2, 1.0));
        c.fill_ellipse_in(d(tutma.x - 5.0, tutma.y - 5.0, 10.0, 10.0));
        c.set_fill_color(renk(0x5A5F66, 1.0));
        c.fill_ellipse_in(d(tutma.x - 2.6, tutma.y - 2.6, 5.2, 5.2));
    }
    c.set_line_cap(LineCap::Round);
    // Açık renkli bükümlü pamuk ip: mantarın üstünde seçilsin diye panoya düşen ince bir gölgeyle.
    c.save_gstate();
    c.set_shadow(1.2, -1.8, 1.6, renk(0x000000, 0.5));
    c.set_stroke_color(renk(0xEFE4CB, 1.0));
    c.set_line_width(2.2);
    c.stroke_line_segments(&[tutma, ust]);
    // İpin raptiyeye dolandığı halka (raptiyenin başının altında kalır).
    c.set_line_width(1.8);
    c.stroke_ellipse_in(d(ust.x - 4.0, ust.y - 4.0, 8.0, 8.0));
    c.restore_gstate();
    c.set_stroke_color(renk(0xB59E72, 0.9));
    c.set_line_width(0.8);
    c.set_line_dash(0.0, &[1.4, 2.0]);
    c.stroke_line_segments(&[n(tutma.x + 0.5, tutma.y), n(ust.x + 0.5, ust.y)]);
    c.set_line_dash(0.0, &[]);
    let ic = k.icerik_kutusu();
    let mut y = Kart::new(c.resim(), bb, ust);
    y.icerik = Some(ic);
    y.raptiyeli = true;
    y.seffaf = k.seffaf;
    // Kart resmin altında aynı yerde durur: kutucuklar geçerli kalır.
    y.kutucuklar = k.kutucuklar;
    y
}

/// Kartın üst kenarına siyah bir kıskaç takılır; kıskacın telleri raptiyeye asılır.
fn kiskacla(k: Kart, olcek: f32) -> Kart {
    let ic = k.icerik_kutusu();
    let genislik = (ic.w * 0.34).max(34.0).min(58.0);
    let yukseklik = genislik * 0.44;
    let tel_boyu = genislik * 0.66;
    let mx = ic.mid_x();
    let alt = ic.max_y() - yukseklik * 0.62;
    let govde_ust = ic.max_y() + yukseklik * 0.38;
    let pivot = n(mx, govde_ust + tel_boyu);
    let bb = b(k.boyut.w.max(genislik + 8.0), k.boyut.h.max(pivot.y + 8.0));
    let mut c = Baglam::new(bb, olcek);
    c.draw_image(&k.resim, Dikdortgen::boyuttan(k.boyut));
    // Teller: gövdenin iki yanından yukarı çıkıp raptiyede birleşir.
    c.set_line_cap(LineCap::Round);
    for (renk_kodu, kalinlik) in [(0x6E737A_u32, 2.6_f32), (0xD9DDE2, 1.4)] {
        c.set_stroke_color(renk(renk_kodu, 1.0));
        c.set_line_width(kalinlik);
        for yon in [-1.0_f32, 1.0] {
            c.move_to(n(mx + yon * genislik * 0.3, govde_ust - 3.0));
            c.add_curve_to(
                n(mx + yon * 2.5, pivot.y - 2.0),
                n(mx + yon * genislik * 0.34, govde_ust + tel_boyu * 0.5),
                n(mx + yon * 6.0, pivot.y - 2.0),
            );
            c.stroke_path();
        }
    }
    // Gövde: kağıdın üst kenarını saran siyah yamuk.
    let mut govde = Yol::new();
    govde.move_to(n(mx - genislik / 2.0, alt));
    govde.add_line_to(n(mx + genislik / 2.0, alt));
    govde.add_line_to(n(mx + genislik * 0.4, govde_ust));
    govde.add_line_to(n(mx - genislik * 0.4, govde_ust));
    govde.close_subpath();
    c.save_gstate();
    c.set_shadow(1.0, -1.5, 2.5, renk(0x000000, 0.4));
    c.add_path(&govde);
    c.set_fill_color(renk(0x1D1D20, 1.0));
    c.fill_path(false);
    c.restore_gstate();
    c.save_gstate();
    c.add_path(&govde);
    c.clip(false);
    c.draw_linear_gradient(
        &gradyan(&[renk(0xFFFFFF, 0.28), renk(0xFFFFFF, 0.0), renk(0xFFFFFF, 0.08)], &[0.0, 0.45, 1.0]),
        n(0.0, govde_ust),
        n(0.0, alt),
        GRADYAN_UZATMA,
    );
    c.restore_gstate();
    let mut y = Kart::new(c.resim(), bb, pivot);
    y.icerik = Some(ic);
    y.raptiyeli = true;
    y.seffaf = k.seffaf;
    // Kart resmin sol altında aynı yerde durur: kutucuklar geçerli kalır.
    y.kutucuklar = k.kutucuklar;
    y
}

/// Panoda tek başına duran raptiye (ya da mıknatıs): boş resim, raptiye ortada.
pub fn tek_raptiye() -> Kart {
    let bb = b(22.0, 22.0);
    let c = Baglam::new(bb, 1.0);
    let mut k = Kart::new(c.resim(), bb, n(11.0, 11.0));
    k.seffaf = true;
    k
}

// MARK: - Çıkartma

/// Resmin `n`×`n`'ye küçültülmüş hali: önceden çarpılmış RGBA, satırlar üstten başlar.
fn kucuk_alfa(r: &Resim, n_: u32) -> Vec<u8> {
    resim::olcekle(r, n_, n_).data().to_vec()
}

/// Resmin arka planı şeffaf mı (PNG çıkartma, kesik nesne)?
pub fn seffaf_mi(r: &Resim) -> bool {
    // Alfası olmayan (tamamen opak) resim: Mac'teki alphaInfo == .none denetimi.
    if r.pixels().iter().all(|p| p.alpha() == 255) {
        return false;
    }
    let n_ = 64usize;
    let v = kucuk_alfa(r, n_ as u32);
    let seffaf = (0..n_ * n_).filter(|i| v[i * 4 + 3] < 20).count();
    seffaf as f64 / (n_ * n_) as f64 > 0.03
}

/// Kesik resmin kenarı zaten beyaz mı (hazır çıkartma)? Öyleyse ikinci bir beyaz kenar eklenmez.
pub fn kenari_acik_mi(r: &Resim) -> bool {
    let n_ = 96i32;
    let v = kucuk_alfa(r, n_ as u32);
    let a = |x: i32, y: i32| -> u8 {
        if x < 0 || y < 0 || x >= n_ || y >= n_ {
            0
        } else {
            v[((y * n_ + x) * 4 + 3) as usize]
        }
    };
    let (mut kenar, mut acik) = (0u32, 0u32);
    for y in 0..n_ {
        for x in 0..n_ {
            if a(x, y) <= 200 {
                continue;
            }
            if !(a(x - 1, y) < 40 || a(x + 1, y) < 40 || a(x, y - 1) < 40 || a(x, y + 1) < 40) {
                continue;
            }
            kenar += 1;
            let i = ((y * n_ + x) * 4) as usize;
            if (v[i] as u32 + v[i + 1] as u32 + v[i + 2] as u32) / 3 > 222 {
                acik += 1;
            }
        }
    }
    kenar > 20 && acik as f64 / kenar as f64 > 0.55
}

/// Kesik resmin çevresine çıkartma gibi beyaz kenar ekler (CIMorphologyMaximum + hafif bulanıklık).
pub fn cikartma_kenari(r: &Resim) -> Resim {
    // Double ile (Mac'teki gibi): 600 × 0.035 = 21.000000000000004 → pay 47; f32'de 21 → 46 çıkardı.
    let (w, h) = (r.width() as f64, r.height() as f64);
    let kalinlik = (w.min(h) * 0.035).max(4.0);
    let pay = (kalinlik * 2.0 + 4.0).ceil() as u32;
    let kalinlik = kalinlik as f32;
    let (gw, gh) = (r.width() + 2 * pay, r.height() + 2 * pay);
    let mut tuval = resim::bos(gw, gh);
    tuval.draw_pixmap(
        pay as i32,
        pay as i32,
        r.as_ref(),
        &tiny_skia::PixmapPaint { opacity: 1.0, blend_mode: BlendMode::Source, quality: FilterQuality::Nearest },
        tiny_skia::Transform::identity(),
        None,
    );
    let alfa = resim::alfa_kanali(&tuval);
    let mut maske = resim::alfa_genislet(&alfa, gw as usize, gh as usize, kalinlik);
    resim::alfa_bulaniklastir(&mut maske, gw as usize, gh as usize, 0.9);
    let mut sonuc = resim::alfadan_renkli(&maske, gw, gh, 0xFFFFFF, 1.0);
    sonuc.draw_pixmap(
        0,
        0,
        tuval.as_ref(),
        &tiny_skia::PixmapPaint::default(),
        tiny_skia::Transform::identity(),
        None,
    );
    sonuc
}

/// Kesik resmin üst kenarında, ortaya yakın en yüksek dolu nokta (raptiye ya da ip buraya takılır).
pub fn ust_nokta(r: &Resim, kutu: Dikdortgen) -> Nokta {
    let n_ = 64i32;
    let v = kucuk_alfa(r, n_ as u32);
    let mut en_iyi: Option<(i32, i32)> = None;
    for x in ((n_ as f64 * 0.3) as i32)..=((n_ as f64 * 0.7) as i32) {
        // Resim satırları üstten başlar.
        for satir in 0..n_ {
            if v[((satir * n_ + x) * 4 + 3) as usize] <= 140 {
                continue;
            }
            let y = n_ - 1 - satir;
            let daha_iyi = match en_iyi {
                None => true,
                Some((ex, ey)) => y > ey || (y == ey && (x - n_ / 2).abs() < (ex - n_ / 2).abs()),
            };
            if daha_iyi {
                en_iyi = Some((x, y));
            }
            break;
        }
    }
    match en_iyi {
        None => n(kutu.mid_x(), kutu.max_y() - 8.0),
        Some((x, y)) => n(
            kutu.min_x() + (x as f32 + 0.5) / n_ as f32 * kutu.w,
            kutu.min_y() + (y as f32 + 0.5) / n_ as f32 * kutu.h,
        ),
    }
}

/// Çekim için örnek çıkartma: şeffaf arka planlı, el çizimi bir kalp ve üstünde parlama. 300×300 pt, 2x.
pub fn ornek_cikartma() -> Resim {
    let nn: f32 = 300.0;
    let mut c = Baglam::new(b(nn, nn), 2.0);
    let mut kalp = Yol::new();
    kalp.move_to(n(150.0, 40.0));
    kalp.add_curve_to(n(30.0, 190.0), n(100.0, 90.0), n(30.0, 120.0));
    kalp.add_curve_to(n(150.0, 220.0), n(30.0, 270.0), n(130.0, 280.0));
    kalp.add_curve_to(n(270.0, 190.0), n(170.0, 280.0), n(270.0, 270.0));
    kalp.add_curve_to(n(150.0, 40.0), n(270.0, 120.0), n(200.0, 90.0));
    kalp.close_subpath();
    c.save_gstate();
    c.add_path(&kalp);
    c.clip(false);
    c.draw_linear_gradient(
        &gradyan(&[renk(0xFF5A79, 1.0), renk(0xE5195A, 1.0)], &[0.0, 1.0]),
        n(0.0, 260.0),
        n(0.0, 40.0),
        GRADYAN_UZATMA,
    );
    c.set_fill_color(renk(0xFFFFFF, 0.35));
    c.fill_ellipse_in(d(68.0, 178.0, 50.0, 30.0));
    c.restore_gstate();
    yaz(
        &mut c,
        "RAPTİYE",
        d(40.0, 118.0, 220.0, 40.0),
        &sistem_fontu(30.0, Agirlik::Siyah),
        0xFFFFFF,
        1.0,
        Hizalama::Orta,
        false,
        None,
        false,
    );
    c.resim()
}

// MARK: - Malzeme rafı

/// Gölgeli çizim: içindekiler tek bir katman olarak, ortak gölgeyle çizilir.
fn golgeli(c: &mut Baglam, cizim: impl FnOnce(&mut Baglam)) {
    c.save_gstate();
    c.set_shadow(1.5, -2.0, 3.5, renk(0x000000, 0.35));
    c.begin_transparency_layer();
    cizim(c);
    c.end_transparency_layer();
    c.restore_gstate();
}

/// Not destesi: üst üste dört kağıt; çizgiliyse defter yaprağı gibi.
fn deste(c: &mut Baglam, alan: Dikdortgen, renk_kodu: u32, cizgili: bool) {
    golgeli(c, |c| {
        for k in (0..4).rev() {
            let k = k as f32;
            let r = alan.kaydir(k * 0.8, k * -0.9);
            c.set_fill_color(renk(karistir(renk_kodu, 0x000000, k * 0.05), 1.0));
            c.fill_rect(r);
        }
        if cizgili {
            c.set_fill_color(renk(0x6FA8DC, 0.5));
            let mut y = alan.max_y() - 16.0;
            while y > alan.min_y() + 4.0 {
                c.fill_rect(d(alan.min_x(), y, alan.w, 0.7));
                y -= 7.0;
            }
            c.set_fill_color(renk(0xE06666, 0.55));
            c.fill_rect(d(alan.min_x() + 8.0, alan.min_y(), 0.8, alan.h));
        } else {
            c.set_fill_color(renk(0x000000, 0.04));
            c.fill_rect(d(alan.min_x(), alan.max_y() - 9.0, alan.w, 9.0));
        }
    });
}

/// Sağ alttaki raf: üstünde raptiye kutusu, not desteleri, çizgili yapraklar, polaroidler, ip makarası ve kıskaçlar.
/// Dönen: (resim, boyut pt, her malzemenin raftaki yeri).
pub fn malzeme_rafi(olcek: f32, buzdolabi: bool) -> (Resim, Boyut, Vec<(Malzeme, Dikdortgen)>) {
    let bb = b(520.0, 104.0);
    let mut c = Baglam::new(bb, olcek);
    let raf: f32 = 16.0;
    let mut bolgeler: Vec<(Malzeme, Dikdortgen)> = Vec::new();
    // Raf tahtası ve panoya düşen gölgesi.
    let tahta = d(4.0, 6.0, bb.w - 8.0, raf);
    let tahta_yolu = Yol::yuvarlak(tahta, 3.0, 3.0);
    c.save_gstate();
    c.set_shadow(0.0, -5.0, 9.0, renk(0x000000, 0.45));
    c.set_fill_color(renk(if buzdolabi { 0xE9EAEC } else { 0x8A5A30 }, 1.0));
    c.add_path(&tahta_yolu);
    c.fill_path(false);
    c.restore_gstate();
    c.save_gstate();
    c.add_path(&tahta_yolu);
    c.clip(false);
    if buzdolabi {
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFF, 1.0), renk(0xD5D7DA, 1.0)], &[0.0, 1.0]),
            n(0.0, tahta.max_y()),
            n(0.0, tahta.min_y()),
            GRADYAN_UZATMA,
        );
    } else {
        c.draw_linear_gradient(
            &gradyan(&[renk(0xB57E4A, 1.0), renk(0x7A4C27, 1.0)], &[0.0, 1.0]),
            n(0.0, tahta.max_y()),
            n(0.0, tahta.min_y()),
            GRADYAN_UZATMA,
        );
        let mut r = Rastgele::new(77);
        for _ in 0..9 {
            c.set_stroke_color(renk(0x5E3A1C, r.sayi(0.15, 0.4)));
            c.set_line_width(r.sayi(0.5, 1.2));
            let y = r.sayi(tahta.min_y() + 2.0, tahta.max_y() - 2.0);
            c.move_to(n(tahta.min_x(), y));
            let p = n(tahta.max_x(), y + r.sayi(-2.0, 2.0));
            let k1 = n(tahta.w * 0.3, y + r.sayi(-2.0, 2.0));
            let k2 = n(tahta.w * 0.7, y + r.sayi(-2.0, 2.0));
            c.add_curve_to(p, k1, k2);
            c.stroke_path();
        }
    }
    c.set_fill_color(renk(0xFFFFFF, 0.25));
    c.fill_rect(d(tahta.min_x(), tahta.max_y() - 1.5, tahta.w, 1.5));
    c.restore_gstate();

    let zemin = tahta.max_y();
    let mut x: f32 = 18.0;
    let mut yer = |g: f32, h: f32| {
        let r = d(x, zemin, g, h);
        x += g + 14.0;
        r
    };

    // 1. Raptiye kutusu: şeffaf kapaklı küçük kutu, içinde renkli raptiyeler (buzdolabında mıknatıslar).
    let kutu = yer(78.0, 46.0);
    golgeli(&mut c, |c| {
        c.set_fill_color(renk(0xFFFFFF, 0.35));
        c.add_path(&Yol::yuvarlak(kutu, 7.0, 7.0));
        c.fill_path(false);
        if buzdolabi {
            // Buzdolabında kutuda hediyelik mıknatıslar: nazar boncuğu, renkli harf, çilek.
            let miknatislar = [
                (MiknatisTuru::Nazar, 0, n(kutu.min_x() + 19.0, kutu.mid_y() - 1.0), 27.0_f32),
                (MiknatisTuru::Harf, 0, n(kutu.mid_x() + 1.0, kutu.mid_y() + 1.0), 27.0),
                (MiknatisTuru::Cilek, 0, n(kutu.max_x() - 18.0, kutu.mid_y() - 2.0), 26.0),
            ];
            for (tur, renk_no, merkez, uzun) in miknatislar {
                let (m, _, mb) = miknatis_ciz(tur, renk_no, olcek);
                let govde = tur.govde_boyutu();
                let s = uzun / govde.w.max(govde.h);
                let (w, h) = (mb.w * s, mb.h * s);
                c.draw_image(&m, d(merkez.x - w / 2.0, merkez.y - h / 2.0, w, h));
            }
        } else {
            let mut r = Rastgele::new(9);
            for i in 0..11 {
                let px = kutu.min_x() + 12.0 + (i % 6) as f32 * 11.0 + r.sayi(-2.0, 2.0);
                let py = kutu.min_y() + 11.0 + (i / 6) as f32 * 13.0 + r.sayi(-2.0, 2.0);
                let resim = mantar::raptiye(i, olcek, false);
                let s = 0.78;
                c.draw_image(
                    &resim,
                    d(px - RAPTIYE_BOYUTU.w * s / 2.0, py - RAPTIYE_BOYUTU.h * s / 2.0, RAPTIYE_BOYUTU.w * s, RAPTIYE_BOYUTU.h * s),
                );
            }
        }
        c.set_stroke_color(renk(0xFFFFFF, 0.8));
        c.set_line_width(1.2);
        c.add_path(&Yol::yuvarlak(kutu.ic(0.6, 0.6), 7.0, 7.0));
        c.stroke_path();
        c.set_fill_color(renk(0xFFFFFF, 0.3));
        c.fill_rect(d(kutu.min_x() + 6.0, kutu.max_y() - 9.0, kutu.w - 12.0, 3.0));
    });
    bolgeler.push((Malzeme::Raptiye, kutu));

    // 2–4. Not desteleri: küçük sarı, kare pembe, çizgili yaprak.
    let kucuk = yer(46.0, 46.0);
    deste(&mut c, kucuk, 0xFFE873, false);
    bolgeler.push((Malzeme::KucukNot, kucuk));
    let kare = yer(60.0, 60.0);
    deste(&mut c, kare, 0xFFB8CB, false);
    bolgeler.push((Malzeme::Not, kare));
    let yaprak = yer(50.0, 64.0);
    deste(&mut c, yaprak, 0xFDFDF8, true);
    bolgeler.push((Malzeme::Cizgili, yaprak));

    // 5. Polaroid destesi.
    let pol = yer(54.0, 64.0);
    golgeli(&mut c, |c| {
        for k in (0..3).rev() {
            let k = k as f32;
            let r = pol.kaydir(k * 1.2, k * -1.0);
            c.set_fill_color(renk(karistir(0xFBFAF6, 0x000000, k * 0.05), 1.0));
            c.fill_rect(r);
        }
        let ic = d(pol.min_x() + 4.0, pol.min_y() + 15.0, pol.w - 8.0, pol.h - 19.0);
        c.save_gstate();
        c.clip_to_rect(ic);
        c.draw_linear_gradient(
            &gradyan(&[renk(0x7C8796, 1.0), renk(0x3A3A40, 1.0)], &[0.0, 1.0]),
            n(ic.min_x(), ic.max_y()),
            n(ic.max_x(), ic.min_y()),
            GRADYAN_UZATMA,
        );
        c.restore_gstate();
    });
    bolgeler.push((Malzeme::Polaroid, pol));

    // 6. İp makarası.
    let makara = yer(46.0, 54.0);
    golgeli(&mut c, |c| {
        let govde = d(makara.min_x() + 7.0, makara.min_y() + 7.0, makara.w - 14.0, makara.h - 14.0);
        c.set_fill_color(renk(0xC9A877, 1.0));
        c.fill_rect(govde);
        c.set_stroke_color(renk(0x8E7247, 1.0));
        c.set_line_width(1.1);
        let mut y = govde.min_y() + 1.0;
        while y < govde.max_y() {
            c.move_to(n(govde.min_x(), y));
            c.add_line_to(n(govde.max_x(), y + 2.2));
            y += 2.6;
        }
        c.stroke_path();
        for kenar in [d(makara.min_x(), makara.min_y(), makara.w, 7.0), d(makara.min_x(), makara.max_y() - 7.0, makara.w, 7.0)] {
            c.set_fill_color(renk(0x8A5A30, 1.0));
            c.add_path(&Yol::yuvarlak(kenar, 2.0, 2.0));
            c.fill_path(false);
        }
        // Sarkan ip ucu
        c.set_stroke_color(renk(0x9C7F52, 1.0));
        c.set_line_width(1.6);
        c.move_to(n(govde.max_x(), govde.mid_y()));
        c.add_quad_curve_to(n(makara.max_x() + 5.0, makara.min_y() + 2.0), n(makara.max_x() + 7.0, govde.mid_y() - 4.0));
        c.stroke_path();
    });
    bolgeler.push((Malzeme::Ip, makara.ic(-4.0, 0.0)));

    // 7. Kıskaç.
    let kiskaclar = yer(40.0, 40.0);
    golgeli(&mut c, |c| {
        let (g, h) = (32.0_f32, 15.0_f32);
        let x0 = kiskaclar.min_x() + 4.0;
        let y0 = kiskaclar.min_y() + 2.0;
        let mut govde = Yol::new();
        govde.move_to(n(x0, y0));
        govde.add_line_to(n(x0 + g, y0));
        govde.add_line_to(n(x0 + g * 0.9, y0 + h));
        govde.add_line_to(n(x0 + g * 0.1, y0 + h));
        govde.close_subpath();
        c.set_stroke_color(renk(0xC9CDD2, 1.0));
        c.set_line_width(1.4);
        for yon in [-1.0_f32, 1.0] {
            c.move_to(n(x0 + g / 2.0 + yon * g * 0.3, y0 + h - 2.0));
            c.add_curve_to(
                n(x0 + g / 2.0 + yon * 2.0, y0 + h + 18.0),
                n(x0 + g / 2.0 + yon * g * 0.34, y0 + h + 9.0),
                n(x0 + g / 2.0 + yon * 5.0, y0 + h + 18.0),
            );
            c.stroke_path();
        }
        c.add_path(&govde);
        c.set_fill_color(renk(0x1D1D20, 1.0));
        c.fill_path(false);
    });
    bolgeler.push((Malzeme::Kiskac, kiskaclar));
    (c.resim(), bb, bolgeler)
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kisa_not_tabanda_kalir_uzun_not_uzar() {
        let kisa = not_duzeni("Süt al", None, NOT_BOYUTU, false);
        assert_eq!(kisa.boyut, NOT_BOYUTU);
        assert_eq!(kisa.font.point_size(), 24.0);
        let uzun = "Pazartesi sabahı markete uğra, ekmek, süt, peynir, zeytin ve domates al. ".repeat(6);
        let u = not_duzeni(&uzun, None, NOT_BOYUTU, false);
        assert!(u.boyut.h > NOT_BOYUTU.h);
        assert_eq!(u.font.point_size(), 14.0);
        assert!(yazi_olcusu(&uzun, &u.font, u.alan.w, None).h <= u.alan.h);
        let c = not_duzeni(&uzun, None, CIZGILI_BOYUTU, true);
        assert!(c.boyut.h > CIZGILI_BOYUTU.h);
        assert_eq!(c.satir, Some(SATIR_ARALIGI));
    }

    #[test]
    fn yapilacaklar_satirlari_ve_kutucuklar() {
        let liste = [-1, 1, 0];
        let d_ = not_duzeni("Başlık\nBir\nİki\nÜç", Some(&liste), NOT_BOYUTU, false);
        assert_eq!(d_.satirlar.len(), 4);
        assert!(d_.satirlar[0].kutu.is_none());
        assert_eq!(d_.satirlar[3].durum, 0);
        for s in &d_.satirlar[1..] {
            let k = s.kutu.unwrap();
            assert!(k.min_x() < s.alan.min_x() && k.max_y() <= s.alan.max_y() + 1.0);
        }
        let k = not_karti(Some("Başlık\nBir\nİki\nÜç"), 0, 1.0, None, false, Some(&liste), None);
        assert_eq!(k.kutucuklar.iter().map(|(i, _)| *i).collect::<Vec<_>>(), vec![1, 2, 3]);
        // Yazısız (düzenlenirken) kağıt aynı boyda ama kutucuksuz.
        let bos = not_karti(None, 0, 1.0, None, false, None, Some("Başlık\nBir\nİki\nÜç"));
        assert!(bos.kutucuklar.is_empty());
    }

    #[test]
    fn tutturma() {
        let k = not_karti(Some("a\nb"), 2, 1.0, None, false, Some(&[0, 1]), None);
        let yok = tuttur(k.clone(), Tutucu::Yok, 1.0);
        assert!(!yok.raptiyeli);
        assert_eq!(yok.raptiye, n(94.0, 94.0));
        let ip = tuttur(k.clone(), Tutucu::Ip, 1.0);
        assert_eq!(ip.raptiye, n(94.0, 188.0 - 14.0 + 62.0));
        assert!(ip.boyut.h >= ip.raptiye.y + 8.0);
        assert_eq!(ip.icerik, Some(Dikdortgen::boyuttan(NOT_BOYUTU)));
        assert_eq!(ip.kutucuklar.len(), 2);
        let kis = tuttur(k, Tutucu::Kiskac, 1.0);
        assert!(kis.raptiye.y > 188.0 && kis.boyut.h >= kis.raptiye.y + 8.0);
        assert_eq!(kis.resim.height(), kis.boyut.h.ceil() as u32);
    }

    #[test]
    fn foto_gorunumleri() {
        let foto = ornek_foto();
        assert_eq!((foto.width(), foto.height()), (720, 540));
        assert_eq!(varsayilan_foto_kutusu(Some(&foto), Stil::Polaroid), b(176.0, 132.0));
        assert_eq!(varsayilan_foto_kutusu(Some(&foto), Stil::Baski), b(230.0, 173.0));
        assert_eq!(varsayilan_foto_kutusu(None, Stil::YakaKarti), b(90.0, 100.0));
        let p = foto_karti(Some(&foto), "Boğaz", Stil::Polaroid, None, 1.0, 0);
        assert_eq!(p.boyut, b(176.0 + 22.0, 132.0 + 11.0 + 46.0));
        assert_eq!(polaroid_baslik_alani(b(176.0, 132.0)), d(10.0, 5.0, 178.0, 37.0));
        let y = foto_karti(None, "", Stil::YakaKarti, None, 1.0, 3);
        assert_eq!(y.boyut, b(150.0, 214.0));
        // Askı yuvası delik, köşesinin dışı dolu.
        assert_eq!(resim::piksel(&y.resim, 75, 17).3, 0);
        assert_eq!(resim::piksel(&y.resim, 55, 17).3, 255);
    }

    #[test]
    fn cikartma() {
        let cik = ornek_cikartma();
        let foto = ornek_foto();
        assert!(seffaf_mi(&cik));
        assert!(!seffaf_mi(&foto));
        assert!(!kenari_acik_mi(&cik));
        let kenar = cikartma_kenari(&cik);
        assert_eq!((kenar.width(), kenar.height()), (694, 694));
        // Kalbin dışında beyaz kenar, köşede boşluk.
        assert_eq!(resim::piksel(&kenar, 0, 0).3, 0);
        let u = ust_nokta(&cik, d(0.0, 0.0, 190.0, 190.0));
        assert!(u.x > 95.0 && u.x < 135.0 && u.y > 150.0);
        let k = foto_karti(Some(&kenar), "", Stil::Cikartma, None, 1.0, 0);
        assert!(k.seffaf && k.icerik.is_some());
        assert!(tek_raptiye().seffaf);
    }

    #[test]
    fn raf_ve_cep() {
        let (r, bb, bolgeler) = malzeme_rafi(1.0, false);
        assert_eq!(bb, b(520.0, 104.0));
        assert_eq!((r.width(), r.height()), (520, 104));
        assert_eq!(bolgeler.len(), 7);
        assert_eq!(bolgeler[0], (Malzeme::Raptiye, d(18.0, 22.0, 78.0, 46.0)));
        assert_eq!(bolgeler[5], (Malzeme::Ip, d(372.0, 22.0, 54.0, 54.0)));
        let c = cep(2.0, true);
        assert_eq!((c.width(), c.height()), (380, 276));
    }
}
