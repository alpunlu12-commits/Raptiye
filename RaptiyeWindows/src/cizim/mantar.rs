//! MantarCizici'nin mantar dokusu, ahşap çerçeve, buzdolabı kapısı, raptiye, yuvarlak mıknatıs,
//! tutucu gölgesi ve uygulama ikonu. İmzalar sabittir, değiştirilmez.
//!
//! Mac'te gürültü katmanları Core Image ile (GPU) üretiliyordu. Burada aynı görünüm CPU'da, doğrudan piksel
//! döngüleriyle üretilir (satırlar iş parçacıklarına bölünür): ekran boyunda mantar, Baglam üzerinden gitseydi
//! saniyelerce sürerdi. Core Image'ın `CIRandomGenerator` + `CIColorControls` çıktısı taklit edilir: her pikselin
//! alfası da rastgeledir ve gri değer doğrusal uzayda kontrastlanıp sRGB'ye çevrilir (katmanlar bu yüzden ortalamada
//! açar; düz gri gürültü kullanılsaydı mantar Mac'tekinden koyu ve düz çıkardı).
//! Kırıntılar, gözenekler ve iri taneler küçük bir alan-kaplama taramacısıyla (font-rs usulü) doğrudan piksele çizilir.
use super::*;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

pub const RAPTIYE_BOYUTU: Boyut = b(44.0, 44.0);
pub const RAPTIYE_RENKLERI: [(&str, u32); 7] = [
    ("Kırmızı", 0xE53935), ("Mavi", 0x1E88E5), ("Yeşil", 0x43A047), ("Sarı", 0xFDD835),
    ("Turuncu", 0xFB8C00), ("Mor", 0x8E24AA), ("Beyaz", 0xF2F2F2),
];
pub const CERCEVE_KALINLIGI: f32 = 18.0;

// MARK: - Mantar

#[derive(Clone, Copy)]
struct Ton {
    taban: u32,
    acik: u32,
    koyu: u32,
    gozenek: u32,
}

const TONLAR: [Ton; 3] = [
    Ton { taban: 0xCB9A63, acik: 0xEDCB9A, koyu: 0x9E6B3F, gozenek: 0x5E3B1E },
    Ton { taban: 0xB5824F, acik: 0xD9AC75, koyu: 0x845530, gozenek: 0x45280F },
    Ton { taban: 0x8F603A, acik: 0xB4844F, koyu: 0x633F21, gozenek: 0x2F1B0B },
];

/// MantarCizici.mantar(boyut:olcek:ton:tohum:cerceveUst:iri:)
///
/// Preslenmiş mantar levhası: renkli lekeler, açık ve koyu kırıntılar, gözenekler, ince gren.
/// `cerceve_ust` verilirse ahşap çerçeve de aynı resme çizilir (Mac'te menü çubuğunun yüksekliği; Windows'ta 0).
/// Ekran boyunda üretildiği için arka planda (ana iş parçacığı dışında) çağrılabilir.
pub fn mantar(boyut: Boyut, olcek: f32, ton: usize, tohum: u64, cerceve_ust: Option<f32>, iri: bool) -> Resim {
    let t = TONLAR[ton.min(TONLAR.len() - 1)];
    let (w, h) = (boyut.w, boyut.h);
    let mut c = Baglam::new(boyut, olcek);
    let (pw, ph) = (c.piksel.width() as usize, c.piksel.height() as usize);
    let (hw, hh) = (w * olcek, h * olcek);
    let mut r = Rastgele::new(tohum);
    let ns = tohum.wrapping_mul(0xA24B_AED4_963E_E407);

    // 0 + 1. Taban rengi ve büyük, yumuşak lekeler (soft light, %55): levha hiçbir yerde tek renk değildir.
    {
        let leke = ci_gurultu(((w / 26.0) as usize).max(2), ((h / 26.0) as usize).max(2), 1.2, 1.1, ns ^ 0x11);
        let ol = Ornekleyici::new(&leke, pw, ph, hw, hh, false);
        let taban = rgb(t.taban);
        paralel(c.piksel.data_mut(), pw * 4, |y0, blok| {
            let mut tm = ol.tampon();
            for (j, satir) in blok.chunks_exact_mut(pw * 4).enumerate() {
                ol.satir(y0 + j, &mut tm);
                for (x, p) in satir.chunks_exact_mut(4).enumerate() {
                    let mut k = taban;
                    let (cs, a) = ol.deger(x, &tm);
                    if a > 0.0 {
                        let s = 0.55 * a;
                        for i in 0..3 {
                            k[i] += s * (yumusak_isik(k[i], cs) - k[i]);
                        }
                    }
                    yaz_px(p, k);
                }
            }
        });
    }
    for _ in 0..((w * h / 22_000.0) as usize) {
        let m = n(r.sayi(-40.0, w + 40.0), r.sayi(-40.0, h + 40.0));
        let yaricap = r.sayi(24.0, 90.0);
        let (renk_h, alfa) = if r.sayi(0.0, 1.0) < 0.5 { (t.koyu, r.sayi(0.05, 0.14)) } else { (t.acik, r.sayi(0.05, 0.12)) };
        leke_ciz(c.piksel.data_mut(), pw, ph, m.x * olcek, ph as f32 - m.y * olcek, yaricap * olcek, rgb(renk_h), alfa);
    }

    // İri taneli mantar: koyu zeminde sık, köşeli kırıntılar (aralarındaki boşluklar koyu kalır).
    if iri {
        iri_kirintilar(&mut c, boyut, t, &mut r);
    }

    // 2. Sık taneler: farklı iriliklerde gürültü katmanları üst üste (overlay; Mac'te düşük kaliteli büyütme).
    {
        let katlar: [(f32, f32); 2] = if iri { [(6.5, 0.35), (2.2, 0.3)] } else { [(3.4, 0.5), (1.7, 0.42)] };
        let g1 = ci_gurultu(((w / katlar[0].0) as usize).max(2), ((h / katlar[0].0) as usize).max(2), 0.0, 1.7, ns ^ 0x22);
        let g2 = ci_gurultu(((w / katlar[1].0) as usize).max(2), ((h / katlar[1].0) as usize).max(2), 0.0, 1.7, ns ^ 0x33);
        let o1 = Ornekleyici::new(&g1, pw, ph, hw, hh, false);
        let o2 = Ornekleyici::new(&g2, pw, ph, hw, hh, false);
        let (a1, a2) = (katlar[0].1, katlar[1].1);
        paralel(c.piksel.data_mut(), pw * 4, |y0, blok| {
            let (mut t1, mut t2) = (o1.tampon(), o2.tampon());
            for (j, satir) in blok.chunks_exact_mut(pw * 4).enumerate() {
                o1.satir(y0 + j, &mut t1);
                o2.satir(y0 + j, &mut t2);
                for (x, p) in satir.chunks_exact_mut(4).enumerate() {
                    let mut k = oku_px(p);
                    ortu_uygula(&mut k, o1.deger(x, &t1), a1);
                    ortu_uygula(&mut k, o2.deger(x, &t2), a2);
                    yaz_px(p, k);
                }
            }
        });
    }

    // 3. Kırıntılar: çoğu küçük, bazıları iri; açık ve koyu. 4. Gözenekler: seyrek, koyu, düzensiz.
    {
        let mut tr = Tarayici::default();
        let (acik, koyu, gozenek) = (rgb(t.acik), rgb(t.koyu), rgb(t.gozenek));
        let veri = c.piksel.data_mut();
        for i in 0..((w * h / 60.0) as usize) {
            let (x, y) = (r.sayi(0.0, w), r.sayi(0.0, h));
            let s = r.sayi(0.0, 1.0).powf(2.4) * 2.8 + 0.45;
            let (k, a) = if i % 3 != 0 { (acik, r.sayi(0.16, 0.5)) } else { (koyu, r.sayi(0.22, 0.55)) };
            let (ew, eh) = (s * r.sayi(0.6, 1.5), s * r.sayi(0.6, 1.5));
            tr.elips(veri, pw, ph, olcek, d(x, y, ew, eh), k, a);
        }
        for _ in 0..((w * h / 1100.0) as usize) {
            let (x, y, s) = (r.sayi(0.0, w), r.sayi(0.0, h), r.sayi(0.7, 2.2));
            let a = r.sayi(0.3, 0.65);
            let (ew, eh) = (s * r.sayi(0.8, 1.7), s * r.sayi(0.6, 1.2));
            tr.elips(veri, pw, ph, olcek, d(x, y, ew, eh), gozenek, a);
        }
    }

    // 5. İnce gren (overlay, %22). 6. Işık: üstten hafif aydınlık, kenarlara doğru kararma.
    {
        let gren = ci_gurultu((w as usize).max(1), (h as usize).max(1), 0.5, 1.1, ns ^ 0x44);
        let ol = Ornekleyici::new(&gren, pw, ph, hw, hh, false);
        let (mx, my) = (hw / 2.0, ph as f32 - hh / 2.0);
        let yr = w.hypot(h) / 2.0 * olcek;
        paralel(c.piksel.data_mut(), pw * 4, |y0, blok| {
            let mut tm = ol.tampon();
            for (j, satir) in blok.chunks_exact_mut(pw * 4).enumerate() {
                let py = y0 + j;
                ol.satir(py, &mut tm);
                // Dikey gradyan: üstte beyaz %7, ortada saydam, altta siyah %7 (renkler önceden çarpılmadan karışır).
                let yy = (ph as f32 - (py as f32 + 0.5)) / olcek;
                let tt = (1.0 - yy / h).clamp(0.0, 1.0);
                let (lr, la) = if tt <= 0.5 { (1.0, 0.07 * (1.0 - 2.0 * tt)) } else { let s = 2.0 * tt - 1.0; (1.0 - s, 0.07 * s) };
                let dy = py as f32 + 0.5 - my;
                for (x, p) in satir.chunks_exact_mut(4).enumerate() {
                    let mut k = oku_px(p);
                    ortu_uygula(&mut k, ol.deger(x, &tm), 0.22);
                    for v in k.iter_mut() {
                        *v = *v * (1.0 - la) + lr * la;
                    }
                    let dd = (x as f32 + 0.5 - mx).hypot(dy) / yr;
                    if dd > 0.55 && dd <= 1.0 {
                        let va = 0.2 * (dd - 0.55) / 0.45;
                        for v in k.iter_mut() {
                            *v *= 1.0 - va;
                        }
                    }
                    yaz_px(p, k);
                }
            }
        });
    }
    if let Some(ust) = cerceve_ust {
        cerceve_ciz(&mut c, boyut, ust);
    }
    c.resim()
}

fn iri_kirintilar(c: &mut Baglam, boyut: Boyut, t: Ton, r: &mut Rastgele) {
    let (w, h) = (boyut.w, boyut.h);
    let olcek = c.olcek;
    let (pw, ph) = (c.piksel.width() as usize, c.piksel.height() as usize);
    let zemin = rgb(karistir(t.koyu, 0x000000, 0.25));
    paralel(c.piksel.data_mut(), pw * 4, |_, blok| {
        for p in blok.chunks_exact_mut(4) {
            let mut k = oku_px(p);
            for i in 0..3 {
                k[i] = k[i] * 0.45 + zemin[i] * 0.55;
            }
            yaz_px(p, k);
        }
    });
    let sayi = (w * h / 13.0) as usize;
    // Önce bütün kırıntılar (aynı rastgele sırayla) üretilir, sonra yatay şeritler halinde paralel taranır:
    // her şerit kırıntıları aynı sırayla çizdiği için sonuç tek iş parçacığındakiyle aynıdır.
    let mut kirintilar: Vec<Kirinti> = Vec::with_capacity(sayi);
    let ust = ph as f32;
    for _ in 0..sayi {
        let m = n(r.sayi(-4.0, w + 4.0), r.sayi(-4.0, h + 4.0));
        let yaricap = r.sayi(1.5, 4.2);
        let kose = 5 + r.sayi(0.0, 3.0) as usize;
        let mut k = Kirinti { n: kose as u8, nok: [(0.0, 0.0); 8], renk: [0.0; 3], alfa: 0.0, y0: f32::MAX, y1: f32::MIN };
        for i in 0..kose {
            let a = i as f32 / kose as f32 * 2.0 * std::f32::consts::PI + r.sayi(-0.3, 0.3);
            let rr = yaricap * r.sayi(0.6, 1.15);
            let p = ((m.x + a.cos() * rr) * olcek, ust - (m.y + a.sin() * rr) * olcek);
            k.nok[i] = p;
            k.y0 = k.y0.min(p.1);
            k.y1 = k.y1.max(p.1);
        }
        let aydinlik = r.sayi(0.0, 1.0);
        let ton = if aydinlik < 0.18 {
            karistir(t.koyu, t.taban, r.sayi(0.0, 0.6))
        } else if aydinlik < 0.75 {
            karistir(t.taban, t.acik, r.sayi(0.0, 0.7))
        } else {
            karistir(t.acik, 0xFFFFFF, r.sayi(0.0, 0.25))
        };
        k.renk = rgb(ton);
        k.alfa = r.sayi(0.75, 1.0);
        kirintilar.push(k);
    }
    let kirintilar = &kirintilar;
    paralel(c.piksel.data_mut(), pw * 4, |y0, blok| {
        let satirlar = blok.len() / (pw * 4);
        let (s0, s1) = (y0 as f32, (y0 + satirlar) as f32);
        let mut tr = Tarayici::default();
        for k in kirintilar.iter() {
            if k.y1 <= s0 || k.y0 >= s1 {
                continue;
            }
            tr.cokgen_serit(blok, pw, y0, satirlar, &k.nok[..k.n as usize], k.renk, k.alfa);
        }
    });
}

struct Kirinti {
    n: u8,
    nok: [(f32, f32); 8],
    renk: [f32; 3],
    alfa: f32,
    y0: f32,
    y1: f32,
}

// MARK: - Ahşap çerçeve

/// Damar dalgasının en büyük fazı (Mac'teki değer aynen; 2π değil).
#[allow(clippy::approx_constant)]
const DAMAR_FAZI: f32 = 6.28;

/// Ekranın kenarlarını saran, köşeleri 45° birleşen ahşap çerçeve; ortası şeffaf.
/// `ust`: Mac'te menü çubuğunun yüksekliği (üst çıta onun altında biter, arkası da ahşapla dolar). Windows'ta 0.
fn cerceve_ciz(c: &mut Baglam, boyut: Boyut, ust: f32) {
    let k = CERCEVE_KALINLIGI;
    let (w, h) = (boyut.w, boyut.h);
    let olcek = c.olcek;
    let dis = Dikdortgen::boyuttan(boyut);
    let ic = d(k, k, w - 2.0 * k, h - ust - 2.0 * k);
    if ic.w <= 0.0 || ic.h <= 0.0 {
        return;
    }

    // 1. Çerçevenin mantara düşen gölgesi (ic'e kırpılmış halkanın gölgesi; analitik Gauss).
    ic_golge_dikdortgen(&mut c.piksel, olcek, ic, (0.0, -2.0), 12.0, 0.6);

    // 2. Dört çıta.
    let parcalar: [([Nokta; 4], bool, Nokta, Nokta); 4] = [
        ([n(dis.min_x(), dis.min_y()), n(dis.max_x(), dis.min_y()), n(ic.max_x(), ic.min_y()), n(ic.min_x(), ic.min_y())],
            true, n(0.0, dis.min_y()), n(0.0, ic.min_y())),
        ([n(dis.min_x(), dis.max_y()), n(ic.min_x(), ic.max_y()), n(ic.max_x(), ic.max_y()), n(dis.max_x(), dis.max_y())],
            true, n(0.0, dis.max_y()), n(0.0, ic.max_y())),
        ([n(dis.min_x(), dis.min_y()), n(ic.min_x(), ic.min_y()), n(ic.min_x(), ic.max_y()), n(dis.min_x(), dis.max_y())],
            false, n(dis.min_x(), 0.0), n(ic.min_x(), 0.0)),
        ([n(dis.max_x(), dis.min_y()), n(dis.max_x(), dis.max_y()), n(ic.max_x(), ic.max_y()), n(ic.max_x(), ic.min_y())],
            false, n(dis.max_x(), 0.0), n(ic.max_x(), 0.0)),
    ];
    let mut r = Rastgele::new(31);
    for (noktalar, yatay, dis_kenar, ic_kenar) in parcalar {
        let mut yol = Yol::new();
        yol.add_lines(&noktalar);
        yol.close_subpath();
        let kutu = noktalarin_kutusu(&noktalar);
        // Çıta kendi küçük katmanında çizilir (tam ekran kırpma maskesi ve gradyan yerine).
        bolgede_ciz(&mut c.piksel, olcek, kutu.ic(-1.0, -1.0), |s| {
            s.add_path(&yol);
            s.clip(false);
            s.set_fill_color(renk(0x8A5A30, 1.0));
            s.fill_rect(kutu);
            // Damarlar: çıta boyunca hafif dalgalanan ince çizgiler.
            let uzunluk = if yatay { kutu.w } else { kutu.h };
            let enine = if yatay { kutu.h } else { kutu.w };
            let mut konum = 0.0f32;
            while konum < enine {
                let mut dalga = Yol::new();
                let (f1, f2) = (r.sayi(0.003, 0.01), r.sayi(0.02, 0.05));
                let (g1, g2, faz) = (r.sayi(0.5, 2.4), r.sayi(0.1, 0.6), r.sayi(0.0, DAMAR_FAZI));
                let mut tt = 0.0f32;
                while tt <= uzunluk + 12.0 {
                    let sapma = konum + g1 * (tt * f1 + faz).sin() + g2 * (tt * f2 + faz * 1.7).sin();
                    let p = if yatay { n(kutu.x + tt, kutu.y + sapma) } else { n(kutu.x + sapma, kutu.y + tt) };
                    if tt == 0.0 {
                        dalga.move_to(p);
                    } else {
                        dalga.add_line_to(p);
                    }
                    tt += 12.0;
                }
                s.add_path(&dalga);
                let renk_h = if r.sayi(0.0, 1.0) < 0.5 { 0x6B4220 } else { 0xA87545 };
                s.set_stroke_color(renk(renk_h, r.sayi(0.25, 0.7)));
                s.set_line_width(r.sayi(0.4, 1.6));
                s.stroke_path();
                konum += r.sayi(1.2, 3.2);
            }
            // Yuvarlak profil: dış kenar koyu, ortası parlak, iç kenara doğru gölge.
            s.draw_linear_gradient(
                &gradyan(
                    &[renk(0x000000, 0.3), renk(0xFFFFFF, 0.16), renk(0xFFFFFF, 0.03), renk(0x000000, 0.4)],
                    &[0.0, 0.18, 0.6, 1.0],
                ),
                dis_kenar,
                ic_kenar,
                GRADYAN_UZATMA,
            );
        });
    }
    // Köşe birleşimleri ve iç kenar çizgisi.
    c.save_gstate();
    c.set_stroke_color(renk(0x2A170A, 0.5));
    c.set_line_width(1.0);
    c.stroke_line_segments(&[
        n(dis.min_x(), dis.min_y()), n(ic.min_x(), ic.min_y()),
        n(dis.max_x(), dis.min_y()), n(ic.max_x(), ic.min_y()),
        n(dis.min_x(), dis.max_y()), n(ic.min_x(), ic.max_y()),
        n(dis.max_x(), dis.max_y()), n(ic.max_x(), ic.max_y()),
    ]);
    c.set_stroke_color(renk(0x2A170A, 0.6));
    c.stroke_rect(ic.ic(-0.5, -0.5));
    c.restore_gstate();
}

// MARK: - Raptiye

/// MantarCizici.raptiye(renkNo:olcek:golgeli:) — RAPTIYE_BOYUTU boyunda.
/// Yukarıdan bakılan raptiye başı ve mantara düşen gölgesi. Raptiyenin battığı nokta resmin ortasıdır.
pub fn raptiye(renk_no: i32, olcek: f32, golgeli: bool) -> Resim {
    raptiye_ciz(renk_no, olcek, golgeli, 1.0)
}

/// `golge_carpani`: gölge ölçülerinin çarpanı (ikonda Mac'teki 3x bağlamın piksel ölçülü gölgesi için).
fn raptiye_ciz(renk_no: i32, olcek: f32, golgeli: bool, golge_carpani: f32) -> Resim {
    let bb = RAPTIYE_BOYUTU;
    let mut c = Baglam::new(bb, olcek);
    let m = n(bb.w / 2.0, bb.h / 2.0);
    let ana = RAPTIYE_RENKLERI[renk_no.rem_euclid(RAPTIYE_RENKLERI.len() as i32) as usize].1;
    let r = 9.0;
    let bas = d(m.x - r, m.y - r, 2.0 * r, 2.0 * r);

    // Gölge (iğnenin gölgesiyle birlikte). Kartlarda gölge ayrı katmanda çizilir, raptiye kalkınca uzaklaşır.
    c.save_gstate();
    if golgeli {
        let g = golge_carpani;
        c.set_shadow(3.5 * g, -4.5 * g, 3.5 * g, renk(0x000000, 0.55));
    }
    c.set_fill_color(renk(ana, 1.0));
    c.fill_ellipse_in(bas);
    c.restore_gstate();

    // Gövde: kenara doğru koyulaşan kubbe.
    c.save_gstate();
    c.add_ellipse_in(bas);
    c.clip(false);
    c.draw_radial_gradient(
        &gradyan(
            &[renk(karistir(ana, 0xFFFFFF, 0.45), 1.0), renk(ana, 1.0), renk(karistir(ana, 0x000000, 0.45), 1.0)],
            &[0.0, 0.55, 1.0],
        ),
        n(m.x - 3.0, m.y + 3.0),
        0.0,
        m,
        r * 1.05,
        GradyanSecenek { once: false, sonra: true },
    );
    // Tepedeki küçük ikinci kubbe.
    let tepe = d(m.x - 5.0, m.y - 5.0, 10.0, 10.0);
    c.set_stroke_color(renk(karistir(ana, 0x000000, 0.35), 0.6));
    c.set_line_width(0.8);
    c.stroke_ellipse_in(tepe);
    c.restore_gstate();

    // Parlama.
    c.set_fill_color(renk(0xFFFFFF, 0.8));
    c.fill_ellipse_in(d(m.x - 5.5, m.y + 1.8, 4.6, 3.2));
    c.set_fill_color(renk(0xFFFFFF, 0.35));
    c.fill_ellipse_in(d(m.x + 2.5, m.y - 5.5, 2.5, 2.0));
    c.resim()
}

// MARK: - Buzdolabı

const BUZDOLABI_RENKLERI: [u32; 3] = [0xF3F3EF, 0xF0E3C4, 0xBFE2D3];

/// MantarCizici.buzdolabi(boyut:olcek:ton:kenarUst:)
///
/// Buzdolabı kapağı: emaye, hafif "portakal kabuğu" dokusu ve çapraz yansıma.
/// `kenar_ust` verilirse kapının yuvarlak kenarı, çevresindeki gövde ve sağdaki krom kulp da çizilir.
pub fn buzdolabi(boyut: Boyut, olcek: f32, ton: usize, kenar_ust: Option<f32>) -> Resim {
    let ana = BUZDOLABI_RENKLERI[ton.min(BUZDOLABI_RENKLERI.len() - 1)];
    let (w, h) = (boyut.w, boyut.h);
    let mut c = Baglam::new(boyut, olcek);
    let (pw, ph) = (c.piksel.width() as usize, c.piksel.height() as usize);
    let (hw, hh) = (w * olcek, h * olcek);
    let doku = ci_gurultu(((w / 1.5) as usize).max(2), ((h / 1.5) as usize).max(2), 0.9, 1.1, 0xB0D0_1AB1);
    let ol = Ornekleyici::new(&doku, pw, ph, hw, hh, false);
    let (g0, g1, g2) = (rgb(karistir(ana, 0xFFFFFF, 0.4)), rgb(ana), rgb(karistir(ana, 0x000000, 0.08)));
    // Yansıma: (0.6w, 0.5h) noktasına taşınmış, 0.42 radyan döndürülmüş uzayda iki yatay gradyan bandı (screen).
    let (tx, ty) = (w * 0.6, h * 0.5);
    let (sn, cs) = 0.42f32.sin_cos();
    let bantlar = [(0.0, w * 0.16, 0.22f32), (w * 0.2, w * 0.04, 0.16)];
    let (mx, my) = (hw / 2.0, ph as f32 - hh / 2.0);
    let yr = w.hypot(h) / 2.0 * olcek;
    paralel(c.piksel.data_mut(), pw * 4, |y0, blok| {
        let mut tm = ol.tampon();
        for (j, satir) in blok.chunks_exact_mut(pw * 4).enumerate() {
            let py = y0 + j;
            ol.satir(py, &mut tm);
            let yy = (ph as f32 - (py as f32 + 0.5)) / olcek;
            let tt = (1.0 - yy / h).clamp(0.0, 1.0);
            let taban = if tt <= 0.45 { ara_renk(g0, g1, tt / 0.45) } else { ara_renk(g1, g2, (tt - 0.45) / 0.55) };
            let dy = py as f32 + 0.5 - my;
            for (x, p) in satir.chunks_exact_mut(4).enumerate() {
                let mut k = taban;
                ortu_uygula(&mut k, ol.deger(x, &tm), 0.07);
                let xx = (x as f32 + 0.5) / olcek;
                let xr = (xx - tx) * cs + (yy - ty) * sn;
                for &(konum, genislik, alfa) in &bantlar {
                    let u = (xr - (konum - genislik)) / (2.0 * genislik);
                    if (0.0..=1.0).contains(&u) {
                        let a = alfa * (1.0 - (2.0 * u - 1.0).abs());
                        for v in k.iter_mut() {
                            *v += a * (1.0 - *v);
                        }
                    }
                }
                let dd = (x as f32 + 0.5 - mx).hypot(dy) / yr;
                if dd > 0.6 && dd <= 1.0 {
                    let va = 0.1 * (dd - 0.6) / 0.4;
                    for v in k.iter_mut() {
                        *v *= 1.0 - va;
                    }
                }
                yaz_px(p, k);
            }
        }
    });
    if let Some(ust) = kenar_ust {
        kapi_kenari(&mut c, boyut, ust, ana);
    }
    c.resim()
}

fn kapi_kenari(c: &mut Baglam, boyut: Boyut, ust: f32, ana: u32) {
    let (w, h) = (boyut.w, boyut.h);
    let olcek = c.olcek;
    let kapi = d(7.0, 7.0, w - 14.0, h - ust - 14.0);
    if kapi.w <= 0.0 || kapi.h <= 0.0 {
        return;
    }
    let kose = 26.0;
    let kapi_yolu = Yol::yuvarlak(kapi, kose, kose);
    // Kapının çevresi: gövde ve aradaki koyu boşluk (menü çubuğunun arkası da gövde).
    let mut dis = Yol::dikdortgen(Dikdortgen::boyuttan(boyut));
    dis.add_path(&kapi_yolu);
    c.save_gstate();
    c.set_fill_color(renk(karistir(ana, 0x000000, 0.55), 1.0));
    c.doldur(&dis, true);
    c.restore_gstate();
    // Kapının bombeli kenarı: içe doğru yumuşak gölge, en dışta ince parlak çizgi.
    ic_golge_yuvarlak(&mut c.piksel, olcek, kapi, kose, (0.0, -1.5), 16.0, 0.4);
    c.save_gstate();
    c.set_stroke_color(renk(0xFFFFFF, 0.55));
    c.set_line_width(1.0);
    c.ciz(&Yol::yuvarlak(kapi.ic(1.5, 1.5), kose - 1.5, kose - 1.5));
    c.restore_gstate();
    // Krom kulp: sağ kenarda, iki ayağa oturan kalın dikey çubuk.
    let uzunluk = (kapi.h * 0.4).min(440.0);
    let kulp = d(kapi.max_x() - 50.0, kapi.mid_y() - uzunluk / 2.0, 22.0, uzunluk);
    let ayaklar = [
        d(kulp.min_x() - 3.0, kulp.min_y() - 2.0, kulp.w + 6.0, 30.0),
        d(kulp.min_x() - 3.0, kulp.max_y() - 28.0, kulp.w + 6.0, 30.0),
    ];
    let kulp_yolu = Yol::yuvarlak(kulp, 11.0, 11.0);
    let ayak_yollari = [Yol::yuvarlak(ayaklar[0], 6.0, 6.0), Yol::yuvarlak(ayaklar[1], 6.0, 6.0)];
    let bolge = kulp.birlesim(&ayaklar[0]).birlesim(&ayaklar[1]).ic(-30.0, -30.0);
    bolgede_ciz(&mut c.piksel, olcek, bolge, |s| {
        let krom = |s: &mut Baglam, yol: &Yol, r: Dikdortgen, koyu: bool| {
            s.save_gstate();
            s.add_path(yol);
            s.clip(false);
            let renkler: [u32; 4] = if koyu { [0x5F646B, 0xD9DDE2, 0x989DA4, 0x50555C] } else { [0x7F848B, 0xF7F9FB, 0xB4B9BF, 0x666B72] };
            let renkler: Vec<Color> = renkler.iter().map(|&h| renk(h, 1.0)).collect();
            s.draw_linear_gradient(&gradyan(&renkler, &[0.0, 0.35, 0.68, 1.0]), n(r.min_x(), 0.0), n(r.max_x(), 0.0), GRADYAN_UZATMA);
            s.restore_gstate();
        };
        // Gölge: kulp kapıdan biraz uzakta durur.
        s.save_gstate();
        s.set_shadow(-6.0, -9.0, 14.0, renk(0x000000, 0.4));
        s.set_fill_color(renk(0xBFC3C8, 1.0));
        s.add_path(&kulp_yolu);
        for y in &ayak_yollari {
            s.add_path(y);
        }
        s.fill_path(false);
        s.restore_gstate();
        for (yol, r) in ayak_yollari.iter().zip(ayaklar.iter()) {
            krom(s, yol, *r, true);
        }
        krom(s, &kulp_yolu, kulp, false);
        s.set_stroke_color(renk(0x000000, 0.18));
        s.set_line_width(1.0);
        s.add_path(&kulp_yolu);
        s.stroke_path();
    });
}

/// MantarCizici.miknatis(renkNo:olcek:golgeli:) — yuvarlak buzdolabı mıknatısı, RAPTIYE_BOYUTU boyunda.
/// Tuttuğu nokta resmin ortasıdır.
pub fn miknatis(renk_no: i32, olcek: f32, golgeli: bool) -> Resim {
    let bb = RAPTIYE_BOYUTU;
    let mut c = Baglam::new(bb, olcek);
    let m = n(bb.w / 2.0, bb.h / 2.0);
    let ana = RAPTIYE_RENKLERI[renk_no.rem_euclid(RAPTIYE_RENKLERI.len() as i32) as usize].1;
    let r = 12.5;
    let govde = d(m.x - r, m.y - r, 2.0 * r, 2.0 * r);
    c.save_gstate();
    if golgeli {
        c.set_shadow(1.5, -3.5, 4.5, renk(0x000000, 0.45));
    }
    c.set_fill_color(renk(karistir(ana, 0x000000, 0.3), 1.0));
    c.fill_ellipse_in(govde);
    c.restore_gstate();
    // Yan yüz (kalınlık) ve düz üst yüz.
    c.save_gstate();
    c.add_ellipse_in(govde);
    c.clip(false);
    c.draw_linear_gradient(
        &gradyan(&[renk(karistir(ana, 0xFFFFFF, 0.2), 1.0), renk(karistir(ana, 0x000000, 0.35), 1.0)], &[0.0, 1.0]),
        n(0.0, govde.max_y()),
        n(0.0, govde.min_y()),
        GRADYAN_UZATMA,
    );
    let ust = govde.ic(2.2, 2.2).kaydir(0.0, 0.8);
    c.add_ellipse_in(ust);
    c.clip(false);
    c.draw_linear_gradient(
        &gradyan(
            &[renk(karistir(ana, 0xFFFFFF, 0.3), 1.0), renk(ana, 1.0), renk(karistir(ana, 0x000000, 0.1), 1.0)],
            &[0.0, 0.6, 1.0],
        ),
        n(ust.min_x(), ust.max_y()),
        n(ust.max_x(), ust.min_y()),
        GRADYAN_UZATMA,
    );
    c.restore_gstate();
    // Plastik parlaması.
    c.set_fill_color(renk(0xFFFFFF, 0.55));
    c.fill_ellipse_in(d(m.x - 7.5, m.y + 3.5, 8.0, 4.2));
    c.set_fill_color(renk(0xFFFFFF, 0.25));
    c.fill_ellipse_in(d(m.x + 3.0, m.y - 8.0, 4.0, 2.6));
    c.resim()
}

/// KartCizici.tutucuGolgesi(olcek:buzdolabi:) — RAPTIYE_BOYUTU boyunda.
/// Raptiye ya da mıknatısın gölgesi: ayrı katmanda durur, raptiye kalkınca uzaklaşır ve yumuşar.
pub fn tutucu_golgesi(olcek: f32, buzdolabi: bool) -> Resim {
    let bb = RAPTIYE_BOYUTU;
    let mut c = Baglam::new(bb, olcek);
    let m = n(bb.w / 2.0, bb.h / 2.0);
    let r = if buzdolabi { 13.0 } else { 9.5 };
    c.draw_radial_gradient(
        &gradyan(&[renk(0x000000, 0.55), renk(0x000000, 0.45), renk(0x000000, 0.0)], &[0.0, 0.55, 1.0]),
        m,
        0.0,
        m,
        r + 3.5,
        GRADYAN_UZATMA,
    );
    c.resim()
}

// MARK: - İkon

/// MantarCizici.ikon(c, r): uygulama ikonu — mantar levhada raptiyeyle tutturulmuş sarı not.
/// Mac'te 1024 piksellik bağlamda `r` = 824×824'lük alanla çağrılır (ölçüler buna göredir).
/// Gölgeler Mac'teki ölçeksiz (1 nokta = 1 piksel) ikon bağlamındaki gibi olsun diye iki katıyla verilir
/// (Baglam gölgeyi `golge_olcegi` = olcek/2 ile ölçekler).
pub fn ikon(c: &mut Baglam, r: Dikdortgen) {
    let o = c.olcek;
    let levha = mantar(b(r.w / 3.0, r.h / 3.0), 3.0 * o, 1, 5, None, false);
    c.draw_image(&levha, r);
    let (not_resmi, not_boyutu, not_raptiye) = ikon_notu(3.0 * o);
    let olcu = 2.3;
    let raptiye_yeri = n(r.mid_x() + 8.0, r.mid_y() + 168.0);
    c.save_gstate();
    c.translate_by(raptiye_yeri.x, raptiye_yeri.y);
    c.rotate_by(-0.1);
    let not_kutusu = d(-not_raptiye.x * olcu, -not_raptiye.y * olcu, not_boyutu.w * olcu, not_boyutu.h * olcu);
    c.save_gstate();
    c.set_shadow(20.0, -36.0, 52.0, renk(0x000000, 0.45));
    c.draw_image(&not_resmi, not_kutusu);
    c.restore_gstate();
    // Karalama satırları.
    c.set_stroke_color(renk(MUREKKEP, 0.82));
    c.set_line_width(13.0);
    c.set_line_cap(LineCap::Round);
    for (i, uzunluk) in [0.72f32, 0.58, 0.66].iter().enumerate() {
        let y = not_kutusu.max_y() - 120.0 - i as f32 * 70.0;
        let bas = not_kutusu.min_x() + 48.0;
        let son = bas + (not_kutusu.w - 96.0) * uzunluk;
        c.move_to(n(bas, y));
        let mut x = bas;
        while x < son {
            let dalga = if (x as i64) % 2 == 0 { 9.0 } else { -9.0 };
            c.add_quad_curve_to(n(son.min(x + 36.0), y), n(x + 18.0, y + dalga));
            x += 36.0;
        }
        c.stroke_path();
    }
    c.restore_gstate();
    let rb = RAPTIYE_BOYUTU.w * olcu * 1.15;
    // Mac'te raptiye 3x bağlamda, gölgesi piksel ölçülü: burada golge_olcegi(3o) = 1.5o olduğundan 2/3 ile düzeltilir.
    let rap = raptiye_ciz(0, 3.0 * o, true, 2.0 / 3.0);
    c.draw_image(&rap, d(raptiye_yeri.x - rb / 2.0, raptiye_yeri.y - rb / 2.0, rb, rb));
}

/// İkondaki yazısız sarı yapışkan not (MantarCizici.notKarti(metin: nil, renkNo: 0, olcek:)): resim, boyut, raptiye yeri.
fn ikon_notu(olcek: f32) -> (Resim, Boyut, Nokta) {
    let bb = b(188.0, 188.0);
    let ana = 0xFFE873;
    let mut c = Baglam::new(bb, olcek);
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
    // Kağıt greni (Mac'teki kagitGreni: Core Image gürültüsü 512×512, bulanıklık 0.6), overlay %8.
    c.save_gstate();
    c.set_blend_mode(BlendMode::Overlay);
    c.set_alpha(0.08);
    c.draw_image(ci_kagit_greni(), Dikdortgen::boyuttan(bb));
    c.restore_gstate();
    (c.resim(), bb, n(bb.w / 2.0, bb.h - 14.0))
}

fn ci_kagit_greni() -> &'static Resim {
    static GREN: std::sync::OnceLock<Resim> = std::sync::OnceLock::new();
    GREN.get_or_init(|| {
        let g = ci_gurultu(512, 512, 0.6, 1.1, 7);
        let mut v = Vec::with_capacity(512 * 512 * 4);
        for p in g.v.chunks_exact(2) {
            v.extend_from_slice(&[p[0], p[0], p[0], p[1]]);
        }
        Pixmap::from_vec(v, tiny_skia::IntSize::from_wh(512, 512).unwrap()).unwrap()
    })
}

// MARK: - Yardımcılar: renk, karışım

#[inline]
fn rgb(h: u32) -> [f32; 3] {
    [((h >> 16) & 0xFF) as f32 / 255.0, ((h >> 8) & 0xFF) as f32 / 255.0, (h & 0xFF) as f32 / 255.0]
}

#[inline]
fn ara_renk(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

#[inline]
fn oku_px(p: &[u8]) -> [f32; 3] {
    const K: f32 = 1.0 / 255.0;
    [p[0] as f32 * K, p[1] as f32 * K, p[2] as f32 * K]
}

/// Opak piksel yazar (mantar ve kapı her yerde opaktır).
#[inline]
fn yaz_px(p: &mut [u8], k: [f32; 3]) {
    p[0] = (k[0] * 255.0 + 0.5) as u8;
    p[1] = (k[1] * 255.0 + 0.5) as u8;
    p[2] = (k[2] * 255.0 + 0.5) as u8;
    p[3] = 255;
}

/// PDF/CG "overlay" (Cb taban, Cs kaynak).
#[inline]
fn ortu(cb: f32, cs: f32) -> f32 {
    if cb <= 0.5 {
        2.0 * cb * cs
    } else {
        1.0 - 2.0 * (1.0 - cb) * (1.0 - cs)
    }
}

/// CG "soft light". Mac'te ölçüldü: Core Graphics PDF/W3C formülünü (karekök kolu) değil, Pegtop biçimini kullanıyor:
/// B = Cb + (2Cs − 1)·Cb·(1 − Cb). (tiny-skia'nın SoftLight'ı W3C formülüdür, açık kaynakta daha az, mavide daha çok açar.)
#[inline]
fn yumusak_isik(cb: f32, cs: f32) -> f32 {
    cb + (2.0 * cs - 1.0) * cb * (1.0 - cb)
}

/// Opak zemine, alfası `a` (0...1) ve rengi `cs` olan gürültü pikselini `alfa` saydamlığında overlay ile ekler.
#[inline]
fn ortu_uygula(k: &mut [f32; 3], (cs, a): (f32, f32), alfa: f32) {
    if a > 0.0 {
        let s = alfa * a;
        for v in k.iter_mut() {
            *v += s * (ortu(*v, cs) - *v);
        }
    }
}

// MARK: - Core Image gürültüsünün karşılığı

/// Gri gürültü resmi: piksel başına (önceden çarpılmış gri, alfa) çifti, 8 bit (CGImage gibi).
struct Gurultu {
    w: usize,
    h: usize,
    v: Vec<u8>,
}

#[inline]
fn karma(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn srgb_tablosu() -> &'static [f32; 4097] {
    static T: std::sync::OnceLock<Box<[f32; 4097]>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut t = Box::new([0.0f32; 4097]);
        for (i, v) in t.iter_mut().enumerate() {
            let x = i as f64 / 4096.0;
            *v = if x <= 0.003_130_8 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 } as f32;
        }
        t
    })
}

/// MantarCizici.gurultu: CIRandomGenerator + CIColorControls(doygunluk 0, kontrast) + Gauss bulanıklığı.
/// Mac'teki çıktıyla ölçülerek eşleştirildi: üreteçteki dört değer (r, g, b, a) düzgün dağılımlı ve önceden çarpılmış
/// sayılır; renk kontrolü doğrusal uzayda önce çarpımı kaldırıp parlaklığa kontrast uygular, bulanıklık önceden çarpılmış
/// değerlerde yapılır, en sonda sRGB'ye çevrilir. Sonuç: alfa rastgele, gri değer çoğunlukla açık.
fn ci_gurultu(w: usize, h: usize, bulanik: f32, kontrast: f32, tohum: u64) -> Gurultu {
    let (w, h) = (w.max(1), h.max(1));
    let k = kontrast;
    let ek = 0.5 - 0.5 * k;
    let tohum = karma(tohum.wrapping_add(0x5EED));
    let ham = move |x: usize, y: usize| -> (f32, f32) {
        let z = karma((((y as u64) << 32) | x as u64).wrapping_add(tohum));
        const B: f32 = 1.0 / 65535.0;
        let r = (z & 0xFFFF) as f32 * B;
        let g = ((z >> 16) & 0xFFFF) as f32 * B;
        let b = ((z >> 32) & 0xFFFF) as f32 * B;
        let a = (z >> 48) as f32 * B;
        let parlaklik = 0.2125 * r + 0.7154 * g + 0.0721 * b;
        (k * parlaklik + a * ek, a)
    };
    let tablo = srgb_tablosu();
    let cevir = move |p: f32, a: f32| -> (u8, u8) {
        if a <= 1.0e-5 {
            return (0, 0);
        }
        let u = (p / a).clamp(0.0, 1.0);
        let s = tablo[(u * 4096.0 + 0.5) as usize];
        let a8 = (a * 255.0 + 0.5).min(255.0);
        (((s * a * 255.0 + 0.5).min(a8)) as u8, a8 as u8)
    };
    let mut v = vec![0u8; w * h * 2];
    if bulanik <= 0.0 {
        paralel(&mut v, w * 2, |y0, blok| {
            for (j, satir) in blok.chunks_exact_mut(w * 2).enumerate() {
                for (x, p) in satir.chunks_exact_mut(2).enumerate() {
                    let (pp, a) = ham(x, y0 + j);
                    let (c0, c1) = cevir(pp, a);
                    p[0] = c0;
                    p[1] = c1;
                }
            }
        });
        return Gurultu { w, h, v };
    }
    // Core Image'ın küçük sigmalardaki bulanıklığı biraz daha güçlü çıkıyor (ölçüldü): etkin sigma.
    let sigma = (bulanik * bulanik + 0.09).sqrt();
    let yaricap = (3.0 * sigma).ceil() as usize;
    let mut cekirdek: Vec<f32> = (0..=2 * yaricap)
        .map(|i| {
            let x = i as f32 - yaricap as f32;
            (-x * x / (2.0 * sigma * sigma)).exp()
        })
        .collect();
    let toplam: f32 = cekirdek.iter().sum();
    cekirdek.iter_mut().for_each(|c| *c /= toplam);
    let cekirdek = &cekirdek;
    // Yatay geçiş (kenarlar uzatılır: clampedToExtent).
    let mut ara = vec![0.0f32; w * h * 2];
    paralel(&mut ara, w * 2, |y0, blok| {
        let mut sh = vec![0.0f32; (w + 2 * yaricap) * 2];
        for (j, satir) in blok.chunks_exact_mut(w * 2).enumerate() {
            let y = y0 + j;
            for x in 0..w {
                let (p, a) = ham(x, y);
                sh[(x + yaricap) * 2] = p;
                sh[(x + yaricap) * 2 + 1] = a;
            }
            for i in 0..yaricap {
                sh[i * 2] = sh[yaricap * 2];
                sh[i * 2 + 1] = sh[yaricap * 2 + 1];
                let son = (w + yaricap + i) * 2;
                sh[son] = sh[(w + yaricap - 1) * 2];
                sh[son + 1] = sh[(w + yaricap - 1) * 2 + 1];
            }
            for x in 0..w {
                let (mut sp, mut sa) = (0.0, 0.0);
                for (i, kw) in cekirdek.iter().enumerate() {
                    sp += kw * sh[(x + i) * 2];
                    sa += kw * sh[(x + i) * 2 + 1];
                }
                satir[x * 2] = sp;
                satir[x * 2 + 1] = sa;
            }
        }
    });
    // Dikey geçiş ve sRGB'ye çevirme.
    let ara = &ara;
    paralel(&mut v, w * 2, |y0, blok| {
        let mut top = vec![0.0f32; w * 2];
        for (j, satir) in blok.chunks_exact_mut(w * 2).enumerate() {
            let y = y0 + j;
            top.iter_mut().for_each(|t| *t = 0.0);
            for (i, kw) in cekirdek.iter().enumerate() {
                let yy = (y as isize + i as isize - yaricap as isize).clamp(0, h as isize - 1) as usize;
                for (t, s) in top.iter_mut().zip(&ara[yy * w * 2..(yy + 1) * w * 2]) {
                    *t += kw * s;
                }
            }
            for (x, p) in satir.chunks_exact_mut(2).enumerate() {
                let (c0, c1) = cevir(top[x * 2], top[x * 2 + 1]);
                p[0] = c0;
                p[1] = c1;
            }
        }
    });
    Gurultu { w, h, v }
}

/// Gürültü resmini hedef dikdörtgene gererek örnekler (CGContext.draw(image, in:) karşılığı):
/// `kubik` = yüksek kalite (Catmull-Rom), değilse çift doğrusal (Mac'te .low).
struct Ornekleyici<'a> {
    g: &'a Gurultu,
    kubik: bool,
    sutunlar: Vec<(u32, [f32; 4])>,
    sy: f32,
    y_ofset: f32,
}

struct Tampon {
    cp: Vec<f32>,
    a: Vec<f32>,
}

/// Core Graphics'in büyütmedeki ara değer ağırlığı (Mac'te ölçüldü; .low ile .high aynı çıkıyor): iki komşu piksel,
/// kesir 1/8'e yuvarlanır, ağırlık S biçimli (1/16, 1/8, 1/4, 1/2, 3/4, 7/8, 15/16). Çift doğrusaldan keskin,
/// hücreler hafif köşeli görünür.
const CG_AGIRLIK: [f32; 9] = [0.0, 0.0625, 0.125, 0.25, 0.5, 0.75, 0.875, 0.9375, 1.0];

#[inline]
fn agirliklar(f: f32, kubik: bool) -> [f32; 4] {
    if kubik {
        let (f2, f3) = (f * f, f * f * f);
        [-0.5 * f3 + f2 - 0.5 * f, 1.5 * f3 - 2.5 * f2 + 1.0, -1.5 * f3 + 2.0 * f2 + 0.5 * f, 0.5 * f3 - 0.5 * f2]
    } else {
        let w = CG_AGIRLIK[((f * 8.0 + 0.5) as usize).min(8)];
        [0.0, 1.0 - w, w, 0.0]
    }
}

impl<'a> Ornekleyici<'a> {
    /// `pw`×`ph` piksellik hedefte, resim sol üstten `hw`×`hh` piksellik alana (y yukarı uzayda (0,0) köşesine) gerilir.
    fn new(g: &'a Gurultu, pw: usize, ph: usize, hw: f32, hh: f32, kubik: bool) -> Self {
        let sx = g.w as f32 / hw.max(1e-3);
        let sutunlar = (0..pw)
            .map(|px| {
                let u = (px as f32 + 0.5) * sx - 0.5;
                let i = u.floor().clamp(-1.0, g.w as f32 - 1.0);
                let f = (u - i).clamp(0.0, 1.0);
                ((i + 1.0) as u32, agirliklar(f, kubik))
            })
            .collect();
        Ornekleyici { g, kubik, sutunlar, sy: g.h as f32 / hh.max(1e-3), y_ofset: ph as f32 - hh }
    }
    fn tampon(&self) -> Tampon {
        Tampon { cp: vec![0.0; self.g.w + 4], a: vec![0.0; self.g.w + 4] }
    }
    /// Hedefin `py` satırı için kaynak satırlarını dikeyde karıştırır.
    fn satir(&self, py: usize, t: &mut Tampon) {
        let (gw, gh) = (self.g.w, self.g.h);
        let v = (py as f32 + 0.5 - self.y_ofset) * self.sy - 0.5;
        let i = v.floor().clamp(-1.0, gh as f32 - 1.0);
        let f = (v - i).clamp(0.0, 1.0);
        let wv = agirliklar(f, self.kubik);
        let i = i as isize;
        let satir = |k: isize| -> &[u8] {
            let yy = (i - 1 + k).clamp(0, gh as isize - 1) as usize;
            &self.g.v[yy * gw * 2..(yy + 1) * gw * 2]
        };
        if self.kubik {
            let (s0, s1, s2, s3) = (satir(0), satir(1), satir(2), satir(3));
            for x in 0..gw {
                let j = x * 2;
                t.cp[x + 2] = wv[0] * s0[j] as f32 + wv[1] * s1[j] as f32 + wv[2] * s2[j] as f32 + wv[3] * s3[j] as f32;
                t.a[x + 2] =
                    wv[0] * s0[j + 1] as f32 + wv[1] * s1[j + 1] as f32 + wv[2] * s2[j + 1] as f32 + wv[3] * s3[j + 1] as f32;
            }
        } else {
            let (s1, s2) = (satir(1), satir(2));
            for x in 0..gw {
                let j = x * 2;
                t.cp[x + 2] = wv[1] * s1[j] as f32 + wv[2] * s2[j] as f32;
                t.a[x + 2] = wv[1] * s1[j + 1] as f32 + wv[2] * s2[j + 1] as f32;
            }
        }
        for k in 0..2 {
            t.cp[k] = t.cp[2];
            t.a[k] = t.a[2];
            t.cp[gw + 2 + k] = t.cp[gw + 1];
            t.a[gw + 2 + k] = t.a[gw + 1];
        }
    }
    /// (gri, alfa): çarpımı kaldırılmış gri (0...1) ve alfa (0...1).
    #[inline]
    fn deger(&self, px: usize, t: &Tampon) -> (f32, f32) {
        let (b, w) = self.sutunlar[px];
        let b = b as usize;
        let (cp, a) = if self.kubik {
            (
                w[0] * t.cp[b] + w[1] * t.cp[b + 1] + w[2] * t.cp[b + 2] + w[3] * t.cp[b + 3],
                w[0] * t.a[b] + w[1] * t.a[b + 1] + w[2] * t.a[b + 2] + w[3] * t.a[b + 3],
            )
        } else {
            (w[1] * t.cp[b + 1] + w[2] * t.cp[b + 2], w[1] * t.a[b + 1] + w[2] * t.a[b + 2])
        };
        if a <= 0.5 {
            return (0.0, 0.0);
        }
        let a = a.min(255.0);
        ((cp / a).clamp(0.0, 1.0), a * (1.0 / 255.0))
    }
}

/// Satırları iş parçacıklarına böler: `f(ilk_satir, blok)`, blok bütün satırlardan oluşur.
fn paralel<T: Send, F: Fn(usize, &mut [T]) + Sync>(veri: &mut [T], satir: usize, f: F) {
    let satir_sayisi = if satir == 0 { 0 } else { veri.len() / satir };
    let is = if veri.len() < 150_000 || satir_sayisi < 16 {
        1
    } else {
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).clamp(1, 8)
    };
    if is <= 1 {
        f(0, veri);
        return;
    }
    let parca = satir_sayisi.div_ceil(is);
    std::thread::scope(|k| {
        for (i, blok) in veri.chunks_mut(parca * satir).enumerate() {
            let f = &f;
            k.spawn(move || f(i * parca, blok));
        }
    });
}

/// Ortası `alfa`, kenarı saydam, dairesel renk lekesi (merkezi aynı iki daireli radyal gradyan, uzatmasız).
#[allow(clippy::too_many_arguments)]
fn leke_ciz(veri: &mut [u8], pw: usize, ph: usize, cx: f32, cy: f32, yr: f32, k: [f32; 3], alfa: f32) {
    let x0 = (cx - yr).floor().max(0.0) as usize;
    let x1 = ((cx + yr).ceil().max(0.0) as usize).min(pw);
    let y0 = (cy - yr).floor().max(0.0) as usize;
    let y1 = ((cy + yr).ceil().max(0.0) as usize).min(ph);
    let ters = 1.0 / yr;
    for y in y0..y1 {
        let dy = y as f32 + 0.5 - cy;
        let satir = &mut veri[y * pw * 4..(y + 1) * pw * 4];
        for x in x0..x1 {
            let dd = (x as f32 + 0.5 - cx).hypot(dy) * ters;
            if dd < 1.0 {
                let a = alfa * (1.0 - dd);
                let p = &mut satir[x * 4..x * 4 + 4];
                let mut c = oku_px(p);
                for i in 0..3 {
                    c[i] += (k[i] - c[i]) * a;
                }
                yaz_px(p, c);
            }
        }
    }
}

// MARK: - Küçük şekiller için alan-kaplama taramacısı

/// Kenarlardan işaretli alan biriktirir, satır boyunca toplayınca pikselin kaplanma oranı çıkar (font-rs yöntemi).
/// Basit (kendini kesmeyen) çokgenler için tam alan kaplaması verir; binlerce küçük şekli tiny-skia'dan çok daha hızlı çizer.
#[derive(Default)]
struct Tarayici {
    birikim: Vec<f32>,
    nok: Vec<(f32, f32)>,
}

impl Tarayici {
    /// Kullanıcı uzayındaki (y yukarı) elipsi çokgene çevirip doldurur.
    #[allow(clippy::too_many_arguments)]
    fn elips(&mut self, veri: &mut [u8], pw: usize, ph: usize, olcek: f32, r: Dikdortgen, k: [f32; 3], alfa: f32) {
        let (rx, ry) = (r.w * 0.5 * olcek, r.h * 0.5 * olcek);
        if rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let (cx, cy) = ((r.x + r.w * 0.5) * olcek, ph as f32 - (r.y + r.h * 0.5) * olcek);
        let kenar = ((rx.max(ry) * 2.0).ceil() as usize + 8).clamp(10, 48);
        // İç teğet çokgenin alanı elipsten küçüktür: yarıçapı alan korunacak kadar büyüt.
        let aci = std::f32::consts::TAU / kenar as f32;
        let duz = (std::f32::consts::TAU / (kenar as f32 * aci.sin())).sqrt();
        let mut nok = std::mem::take(&mut self.nok);
        nok.clear();
        for i in 0..kenar {
            let (s, c) = (i as f32 * aci).sin_cos();
            nok.push((cx + rx * duz * c, cy + ry * duz * s));
        }
        self.cokgen_serit(veri, pw, 0, ph, &nok, k, alfa);
        self.nok = nok;
    }

    /// Çokgeni (cihaz pikselleri, y aşağı) `veri` şeridine çizer; şerit, resmin `ilk` satırından başlayan `satirlar` satırdır.
    #[allow(clippy::too_many_arguments)]
    fn cokgen_serit(&mut self, veri: &mut [u8], pw: usize, ilk: usize, satirlar: usize, nok: &[(f32, f32)], k: [f32; 3], alfa: f32) {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in nok {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
        let (s0, s1) = (ilk as f32, (ilk + satirlar) as f32);
        if x1 <= 0.0 || x0 >= pw as f32 || y1 <= s0 || y0 >= s1 || !(x0.is_finite() && y0.is_finite()) {
            return;
        }
        let bx = x0.floor() as i32;
        let by = y0.floor() as i32;
        let bw = (x1.ceil() as i32 - bx + 2) as usize;
        let bh = (y1.ceil() as i32 - by).max(1) as usize;
        self.birikim.clear();
        self.birikim.resize(bw * bh, 0.0);
        let n = nok.len();
        for i in 0..n {
            let p = nok[i];
            let q = nok[(i + 1) % n];
            cizgi_biriktir(&mut self.birikim, bw, bh, (p.0 - bx as f32, p.1 - by as f32), (q.0 - bx as f32, q.1 - by as f32));
        }
        let k255 = [k[0] * 255.0, k[1] * 255.0, k[2] * 255.0];
        for j in 0..bh {
            let py = by + j as i32;
            if py < ilk as i32 || py >= (ilk + satirlar) as i32 {
                continue;
            }
            let satir = &mut veri[(py as usize - ilk) * pw * 4..(py as usize - ilk + 1) * pw * 4];
            let mut toplam = 0.0f32;
            for i in 0..bw {
                toplam += self.birikim[j * bw + i];
                let kap = toplam.abs().min(1.0);
                let px = bx + i as i32;
                if kap > 0.001 && px >= 0 && (px as usize) < pw {
                    let a = kap * alfa;
                    let p = &mut satir[px as usize * 4..px as usize * 4 + 3];
                    for c in 0..3 {
                        let v = p[c] as f32;
                        p[c] = (v + (k255[c] - v) * a + 0.5) as u8;
                    }
                }
            }
        }
    }
}

/// font-rs'teki `draw_line`: kenarın her satırdaki işaretli alan katkısını biriktirir. Koordinatlar yerel, x ≥ 0.
fn cizgi_biriktir(a: &mut [f32], w: usize, h: usize, p0: (f32, f32), p1: (f32, f32)) {
    if (p0.1 - p1.1).abs() <= f32::EPSILON {
        return;
    }
    let (yon, p0, p1) = if p0.1 < p1.1 { (1.0, p0, p1) } else { (-1.0, p1, p0) };
    let dxdy = (p1.0 - p0.0) / (p1.1 - p0.1);
    let mut x = p0.0;
    let ybas = p0.1.max(0.0) as usize;
    if p0.1 < 0.0 {
        x -= p0.1 * dxdy;
    }
    let ybit = h.min(p1.1.ceil().max(0.0) as usize);
    for y in ybas..ybit {
        let satir = y * w;
        let dy = ((y + 1) as f32).min(p1.1) - (y as f32).max(p0.1);
        let xs = x + dxdy * dy;
        let d = dy * yon;
        let (xa, xb) = if x < xs { (x, xs) } else { (xs, x) };
        let xa = xa.max(0.0);
        let xb = xb.max(0.0);
        let xa_t = xa.floor();
        let xai = xa_t as usize;
        let xb_t = xb.ceil();
        let xbi = (xb_t as usize).min(w - 1);
        if xbi <= xai + 1 {
            let xmf = (0.5 * (x + xs) - xa_t).clamp(0.0, 1.0);
            if xai + 1 < w {
                a[satir + xai] += d - d * xmf;
                a[satir + xai + 1] += d * xmf;
            }
        } else {
            let s = (xb - xa).recip();
            let xaf = xa - xa_t;
            let a0 = 0.5 * s * (1.0 - xaf) * (1.0 - xaf);
            let xbf = xb - xb_t + 1.0;
            let am = 0.5 * s * xbf * xbf;
            a[satir + xai] += d * a0;
            if xbi == xai + 2 {
                a[satir + xai + 1] += d * (1.0 - a0 - am);
            } else {
                let a1 = s * (1.5 - xaf);
                a[satir + xai + 1] += d * (a1 - a0);
                for xi in xai + 2..xbi - 1 {
                    a[satir + xi] += d * s;
                }
                let a2 = a1 + (xbi - xai - 3) as f32 * s;
                a[satir + xbi - 1] += d * (1.0 - a2 - am);
            }
            a[satir + xbi] += d * am;
        }
        x = xs;
    }
}

// MARK: - Analitik iç gölgeler

/// Standart normal dağılımın birikimli fonksiyonu (Abramowitz-Stegun 7.1.26 ile erf).
#[inline]
fn phi(x: f32) -> f32 {
    let z = x * std::f32::consts::FRAC_1_SQRT_2;
    let t = 1.0 / (1.0 + 0.327_591_1 * z.abs());
    let y = 1.0
        - (((((1.061_405_4 * t - 1.453_152_1) * t) + 1.421_413_7) * t - 0.284_496_74) * t + 0.254_829_6) * t * (-z * z).exp();
    let erf = if z >= 0.0 { y } else { -y };
    0.5 * (1.0 + erf)
}

/// [a, b) aralığının [p, p+1) pikseliyle örtüşen kısmı.
#[inline]
fn ortusme(p: f32, a: f32, b: f32) -> f32 {
    ((p + 1.0).min(b) - p.max(a)).clamp(0.0, 1.0)
}

/// CG'de `clip(to: ic)` + halka (ic'in dışı) + gölge ile çizilen iç gölgenin kapalı biçimli karşılığı:
/// dikdörtgenin Gauss bulanıklığı ayrılabilir olduğu için tam ekran katman ve bulanıklaştırma gerekmez.
/// `ofset` ve `bulaniklik` CG ölçülerinde (Baglam gibi golge_olcegi ile ölçeklenir).
fn ic_golge_dikdortgen(pix: &mut Pixmap, olcek: f32, ic: Dikdortgen, ofset: (f32, f32), bulaniklik: f32, alfa: f32) {
    let (pw, ph) = (pix.width() as usize, pix.height() as usize);
    let gs = baglam::golge_olcegi(olcek);
    let sigma = (bulaniklik * gs / 2.0).max(0.3);
    let (ox, oy) = (ofset.0 * gs, -ofset.1 * gs);
    let (x0, x1) = (ic.min_x() * olcek, ic.max_x() * olcek);
    let (y0, y1) = (ph as f32 - ic.max_y() * olcek, ph as f32 - ic.min_y() * olcek);
    let icte = |v: f32, a: f32, b: f32| phi((v - a) / sigma) - phi((v - b) / sigma);
    let gx: Vec<f32> = (0..pw).map(|x| icte(x as f32 + 0.5 - ox, x0, x1)).collect();
    let kx: Vec<f32> = (0..pw).map(|x| ortusme(x as f32, x0, x1)).collect();
    let bant = (3.2 * sigma + ox.abs().max(oy.abs()) + 2.0).ceil() as usize;
    let xa = x0.floor().max(0.0) as usize;
    let xb = (x1.ceil().max(0.0) as usize).min(pw);
    let ya = y0.floor().max(0.0) as usize;
    let yb = (y1.ceil().max(0.0) as usize).min(ph);
    let veri = pix.data_mut();
    for y in ya..yb {
        let gy = icte(y as f32 + 0.5 - oy, y0, y1);
        let ky = ortusme(y as f32, y0, y1);
        let tam_satir = y < ya + bant || y + bant >= yb;
        let mut isle = |x: usize| {
            let kap = kx[x] * ky;
            if kap <= 0.0 {
                return;
            }
            let golge = alfa * (1.0 - gx[x] * gy) * kap;
            let halka = kap * (1.0 - kap);
            let carpan = (1.0 - golge) * (1.0 - halka);
            if carpan < 0.9995 {
                let p = &mut veri[(y * pw + x) * 4..(y * pw + x) * 4 + 3];
                for v in p.iter_mut() {
                    *v = (*v as f32 * carpan + 0.5) as u8;
                }
            }
        };
        if tam_satir {
            (xa..xb).for_each(&mut isle);
        } else {
            (xa..(xa + bant).min(xb)).for_each(&mut isle);
            (xb.saturating_sub(bant).max(xa + bant).min(xb)..xb).for_each(&mut isle);
        }
    }
}

/// Yuvarlak köşeli dikdörtgenin iç gölgesi: bulanık kenar, işaretli uzaklıkla (köşe yarıçapı sigmadan büyük olduğundan
/// yeterince doğru) hesaplanır.
fn ic_golge_yuvarlak(pix: &mut Pixmap, olcek: f32, r: Dikdortgen, kose: f32, ofset: (f32, f32), bulaniklik: f32, alfa: f32) {
    let (pw, ph) = (pix.width() as usize, pix.height() as usize);
    let gs = baglam::golge_olcegi(olcek);
    let sigma = (bulaniklik * gs / 2.0).max(0.3);
    let (ox, oy) = (ofset.0 * gs, -ofset.1 * gs);
    let (x0, x1) = (r.min_x() * olcek, r.max_x() * olcek);
    let (y0, y1) = (ph as f32 - r.max_y() * olcek, ph as f32 - r.min_y() * olcek);
    let rk = (kose * olcek).min((x1 - x0) / 2.0).min((y1 - y0) / 2.0);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let (hx, hy) = ((x1 - x0) / 2.0 - rk, (y1 - y0) / 2.0 - rk);
    let uzaklik = |x: f32, y: f32| -> f32 {
        let qx = (x - cx).abs() - hx;
        let qy = (y - cy).abs() - hy;
        qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rk
    };
    let bant = (3.2 * sigma + ox.abs().max(oy.abs()) + 2.0).ceil() as usize;
    let xa = x0.floor().max(0.0) as usize;
    let xb = (x1.ceil().max(0.0) as usize).min(pw);
    let ya = y0.floor().max(0.0) as usize;
    let yb = (y1.ceil().max(0.0) as usize).min(ph);
    let kose_bandi = bant + rk.ceil() as usize;
    let veri = pix.data_mut();
    for y in ya..yb {
        let tam_satir = y < ya + kose_bandi || y + kose_bandi >= yb;
        let yc = y as f32 + 0.5;
        let mut isle = |x: usize| {
            let xc = x as f32 + 0.5;
            let kap = (0.5 - uzaklik(xc, yc)).clamp(0.0, 1.0);
            if kap <= 0.0 {
                return;
            }
            let golge = alfa * phi(uzaklik(xc - ox, yc - oy) / sigma) * kap;
            let halka = kap * (1.0 - kap);
            let carpan = (1.0 - golge) * (1.0 - halka);
            if carpan < 0.9995 {
                let p = &mut veri[(y * pw + x) * 4..(y * pw + x) * 4 + 3];
                for v in p.iter_mut() {
                    *v = (*v as f32 * carpan + 0.5) as u8;
                }
            }
        };
        if tam_satir {
            (xa..xb).for_each(&mut isle);
        } else {
            (xa..(xa + bant).min(xb)).for_each(&mut isle);
            (xb.saturating_sub(bant).max(xa + bant).min(xb)..xb).for_each(&mut isle);
        }
    }
}

// MARK: - Küçük katmanda çizim

fn noktalarin_kutusu(noktalar: &[Nokta]) -> Dikdortgen {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in noktalar {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    d(x0, y0, x1 - x0, y1 - y0)
}

/// `bolge` (nokta, y yukarı) kadar küçük, ana resimle piksel hizalı bir bağlamda çizip sonucu ana resmin üstüne koyar.
/// Bağlamın koordinatları ana resminkiyle aynıdır. Yalnız "source over" çizimler için (sonuç doğrudan çizimle aynı);
/// tam ekran kırpma maskeleri ve tam ekran gradyan dolguları böylece küçük kalır.
fn bolgede_ciz(ana: &mut Pixmap, olcek: f32, bolge: Dikdortgen, f: impl FnOnce(&mut Baglam)) {
    let (aw, ah) = (ana.width() as f32, ana.height() as f32);
    let px0 = (bolge.min_x() * olcek).floor().clamp(0.0, aw) as i32;
    let px1 = (bolge.max_x() * olcek).ceil().clamp(0.0, aw) as i32;
    let py0 = (ah - bolge.max_y() * olcek).floor().clamp(0.0, ah) as i32;
    let py1 = (ah - bolge.min_y() * olcek).ceil().clamp(0.0, ah) as i32;
    if px1 <= px0 || py1 <= py0 {
        return;
    }
    let (kw, kh) = ((px1 - px0) as u32, (py1 - py0) as u32);
    let mut c = Baglam::piksellerle(resim::bos(kw, kh), b(kw as f32 / olcek, kh as f32 / olcek), olcek);
    c.translate_by(-px0 as f32 / olcek, (kh as f32 - ah + py0 as f32) / olcek);
    f(&mut c);
    let katman = c.resim();
    ana.draw_pixmap(px0, py0, katman.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
}
