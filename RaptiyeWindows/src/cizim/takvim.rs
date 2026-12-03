//! Yaprak takvimin çizimi (Takvim.swift'teki MantarCizici.takvimSayfasi ve takvimKarti): eski gazete kâğıdı gibi
//! yaprak, bordo mukavva arkalık, altın yaldızlı çerçeve, asma deliği, yaprak destesi ve yırtık cilt şeridi.
//! Yerleşim Mac sürümündeki sabit konumlarla aynıdır; yalnızca gömülü fontların ölçüleri farklı olduğu yerlerde ayarlandı.

use super::*;
use crate::takvim::TakvimGunu;

pub const TAKVIM_BOYUTU: Boyut = b(204.0, 300.0);
/// En üstteki yaprağın arkalık üzerindeki yeri.
pub const TAKVIM_SAYFA_ALANI: Dikdortgen = d(13.0, 12.0, 178.0, 214.0);

const MUREKKEP_KOYU: u32 = 0x221D18;
const TAKVIM_KIRMIZISI: u32 = 0xB3261E;
/// Büyük gün numarasının taban çizgisi (Mac'teki yaprakta ölçüldü).
const GUN_TABANI: f32 = 111.5;

/// Copperplate-Bold'un yerine geçen Marcellus SC daha ince: başlıklarda biraz daha kalın basılır.
fn copperplate_kalin(boy: f32) -> Font {
    Font { sahte_kalin: 0.055, ..font("Copperplate-Bold", boy) }
}

/// Gazete kâğıdına basılmış gibi: hafif kayık baskı (renk ayrımı) ve mürekkep. Ortalı, dikey ortalı.
fn basili(c: &mut Baglam, metin: &str, alan: Dikdortgen, f: &Font, r: u32) {
    yaz(c, metin, alan.kaydir(0.5, -0.4), f, r, 0.22, Hizalama::Orta, true, None, false);
    yaz(c, metin, alan, f, r, 0.9, Hizalama::Orta, true, None, false);
}

/// `yaz(.., dikey_ortala: true)` ile tek satır yazılınca taban çizgisinin y'si (yazi.rs'deki dizginin aynısı).
fn tek_satir_tabani(alan: Dikdortgen, f: &Font) -> f32 {
    let o = f.olculer();
    let (ust_boy, alt_boy) = (o.ascender, -o.descender);
    let satir_h = ((ust_boy + alt_boy + o.leading) * 0.9).max(1.0);
    let h = satir_h.ceil();
    let ust = if h < alan.h { alan.y + (alan.h - h) / 2.0 + h + 2.0 } else { alan.max_y() };
    ust - ((satir_h - (ust_boy + alt_boy)) / 2.0 + ust_boy)
}

/// "✦" (dört köşeli yıldız): içe kavisli kenarlı, `r` yarıçaplı. Sistem fontlarına bağlı kalmasın diye yol olarak çizilir.
fn yildiz_yolu(m: Nokta, r: f32) -> Yol {
    let mut y = Yol::new();
    let k = r * 0.16;
    y.move_to(n(m.x, m.y + r));
    y.add_quad_curve_to(n(m.x + r, m.y), n(m.x + k, m.y + k));
    y.add_quad_curve_to(n(m.x, m.y - r), n(m.x + k, m.y - k));
    y.add_quad_curve_to(n(m.x - r, m.y), n(m.x - k, m.y - k));
    y.add_quad_curve_to(n(m.x, m.y + r), n(m.x - k, m.y + k));
    y.close_subpath();
    y
}

/// "✦ METİN ✦" gibi iki yanı yıldızlı, ortalı tek satır (Mac'te ✦ fonttan gelir). `bosluk`: yıldızla yazı arasındaki boşluk sayısı.
#[allow(clippy::too_many_arguments)]
fn yildizli_yaz(c: &mut Baglam, metin: &str, alan: Dikdortgen, f: &Font, r: u32, alfa: f32, bosluk: f32) {
    yaz(c, metin, alan, f, r, alfa, Hizalama::Orta, true, None, false);
    let w = tek_satir_genisligi(metin, f);
    let o = f.olculer();
    let taban = tek_satir_tabani(alan, f);
    let yaricap = f.boy * 0.43;
    let ara = bosluk * f.boy * 0.27 + f.boy * 0.06 + yaricap;
    let my = taban + o.cap_height * 0.5;
    c.save_gstate();
    c.set_fill_color(renk(r, alfa));
    for yon in [-1.0_f32, 1.0] {
        let mx = alan.mid_x() + yon * (w / 2.0 + ara);
        c.add_path(&yildiz_yolu(n(mx, my), yaricap));
    }
    c.fill_path(false);
    c.restore_gstate();
}

/// Takvimin tek yaprağı (TAKVIM_SAYFA_ALANI boyunda): eski gazete kâğıdı gibi sarımsı, büyük gün numarası, hafta günü, günün sözü.
pub fn takvim_sayfasi(g: &TakvimGunu, olcek: f32) -> Resim {
    let bb = TAKVIM_SAYFA_ALANI.boyut();
    let mut c = Baglam::new(bb, olcek);
    let tum = Dikdortgen::boyuttan(bb);
    // Gazete kâğıdı: sarımsı, kenarlara doğru biraz daha eskimiş, lifli.
    c.draw_linear_gradient(
        &gradyan(&[renk(0xF4EDD9, 1.0), renk(0xEDE3C9, 1.0)], &[0.0, 1.0]),
        n(0.0, bb.h),
        n(bb.w, 0.0),
        GRADYAN_UZATMA,
    );
    greni_uygula(&mut c, tum, 0.16);
    let mut r = Rastgele::new((g.yil * 400 + g.yilin_gunu) as u64);
    for _ in 0..26 {
        c.set_stroke_color(renk(0x9C8B6A, r.sayi(0.08, 0.2)));
        c.set_line_width(r.sayi(0.3, 0.6));
        let p = n(r.sayi(0.0, bb.w), r.sayi(0.0, bb.h));
        c.move_to(p);
        c.add_line_to(n(p.x + r.sayi(-6.0, 6.0), p.y + r.sayi(-3.0, 3.0)));
        c.stroke_path();
    }
    let m = n(bb.w / 2.0, bb.h / 2.0);
    c.draw_radial_gradient(
        &gradyan(&[renk(0x8C6A2E, 0.0), renk(0x8C6A2E, 0.14)], &[0.6, 1.0]),
        m,
        0.0,
        m,
        bb.w.hypot(bb.h) / 2.0,
        GRADYAN_UZATMA,
    );

    let ana_renk = if g.kirmizi { TAKVIM_KIRMIZISI } else { MUREKKEP_KOYU };
    let h = bb.h;
    // Yerleşim üstten aşağı: başlık, çizgiler, küçük bilgi, büyük gün, hafta günü, özel gün, Hicrî, söz, güneş.
    basili(
        &mut c,
        &format!("{} {}", g.ay_adi, g.yil),
        d(6.0, h - 25.0, bb.w - 12.0, 19.0),
        &copperplate_kalin(14.5),
        MUREKKEP_KOYU,
    );
    c.set_fill_color(renk(MUREKKEP_KOYU, 0.75));
    c.fill_rect(d(10.0, h - 29.0, bb.w - 20.0, 0.9));
    c.fill_rect(d(10.0, h - 31.5, bb.w - 20.0, 0.4));
    let kucuk = font("BodoniSvtyTwoITCTT-Book", 8.0);
    let kucuk_alan = |x: f32| d(x, h - 43.0, 80.0, 10.0);
    yaz(&mut c, &format!("Yılın {}. günü", g.yilin_gunu), kucuk_alan(11.0), &kucuk, MUREKKEP_KOYU, 0.8, Hizalama::Sol, false, None, false);
    yaz(&mut c, &format!("Kalan {} gün", g.kalan_gun), kucuk_alan(bb.w - 91.0), &kucuk, MUREKKEP_KOYU, 0.8, Hizalama::Sag, false, None, false);
    // Büyük gün numarası. Mac'teki Bodoni 72'nin yerine geçen Abril Fatface'in satır yüksekliği daha büyük olduğundan
    // alan, rakam Mac'tekiyle aynı yere (taban yaprağın altından 111.5 pt) otursun diye kaydırılır.
    let f = font("BodoniSvtyTwoITCTT-Bold", 76.0);
    let alan = d(0.0, 94.0, bb.w, 80.0);
    basili(&mut c, &g.gun.to_string(), alan.kaydir(0.0, GUN_TABANI - tek_satir_tabani(alan, &f)), &f, ana_renk);
    // Hafta günü
    basili(&mut c, g.hafta_gunu, d(6.0, 78.0, bb.w - 12.0, 17.0), &font("BodoniSvtyTwoITCTT-Bold", 13.5), ana_renk);
    let mut y: f32 = 78.0;
    if let Some(ozel) = &g.ozel_gun {
        y -= 11.0;
        let alan = d(8.0, y, bb.w - 16.0, 11.0);
        let f = sigan(ozel, "BodoniSvtyTwoITCTT-BookIta", alan.boyut(), 9.0, 6.5);
        yaz(&mut c, ozel, alan, &f, ana_renk, 0.9, Hizalama::Orta, true, None, false);
    }
    y -= 10.0;
    yaz(
        &mut c,
        &g.hicri,
        d(8.0, y, bb.w - 16.0, 10.0),
        &font("BodoniSvtyTwoITCTT-Book", 7.5),
        MUREKKEP_KOYU,
        0.75,
        Hizalama::Orta,
        true,
        None,
        false,
    );
    // Günün sözü
    let cizgi = (y - 3.0).min(55.0);
    c.set_fill_color(renk(MUREKKEP_KOYU, 0.6));
    c.fill_rect(d(30.0, cizgi, bb.w - 60.0, 0.6));
    yildizli_yaz(&mut c, "GÜNÜN SÖZÜ", d(8.0, cizgi - 10.0, bb.w - 16.0, 9.0), &Font { sahte_kalin: 0.03, ..font("Copperplate", 6.5) }, MUREKKEP_KOYU, 0.8, 1.0);
    let soz_alani = d(10.0, 14.0, bb.w - 20.0, cizgi - 10.0 - 14.0 - 1.0);
    let f = sigan(g.soz, "BodoniSvtyTwoITCTT-BookIta", soz_alani.boyut(), 11.0, 7.0);
    yaz(&mut c, g.soz, soz_alani, &f, MUREKKEP_KOYU, 0.9, Hizalama::Orta, true, None, false);
    // Güneş saatleri
    if let Some(gunes) = &g.gunes {
        yaz(
            &mut c,
            &format!("Güneş doğuşu {}  ·  batışı {}  ({})", gunes.dogus, gunes.batis, g.sehir),
            d(6.0, 3.0, bb.w - 12.0, 10.0),
            &font("BodoniSvtyTwoITCTT-Book", 6.8),
            MUREKKEP_KOYU,
            0.7,
            Hizalama::Orta,
            true,
            None,
            false,
        );
    }
    c.resim()
}

/// Yaprak takvim: bordo mukavva arkalık, altın yaldızlı başlık, üstte asma deliği (raptiye noktası);
/// altında yaprak destesi ve en üst yaprak.
pub fn takvim_karti(g: &TakvimGunu, olcek: f32) -> Kart {
    let bb = TAKVIM_BOYUTU;
    let mut c = Baglam::new(bb, olcek);
    let tum = Dikdortgen::boyuttan(bb);
    c.save_gstate();
    c.add_path(&Yol::yuvarlak(tum, 6.0, 6.0));
    c.clip(false);
    c.draw_linear_gradient(
        &gradyan(&[renk(0x8E2629, 1.0), renk(0x6A1719, 1.0)], &[0.0, 1.0]),
        n(0.0, bb.h),
        n(bb.w, 0.0),
        GRADYAN_UZATMA,
    );
    // Mukavva dokusu: ince çapraz çizgiler
    c.set_stroke_color(renk(0x000000, 0.06));
    c.set_line_width(0.5);
    let mut x = -bb.h;
    while x < bb.w {
        c.move_to(n(x, 0.0));
        c.add_line_to(n(x + bb.h, bb.h));
        x += 3.0;
    }
    c.stroke_path();
    greni_uygula(&mut c, tum, 0.12);
    c.restore_gstate();
    // Altın yaldızlı çift çerçeve ve başlık
    let altin: u32 = 0xD4AF5A;
    c.set_stroke_color(renk(altin, 0.9));
    c.set_line_width(1.2);
    c.add_path(&Yol::yuvarlak(tum.ic(5.0, 5.0), 4.0, 4.0));
    c.stroke_path();
    c.set_line_width(0.5);
    c.add_path(&Yol::yuvarlak(tum.ic(7.5, 7.5), 3.0, 3.0));
    c.stroke_path();
    yildizli_yaz(&mut c, "YAPRAK TAKVİM", d(10.0, bb.h - 54.0, bb.w - 20.0, 16.0), &copperplate_kalin(11.5), altin, 0.95, 2.0);
    yaz(
        &mut c,
        &g.yil.to_string(),
        d(10.0, bb.h - 70.0, bb.w - 20.0, 15.0),
        &copperplate_kalin(12.0),
        altin,
        0.95,
        Hizalama::Orta,
        true,
        None,
        false,
    );
    // Asma deliği: yaldızlı kuşgözü
    let delik = n(bb.w / 2.0, bb.h - 16.0);
    c.set_fill_color(renk(altin, 1.0));
    c.fill_ellipse_in(d(delik.x - 6.0, delik.y - 6.0, 12.0, 12.0));
    c.set_fill_color(renk(0x2A0D0E, 1.0));
    c.fill_ellipse_in(d(delik.x - 3.2, delik.y - 3.2, 6.4, 6.4));

    // Yaprak destesi: alt ve sağ kenarlarda yaprakların kalınlığı görünür.
    let sayfa = TAKVIM_SAYFA_ALANI;
    c.save_gstate();
    c.set_shadow(1.0, -2.0, 3.0, renk(0x000000, 0.45));
    c.set_fill_color(renk(0xE2D6B8, 1.0));
    c.fill_rect(sayfa.kaydir(1.6, -2.4));
    c.restore_gstate();
    for k in (1..=5).rev() {
        let k = k as f32;
        c.set_fill_color(renk(karistir(0xEFE6CE, 0x000000, k * 0.035), 1.0));
        c.fill_rect(sayfa.kaydir(k * 0.32, -k * 0.48));
    }
    c.draw_image(&takvim_sayfasi(g, olcek), sayfa);
    // Üstte yaprakların tutturulduğu siyah şerit ve önceki günlerden kalan yırtık kâğıt parçaları.
    let serit = d(sayfa.min_x() - 1.0, sayfa.max_y() - 1.0, sayfa.w + 2.0, 9.0);
    let mut r = Rastgele::new((g.yilin_gunu * 13 + 5) as u64);
    let mut parcalar = Yol::new();
    parcalar.move_to(n(serit.min_x(), serit.min_y() + 1.0));
    let mut px = serit.min_x();
    while px < serit.max_x() {
        px += r.sayi(2.0, 7.0);
        parcalar.add_line_to(n(px.min(serit.max_x()), serit.min_y() - r.sayi(0.0, 3.5)));
    }
    parcalar.add_line_to(n(serit.max_x(), serit.min_y() + 1.0));
    parcalar.close_subpath();
    c.add_path(&parcalar);
    c.set_fill_color(renk(0xF1E9D4, 1.0));
    c.fill_path(false);
    c.save_gstate();
    c.set_shadow(0.0, -1.0, 1.5, renk(0x000000, 0.5));
    c.set_fill_color(renk(0x1C1716, 1.0));
    c.fill_rect(serit);
    c.restore_gstate();
    c.set_fill_color(renk(0xFFFFFF, 0.12));
    c.fill_rect(d(serit.min_x(), serit.max_y() - 1.5, serit.w, 1.5));
    Kart::new(c.resim(), bb, delik)
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::takvim::TakvimSehri;

    #[test]
    fn kart_olculeri() {
        let t = chrono::NaiveDate::from_ymd_opt(2026, 5, 19).unwrap();
        let g = TakvimGunu::utc_farkiyla(t, TakvimSehri::Istanbul, 3 * 3600);
        let k = takvim_karti(&g, 2.0);
        assert_eq!((k.resim.width(), k.resim.height()), (408, 600));
        assert_eq!(k.raptiye, n(102.0, 284.0));
        let s = takvim_sayfasi(&g, 1.5);
        assert_eq!((s.width(), s.height()), (267, 321));
    }
}
