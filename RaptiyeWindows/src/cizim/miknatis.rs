//! Buzdolabı mıknatısları (Mac'teki Miknatislar.swift): nazar boncuğu, Kız Kulesi, Galata, Kapadokya,
//! çay bardağı, simit, lale, şehir plakaları, renkli harf, çilek, kedi ve yuvarlak düğme mıknatıs.
//! Hepsi koddan çizilir; her tasarım kendi koordinatında (sol alt köşe 0,0; y yukarı) çizilir.
//!
//! Mac'te kullanılan CGPath birleşim/çıkarma (union, subtracting) işlemleri burada yolların yüksek
//! çözünürlüklü maskesi üzerinden yapılır: maske birleştirilir, sonra kenarı yeniden yola çevrilir
//! (bkz. `Bolge`). Sonuç, çizgi, doldurma, kırpma ve sınır hesabında CGPath gibi kullanılabilir.
use std::sync::OnceLock;

use tiny_skia::{FillRule, Mask, Path, PathSegment, Stroke, Transform};

use super::baglam::golge_olcegi;
use super::mantar::RAPTIYE_RENKLERI;
use super::*;

/// Buzdolabı mıknatısının çevresine bırakılan boşluk (gölge için).
pub const MIKNATIS_PAYI: f32 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MiknatisTuru {
    Duz, Nazar, KizKulesi, Galata, Kapadokya, Cay, Simit, Lale, PlakaIstanbul, PlakaAnkara, PlakaIzmir, Harf, Cilek, Kedi,
}

impl MiknatisTuru {
    pub const HEPSI: [MiknatisTuru; 14] = [
        MiknatisTuru::Duz, MiknatisTuru::Nazar, MiknatisTuru::KizKulesi, MiknatisTuru::Galata, MiknatisTuru::Kapadokya,
        MiknatisTuru::Cay, MiknatisTuru::Simit, MiknatisTuru::Lale, MiknatisTuru::PlakaIstanbul, MiknatisTuru::PlakaAnkara,
        MiknatisTuru::PlakaIzmir, MiknatisTuru::Harf, MiknatisTuru::Cilek, MiknatisTuru::Kedi,
    ];
    /// Swift'teki rawValue (kayıtta bu ad tutulur): "duz", "nazar", "kizKulesi", ...
    pub fn kod(self) -> &'static str {
        match self {
            MiknatisTuru::Duz => "duz", MiknatisTuru::Nazar => "nazar", MiknatisTuru::KizKulesi => "kizKulesi",
            MiknatisTuru::Galata => "galata", MiknatisTuru::Kapadokya => "kapadokya", MiknatisTuru::Cay => "cay",
            MiknatisTuru::Simit => "simit", MiknatisTuru::Lale => "lale", MiknatisTuru::PlakaIstanbul => "plakaIstanbul",
            MiknatisTuru::PlakaAnkara => "plakaAnkara", MiknatisTuru::PlakaIzmir => "plakaIzmir", MiknatisTuru::Harf => "harf",
            MiknatisTuru::Cilek => "cilek", MiknatisTuru::Kedi => "kedi",
        }
    }
    pub fn koddan(k: &str) -> Option<MiknatisTuru> {
        MiknatisTuru::HEPSI.iter().copied().find(|t| t.kod() == k)
    }
    /// Menüde görünen Türkçe ad, ör. "Kız Kulesi", "Ankara Plakası", "Nazar Boncuğu".
    pub fn ad(self) -> &'static str {
        match self {
            MiknatisTuru::Duz => "Yuvarlak Mıknatıs",
            MiknatisTuru::Nazar => "Nazar Boncuğu",
            MiknatisTuru::KizKulesi => "Kız Kulesi",
            MiknatisTuru::Galata => "Galata Kulesi",
            MiknatisTuru::Kapadokya => "Kapadokya",
            MiknatisTuru::Cay => "Çay Bardağı",
            MiknatisTuru::Simit => "Simit",
            MiknatisTuru::Lale => "Lale",
            MiknatisTuru::PlakaIstanbul => "İstanbul Plakası",
            MiknatisTuru::PlakaAnkara => "Ankara Plakası",
            MiknatisTuru::PlakaIzmir => "İzmir Plakası",
            MiknatisTuru::Harf => "Renkli Harf",
            MiknatisTuru::Cilek => "Çilek",
            MiknatisTuru::Kedi => "İstanbul Kedisi",
        }
    }
    /// Mıknatıs gövdesinin boyu (gölge payı hariç), nokta cinsinden.
    pub fn govde_boyutu(self) -> Boyut {
        match self {
            MiknatisTuru::Duz => b(25.0, 25.0),
            MiknatisTuru::Nazar => b(40.0, 40.0),
            MiknatisTuru::KizKulesi => b(78.0, 60.0),
            MiknatisTuru::Galata => b(50.0, 70.0),
            MiknatisTuru::Kapadokya => b(76.0, 56.0),
            MiknatisTuru::Cay => b(34.0, 56.0),
            MiknatisTuru::Simit => b(54.0, 54.0),
            MiknatisTuru::Lale => b(38.0, 58.0),
            MiknatisTuru::PlakaIstanbul | MiknatisTuru::PlakaAnkara | MiknatisTuru::PlakaIzmir => b(124.0, 36.0),
            MiknatisTuru::Harf => b(40.0, 46.0),
            MiknatisTuru::Cilek => b(38.0, 44.0),
            MiknatisTuru::Kedi => b(52.0, 46.0),
        }
    }
}

/// Miknatislar.miknatisCiz: (gölgesiz resim, gölge resmi, boyut pt). Resmin ortası mıknatısın tuttuğu noktadır.
/// İkisi de aynı tuval boyunda; gölge, siluetin yumuşak, koyu, KAYDIRILMAMIŞ halidir (kaydırmayı çağıran yapar).
pub fn miknatis_ciz(tur: MiknatisTuru, renk_no: i32, olcek: f32) -> (Resim, Resim, Boyut) {
    let govde = tur.govde_boyutu();
    let pay = MIKNATIS_PAYI;
    let boyut = b(govde.w + 2.0 * pay, govde.h + 2.0 * pay);
    let mut c = Baglam::new(boyut, olcek);
    c.translate_by(pay, pay);
    c.set_line_join(LineJoin::Round);
    c.set_line_cap(LineCap::Round);
    let k = d(0.0, 0.0, govde.w, govde.h);
    match tur {
        MiknatisTuru::Duz => duz(&mut c, k, renk_no),
        MiknatisTuru::Nazar => nazar(&mut c, k),
        MiknatisTuru::KizKulesi => kiz_kulesi(&mut c, k),
        MiknatisTuru::Galata => galata(&mut c, k),
        MiknatisTuru::Kapadokya => kapadokya(&mut c, k),
        MiknatisTuru::Cay => cay(&mut c, k),
        MiknatisTuru::Simit => simit(&mut c, k),
        MiknatisTuru::Lale => lale(&mut c, k),
        MiknatisTuru::PlakaIstanbul => plaka(&mut c, k, "34 İSTANBUL"),
        MiknatisTuru::PlakaAnkara => plaka(&mut c, k, "06 ANKARA"),
        MiknatisTuru::PlakaIzmir => plaka(&mut c, k, "35 İZMİR"),
        MiknatisTuru::Harf => harf(&mut c, k, renk_no),
        MiknatisTuru::Cilek => cilek(&mut c, k),
        MiknatisTuru::Kedi => kedi(&mut c, k),
    }
    let resim = c.resim();
    let golge = golge(&resim, olcek);
    (resim, golge, boyut)
}

// MARK: - Gölge

const GOLGE_KOYULUGU: f32 = 0.5;
const GOLGE_YUMUSAKLIGI: f32 = 1.8;

/// Resmin siluetinden yumuşak, koyu gölge (kaydırılmamış, aynı tuval). Mac'te CIColorMatrix + CIGaussianBlur.
fn golge(resim: &Resim, olcek: f32) -> Resim {
    let (w, h) = (resim.width(), resim.height());
    let mut alfa = resim::alfa_kanali(resim);
    resim::alfa_bulaniklastir(&mut alfa, w as usize, h as usize, GOLGE_YUMUSAKLIGI * olcek);
    resim::alfadan_renkli(&alfa, w, h, 0x000000, GOLGE_KOYULUGU)
}

// MARK: - Yardımcılar

const PI: f32 = std::f32::consts::PI;

/// Core Graphics gölgesi ölçekten etkilenmez (piksel cinsindendir); burada nokta cinsinden verilir.
fn golge_koy(c: &mut Baglam, dx: f32, dy: f32, bulaniklik: f32, r: Color) {
    let t = c.ctm();
    let s = (t.a * t.d - t.b * t.c).abs().sqrt().max(0.01);
    // Bağlamın gölge birimi Mac'in 2x ekranındaki piksel: cihaz pikseline göre çevir.
    let k = s / golge_olcegi(c.olcek);
    c.set_shadow(dx * k, dy * k, bulaniklik * k, r);
}

fn gr(hexler: &[u32], konumlar: &[f32], alfa: f32) -> Gradyan {
    let renkler: Vec<Color> = hexler.iter().map(|&h| renk(h, alfa)).collect();
    gradyan(&renkler, konumlar)
}

fn r1(h: u32) -> Color {
    renk(h, 1.0)
}

fn daire(m: Nokta, r: f32) -> Dikdortgen {
    d(m.x - r, m.y - r, 2.0 * r, 2.0 * r)
}

fn elips(m: Nokta, rx: f32, ry: f32) -> Dikdortgen {
    d(m.x - rx, m.y - ry, 2.0 * rx, 2.0 * ry)
}

fn kirp(c: &mut Baglam, yol: &Yol, cift_tek: bool, ciz: impl FnOnce(&mut Baglam)) {
    c.save_gstate();
    c.clip_to_path(yol, cift_tek);
    ciz(c);
    c.restore_gstate();
}

fn boya(c: &mut Baglam, yol: &Yol, h: u32, a: f32, cift_tek: bool) {
    c.add_path(yol);
    c.set_fill_color(renk(h, a));
    c.fill_path(cift_tek);
}

fn cizgi(c: &mut Baglam, yol: &Yol, h: u32, a: f32, kalinlik: f32) {
    c.add_path(yol);
    c.set_stroke_color(renk(h, a));
    c.set_line_width(kalinlik);
    c.stroke_path();
}

/// Yolun içini iki nokta arasında doğrusal gradyanla doldurur.
#[allow(clippy::too_many_arguments)]
fn dogrusal(c: &mut Baglam, yol: &Yol, hexler: &[u32], konumlar: &[f32], bas: Nokta, son: Nokta, alfa: f32, cift_tek: bool) {
    let g = gr(hexler, konumlar, alfa);
    kirp(c, yol, cift_tek, |c| c.draw_linear_gradient(&g, bas, son, GRADYAN_UZAT));
}

/// Kısa yol: alfa 1, sıfır-olmayan kural.
fn dogrusal1(c: &mut Baglam, yol: &Yol, hexler: &[u32], konumlar: &[f32], bas: Nokta, son: Nokta) {
    dogrusal(c, yol, hexler, konumlar, bas, son, 1.0, false);
}

const SONRASI: GradyanSecenek = GradyanSecenek { once: false, sonra: true };

/// Elips biçiminde ışınsal gradyan: merkezde ilk renk, `yaricap`ta son renk (dışı son renkle dolar).
/// `basiklik`: dikey yarıçapın yataya oranı; `aci`: elipsin dönüşü.
fn isinsal(c: &mut Baglam, m: Nokta, yaricap: f32, renkler: &[Color], konumlar: &[f32], basiklik: f32, aci: f32) {
    c.save_gstate();
    c.translate_by(m.x, m.y);
    c.rotate_by(aci);
    c.scale_by(1.0, basiklik);
    c.draw_radial_gradient(&gradyan(renkler, konumlar), Nokta::SIFIR, 0.0, Nokta::SIFIR, yaricap, SONRASI);
    c.restore_gstate();
}

/// Yumuşak kenarlı parlama lekesi.
fn parilti(c: &mut Baglam, m: Nokta, r: f32, a: f32, basiklik: f32, aci: f32) {
    isinsal(c, m, r, &[renk(0xFFFFFF, a), renk(0xFFFFFF, a * 0.55), renk(0xFFFFFF, 0.0)], &[0.0, 0.45, 1.0], basiklik, aci);
}

/// Eğik, keskin kenarlı elips (plastik parlaması).
#[allow(clippy::too_many_arguments)]
fn egik_elips(c: &mut Baglam, m: Nokta, rx: f32, ry: f32, aci: f32, h: u32, a: f32) {
    c.save_gstate();
    c.translate_by(m.x, m.y);
    c.rotate_by(aci);
    c.set_fill_color(renk(h, a));
    c.fill_ellipse_in(d(-rx, -ry, 2.0 * rx, 2.0 * ry));
    c.restore_gstate();
}

fn tasi(yol: &Yol, dx: f32, dy: f32) -> Yol {
    yol.donusturulmus(&Donusum::oteleme(dx, dy))
}

/// `x` ekseninde aynalar (sol parçadan sağ parça).
fn aynala(yol: &Yol, eksen: f32) -> Yol {
    yol.donusturulmus(&Donusum::oteleme(2.0 * eksen, 0.0).olceklenmis(-1.0, 1.0))
}

/// CGPath.boundingBoxOfPath: kontrol noktaları hariç, eğrilerin gerçek sınırları.
fn kutu(yol: &Yol) -> Dikdortgen {
    yol.yol()
        .and_then(|p| p.compute_tight_bounds())
        .map(|r| d(r.left(), r.top(), r.width(), r.height()))
        .unwrap_or_default()
}

/// tiny-skia yolundan `Yol`.
fn yoldan(p: &Path) -> Yol {
    let mut y = Yol::new();
    for s in p.segments() {
        match s {
            PathSegment::MoveTo(a) => y.move_to(n(a.x, a.y)),
            PathSegment::LineTo(a) => y.add_line_to(n(a.x, a.y)),
            PathSegment::QuadTo(k, a) => y.add_quad_curve_to(n(a.x, a.y), n(k.x, k.y)),
            PathSegment::CubicTo(k1, k2, a) => y.add_curve_to(n(a.x, a.y), n(k1.x, k1.y), n(k2.x, k2.y)),
            PathSegment::Close => y.close_subpath(),
        }
    }
    y
}

/// CGPath.copy(strokingWithWidth:lineCap: .round, lineJoin: .round): çizginin kapladığı alan (sıfır-olmayan kuralla doldurulur).
fn cizgi_alani(yol: &Yol, genislik: f32) -> Yol {
    let Some(p) = yol.yol() else { return Yol::new() };
    let st = Stroke { width: genislik, miter_limit: 2.0, line_cap: LineCap::Round, line_join: LineJoin::Round, dash: None };
    p.stroke(&st, 8.0).map(|s| yoldan(&s)).unwrap_or_default()
}

/// CGPath.union: yolların (her biri sıfır-olmayan kuralla) birleşimi.
fn birlesim(yollar: &[Yol]) -> Yol {
    let mut alan: Option<Dikdortgen> = None;
    for y in yollar {
        let k = kutu(y);
        if !k.bos_mu() {
            alan = Some(alan.map_or(k, |a| a.birlesim(&k)));
        }
    }
    let Some(alan) = alan else { return Yol::new() };
    let mut b = Bolge::new(alan);
    for y in yollar {
        b.ekle(y, false);
    }
    b.yol()
}

/// CGPath.subtracting: `a` yolundan `b`nin çıkarılmışı.
fn cikar(a: &Yol, b: &Yol) -> Yol {
    let k = kutu(a);
    if k.bos_mu() {
        return Yol::new();
    }
    let mut bolge = Bolge::new(k);
    bolge.ekle(a, false);
    bolge.cikar(b);
    bolge.yol()
}

/// Yolların birleşimi için yüksek çözünürlüklü alfa maskesi (nokta başına `COZUNURLUK` piksel).
/// Kenarı, kenar yumuşatma değerlerinden aradeğerlemeyle bulunan çokgen olarak geri verilir.
struct Bolge {
    x0: f32,
    y1: f32,
    w: usize,
    h: usize,
    a: Vec<u8>,
}

const COZUNURLUK: f32 = 8.0;

impl Bolge {
    fn new(alan: Dikdortgen) -> Bolge {
        let pay = 1.0;
        let x0 = alan.x - pay;
        let y1 = alan.max_y() + pay;
        let w = ((alan.w + 2.0 * pay) * COZUNURLUK).ceil().max(1.0) as usize;
        let h = ((alan.h + 2.0 * pay) * COZUNURLUK).ceil().max(1.0) as usize;
        Bolge { x0, y1, w, h, a: vec![0; w * h] }
    }
    fn donusum(&self) -> Transform {
        Transform::from_row(COZUNURLUK, 0.0, 0.0, -COZUNURLUK, -self.x0 * COZUNURLUK, self.y1 * COZUNURLUK)
    }
    fn maske(&self, y: &Yol, cift_tek: bool) -> Option<Mask> {
        let p = y.yol()?;
        let mut m = Mask::new(self.w as u32, self.h as u32)?;
        let kural = if cift_tek { FillRule::EvenOdd } else { FillRule::Winding };
        m.fill_path(&p, kural, true, self.donusum());
        Some(m)
    }
    fn ekle(&mut self, y: &Yol, cift_tek: bool) {
        let Some(m) = self.maske(y, cift_tek) else { return };
        for (a, &b) in self.a.iter_mut().zip(m.data()) {
            *a = (*a as u32 + (b as u32 * (255 - *a as u32) + 127) / 255).min(255) as u8;
        }
    }
    fn cikar(&mut self, y: &Yol) {
        let Some(m) = self.maske(y, false) else { return };
        for (a, &b) in self.a.iter_mut().zip(m.data()) {
            *a = ((*a as u32 * (255 - b as u32) + 127) / 255) as u8;
        }
    }
    fn deger(&self, i: i32, j: i32) -> f32 {
        if i < 0 || j < 0 || i >= self.w as i32 || j >= self.h as i32 {
            0.0
        } else {
            self.a[j as usize * self.w + i as usize] as f32
        }
    }
    /// Kenar anahtarı: (i, j) örneğinden sağa (yon 0) ya da aşağıya (yon 1) giden kenar.
    fn anahtar(&self, i: i32, j: i32, yon: u8) -> u64 {
        (((j + 2) as u64 * (self.w as u64 + 4) + (i + 2) as u64) << 1) | yon as u64
    }
    /// Eşik değerinin kenar üzerindeki yeri (nokta cinsinden, y yukarı).
    fn kesisim(&self, i: i32, j: i32, yon: u8) -> Nokta {
        const ESIK: f32 = 127.5;
        let v0 = self.deger(i, j);
        let v1 = if yon == 0 { self.deger(i + 1, j) } else { self.deger(i, j + 1) };
        let t = if (v1 - v0).abs() < 1e-6 { 0.5 } else { ((ESIK - v0) / (v1 - v0)).clamp(0.0, 1.0) };
        let (px, py) = if yon == 0 { (i as f32 + 0.5 + t, j as f32 + 0.5) } else { (i as f32 + 0.5, j as f32 + 0.5 + t) };
        n(self.x0 + px / COZUNURLUK, self.y1 - py / COZUNURLUK)
    }
    /// Kare yürüyüşü (marching squares): bütün kenarlar, içi hep aynı yanda kalacak yönde kapalı çokgenler.
    fn yol(&self) -> Yol {
        const ESIK: f32 = 127.5;
        let mut parcalar: Vec<(u64, u64, (i32, i32, u8))> = Vec::new();
        let mut haritasi: std::collections::HashMap<u64, usize> = std::collections::HashMap::new();
        for j in -1..self.h as i32 {
            for i in -1..self.w as i32 {
                let k = [self.deger(i, j), self.deger(i + 1, j), self.deger(i + 1, j + 1), self.deger(i, j + 1)];
                let ic = [k[0] > ESIK, k[1] > ESIK, k[2] > ESIK, k[3] > ESIK];
                if ic.iter().all(|&x| x) || ic.iter().all(|&x| !x) {
                    continue;
                }
                // Hücre kenarları çevrimsel sırayla (üst, sağ, alt, sol): köşe çiftleri ve kenar anahtarları.
                let kenarlar = [(0usize, 1usize, (i, j, 0u8)), (1, 2, (i + 1, j, 1)), (2, 3, (i, j + 1, 0)), (3, 0, (i, j, 1))];
                // (anahtar bilgisi, çıkış mı)
                let mut gecisler: Vec<((i32, i32, u8), bool)> = Vec::with_capacity(4);
                for &(p, q, e) in &kenarlar {
                    if ic[p] != ic[q] {
                        gecisler.push((e, ic[p]));
                    }
                }
                let m = gecisler.len();
                let orta_ic = (k[0] + k[1] + k[2] + k[3]) / 4.0 > ESIK;
                for idx in 0..m {
                    let (e, cikis) = gecisler[idx];
                    if !cikis {
                        continue;
                    }
                    let giris = if m == 2 || orta_ic { gecisler[(idx + 1) % m].0 } else { gecisler[(idx + m - 1) % m].0 };
                    let a = self.anahtar(e.0, e.1, e.2);
                    let bb = self.anahtar(giris.0, giris.1, giris.2);
                    haritasi.insert(a, parcalar.len());
                    parcalar.push((a, bb, e));
                }
            }
        }
        let mut kullanildi = vec![false; parcalar.len()];
        let mut yol = Yol::new();
        for bas in 0..parcalar.len() {
            if kullanildi[bas] {
                continue;
            }
            let mut noktalar: Vec<Nokta> = Vec::new();
            let mut i = bas;
            loop {
                kullanildi[i] = true;
                let (_, son, e) = parcalar[i];
                noktalar.push(self.kesisim(e.0, e.1, e.2));
                match haritasi.get(&son) {
                    Some(&s) if !kullanildi[s] => i = s,
                    _ => break,
                }
            }
            if noktalar.len() >= 3 {
                yol.move_to(noktalar[0]);
                for p in &noktalar[1..] {
                    yol.add_line_to(*p);
                }
                yol.close_subpath();
            }
        }
        yol
    }
}

/// Düzleştirilmiş yol: nokta içeride mi (sıfır-olmayan sarım), CGPath.contains gibi.
struct Cokgen {
    halkalar: Vec<Vec<Nokta>>,
}

impl Cokgen {
    fn new(y: &Yol) -> Cokgen {
        let mut halkalar: Vec<Vec<Nokta>> = Vec::new();
        let mut simdiki: Vec<Nokta> = Vec::new();
        let mut son = Nokta::SIFIR;
        const ADIM: usize = 16;
        if let Some(p) = y.yol() {
            for s in p.segments() {
                match s {
                    PathSegment::MoveTo(a) => {
                        if simdiki.len() > 2 {
                            halkalar.push(std::mem::take(&mut simdiki));
                        }
                        simdiki.clear();
                        son = n(a.x, a.y);
                        simdiki.push(son);
                    }
                    PathSegment::LineTo(a) => {
                        son = n(a.x, a.y);
                        simdiki.push(son);
                    }
                    PathSegment::QuadTo(k, a) => {
                        for t in 1..=ADIM {
                            let t = t as f32 / ADIM as f32;
                            let u = 1.0 - t;
                            simdiki.push(n(u * u * son.x + 2.0 * u * t * k.x + t * t * a.x, u * u * son.y + 2.0 * u * t * k.y + t * t * a.y));
                        }
                        son = n(a.x, a.y);
                    }
                    PathSegment::CubicTo(k1, k2, a) => {
                        for t in 1..=ADIM {
                            let t = t as f32 / ADIM as f32;
                            let u = 1.0 - t;
                            let (c0, c1, c2, c3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                            simdiki.push(n(
                                c0 * son.x + c1 * k1.x + c2 * k2.x + c3 * a.x,
                                c0 * son.y + c1 * k1.y + c2 * k2.y + c3 * a.y,
                            ));
                        }
                        son = n(a.x, a.y);
                    }
                    PathSegment::Close => {
                        if simdiki.len() > 2 {
                            halkalar.push(std::mem::take(&mut simdiki));
                        }
                        simdiki.clear();
                    }
                }
            }
        }
        if simdiki.len() > 2 {
            halkalar.push(simdiki);
        }
        Cokgen { halkalar }
    }
    fn icerir(&self, p: Nokta) -> bool {
        let mut sarim = 0i32;
        for h in &self.halkalar {
            for i in 0..h.len() {
                let a = h[i];
                let b = h[(i + 1) % h.len()];
                let sol = (b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y);
                if a.y <= p.y {
                    if b.y > p.y && sol > 0.0 {
                        sarim += 1;
                    }
                } else if b.y <= p.y && sol < 0.0 {
                    sarim -= 1;
                }
            }
        }
        sarim != 0
    }
}

/// Kesik (şekline göre kesilmiş) mıknatısın kenarı: şeklin çevresinde `kalinlik` kadar beyaz pay, dışında ince koyu hat.
/// Şekil, parçalarının birleşimidir. Dönen yol mıknatısın dış hattıdır.
fn kesik_kenar(c: &mut Baglam, parcalar: &[Yol], kalinlik: f32, renk_kodu: u32) -> Yol {
    // sekil ∪ sekil.copy(strokingWithWidth: 2·kalınlık) = her parçanın kendisi ve çizgi alanının birleşimi.
    let mut hepsi: Vec<Yol> = parcalar.to_vec();
    for p in parcalar {
        hepsi.push(cizgi_alani(p, 2.0 * kalinlik));
    }
    let dis = birlesim(&hepsi);
    // Hattın yarısı beyazın altında kalır; dışta ince bir çizgi görünür.
    cizgi(c, &dis, 0x000000, 0.3, 1.1);
    boya(c, &dis, renk_kodu, 1.0, false);
    // Kalın baskının kenarı: alt sağa doğru hafif gri.
    let k = kutu(&dis);
    kirp(c, &dis, false, |c| {
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFF, 0.0), renk(0x000000, 0.0), renk(0x000000, 0.1)], &[0.0, 0.55, 1.0]),
            n(k.min_x(), k.max_y()),
            n(k.max_x(), k.min_y()),
            GRADYAN_UZATMA,
        );
    });
    dis
}

/// Plaketin çerçevesi: dış ve iç hat arasındaki halka, çapraz gradyanla (metal, sır ya da kil).
fn cerceve(c: &mut Baglam, dis: &Yol, ic: &Yol, k: Dikdortgen, hexler: &[u32], konumlar: &[f32]) {
    let mut halka = Yol::new();
    halka.add_path(dis);
    halka.add_path(ic);
    cizgi(c, dis, 0x000000, 0.38, 1.0);
    dogrusal(c, &halka, hexler, konumlar, n(k.min_x(), k.max_y()), n(k.max_x(), k.min_y()), 1.0, true);
    // Kenarın yuvarlaklığı: dışta ince açık çizgi, içe doğru koyu.
    kirp(c, &halka, true, |c| {
        cizgi(c, dis, 0xFFFFFF, 0.4, 1.1);
        cizgi(c, ic, 0x000000, 0.35, 1.3);
    });
}

/// Reçine kubbe: kenarlarda koyulaşma, üst yarıda yumuşak parlama, sol üstte ince ışık çizgisi, altta sönük yansıma.
fn kubbe(c: &mut Baglam, yol: &Yol, r: Dikdortgen) {
    kirp(c, yol, false, |c| {
        // İç gölge: kubbenin kenarı merceklenip koyulaşır.
        let mut disari = Yol::new();
        disari.add_rect(r.ic(-30.0, -30.0));
        disari.add_path(yol);
        c.save_gstate();
        golge_koy(c, 0.0, -0.6, 3.2, renk(0x000000, 0.55));
        c.add_path(&disari);
        c.set_fill_color(r1(0x000000));
        c.fill_path(true);
        c.restore_gstate();
        // Üstte geniş, yumuşak parlama (alt kenarı görünmesin diye sıfıra iner).
        let p = d(r.min_x() + r.w * 0.08, r.min_y() + r.h * 0.5, r.w * 0.84, r.h * 0.6);
        c.save_gstate();
        c.add_ellipse_in(p);
        c.clip(false);
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFF, 0.34), renk(0xFFFFFF, 0.08), renk(0xFFFFFF, 0.0)], &[0.0, 0.55, 1.0]),
            n(0.0, p.max_y()),
            n(0.0, p.min_y() + p.h * 0.2),
            GRADYAN_UZATMA,
        );
        c.restore_gstate();
        // Kenara paralel ince ışık çizgileri: sol üstte parlak, altta sönük.
        let t = Donusum::oteleme(r.mid_x(), r.mid_y())
            .olceklenmis((r.w - 2.8) / r.w, (r.h - 2.8) / r.h)
            .otelenmis(-r.mid_x(), -r.mid_y());
        let ic = yol.donusturulmus(&t);
        c.save_gstate();
        // replacePathWithStrokedPath (0.9 kalınlık, yuvarlak uç ve birleşim) + clip
        c.clip_to_path(&cizgi_alani(&ic, 0.9), false);
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFF, 0.8), renk(0xFFFFFF, 0.0)], &[0.0, 1.0]),
            n(r.min_x() + r.w * 0.08, r.max_y() - r.h * 0.08),
            n(r.min_x() + r.w * 0.42, r.min_y() + r.h * 0.58),
            GRADYAN_UZATMA,
        );
        c.clip_to_rect(d(r.min_x(), r.min_y(), r.w, r.h * 0.3));
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFF, 0.0), renk(0xFFFFFF, 0.32), renk(0xFFFFFF, 0.0)], &[0.0, 0.55, 1.0]),
            n(r.min_x() + r.w * 0.15, 0.0),
            n(r.max_x() - r.w * 0.1, 0.0),
            GRADYAN_UZATMA,
        );
        c.restore_gstate();
    });
}

// MARK: - Düz (yuvarlak düğme)

fn ana_renk(renk_no: i32) -> u32 {
    RAPTIYE_RENKLERI[renk_no.rem_euclid(RAPTIYE_RENKLERI.len() as i32) as usize].1
}

fn duz(c: &mut Baglam, k: Dikdortgen, renk_no: i32) {
    let ana = ana_renk(renk_no);
    let m = k.merkez();
    let govde = daire(m, k.w / 2.0);
    let govde_yolu = Yol::elips(govde);
    // Dış hat (yarısı gövdenin altında kalır).
    cizgi(c, &govde_yolu, karistir(ana, 0x000000, 0.65), 0.55, 0.9);
    // Yan yüz: alta doğru koyulaşan kalınlık.
    dogrusal1(
        c,
        &govde_yolu,
        &[karistir(ana, 0xFFFFFF, 0.25), karistir(ana, 0x000000, 0.45)],
        &[0.0, 1.0],
        n(0.0, govde.max_y()),
        n(0.0, govde.min_y()),
    );
    // Üst yüz: biraz yukarıda, hafif kubbeli.
    let ust = govde.ic(2.0, 2.0).kaydir(0.0, 0.9);
    let ust_yolu = Yol::elips(ust);
    kirp(c, &ust_yolu, false, |c| {
        c.draw_radial_gradient(
            &gr(&[karistir(ana, 0xFFFFFF, 0.4), ana, karistir(ana, 0x000000, 0.16)], &[0.0, 0.5, 1.0], 1.0),
            n(ust.mid_x() - 3.0, ust.mid_y() + 3.5),
            0.0,
            ust.merkez(),
            ust.w * 0.56,
            SONRASI,
        );
        cizgi(c, &ust_yolu, 0xFFFFFF, 0.3, 1.0);
    });
    // Parlama.
    egik_elips(c, n(m.x - 3.6, m.y + 5.3), 3.9, 1.9, 0.42, 0xFFFFFF, 0.62);
    egik_elips(c, n(m.x + 4.6, m.y - 5.0), 1.8, 1.0, 0.42, 0xFFFFFF, 0.25);
}

// MARK: - Nazar boncuğu

fn nazar(c: &mut Baglam, k: Dikdortgen) {
    let m = k.merkez();
    let yaricap = k.w / 2.0;
    let mut r = Rastgele::new(23);
    // El yapımı camdaki gibi hafif yamuk halka.
    let halka = |r: &mut Rastgele, oran: f32, dalga: f32, kayma: Nokta| -> Yol {
        let mut yol = Yol::new();
        let f1 = r.sayi(0.0, 6.3);
        let f2 = r.sayi(0.0, 6.3);
        let adet = 120;
        for i in 0..adet {
            let a = i as f32 / adet as f32 * 2.0 * PI;
            let rr = yaricap * oran * (1.0 + dalga * (0.6 * (2.0 * a + f1).sin() + 0.4 * (3.0 * a + f2).sin()));
            let p = n(m.x + kayma.x + a.cos() * rr, m.y + kayma.y + a.sin() * rr);
            if i == 0 {
                yol.move_to(p);
            } else {
                yol.add_line_to(p);
            }
        }
        yol.close_subpath();
        yol
    };
    let dis = Yol::elips(daire(m, yaricap));
    // Lacivert cam: ortası ışığı geçirir, kenara doğru koyulaşır.
    kirp(c, &dis, false, |c| {
        isinsal(
            c,
            n(m.x - yaricap * 0.12, m.y + yaricap * 0.12),
            yaricap * 1.05,
            &[r1(0x3D7BE6), r1(0x1D4FC0), r1(0x123A9A), r1(0x0A2468)],
            &[0.0, 0.45, 0.75, 1.0],
            1.0,
            0.0,
        );
    });
    // Beyaz, açık mavi ve siyah halkalar.
    let beyaz = halka(&mut r, 0.6, 0.018, n(0.25, -0.2));
    kirp(c, &beyaz, false, |c| {
        isinsal(c, n(m.x - 2.0, m.y + 2.0), yaricap * 0.7, &[r1(0xFFFFFF), r1(0xF1F5FA), r1(0xD3DEED)], &[0.0, 0.6, 1.0], 1.0, 0.0);
    });
    let mavi = halka(&mut r, 0.42, 0.022, n(0.35, -0.1));
    kirp(c, &mavi, false, |c| {
        isinsal(c, n(m.x - 1.5, m.y + 1.5), yaricap * 0.5, &[r1(0x93D6FB), r1(0x4AB2EE), r1(0x2B8AD2)], &[0.0, 0.55, 1.0], 1.0, 0.0);
    });
    let bebek = halka(&mut r, 0.23, 0.03, n(0.45, 0.0));
    kirp(c, &bebek, false, |c| {
        isinsal(c, n(m.x - 0.8, m.y + 0.8), yaricap * 0.28, &[r1(0x2A3450), r1(0x0E1222), r1(0x05070F)], &[0.0, 0.6, 1.0], 1.0, 0.0);
    });
    // Cam derinliği: kenarda koyu halka.
    kirp(c, &dis, false, |c| {
        isinsal(c, m, yaricap, &[renk(0x000020, 0.0), renk(0x000020, 0.0), renk(0x000020, 0.32)], &[0.0, 0.78, 1.0], 1.0, 0.0);
    });
    // Camdaki küçük hava kabarcıkları.
    for _ in 0..6 {
        let a = r.sayi(0.0, 2.0 * PI);
        let uz = r.sayi(yaricap * 0.66, yaricap * 0.9);
        let p = n(m.x + a.cos() * uz, m.y + a.sin() * uz);
        c.set_fill_color(renk(0xFFFFFF, r.sayi(0.2, 0.4)));
        c.fill_ellipse_in(daire(p, r.sayi(0.3, 0.6)));
    }
    // Parlama: sol üstte hilal, küçük parlak nokta, sağ altta sönük yansıma.
    let hilal = cikar(
        &Yol::elips(daire(m, yaricap * 0.88)),
        &Yol::elips(daire(n(m.x + yaricap * 0.17, m.y - yaricap * 0.17), yaricap * 0.9)),
    );
    kirp(c, &hilal, false, |c| {
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFF, 0.7), renk(0xFFFFFF, 0.1)], &[0.0, 1.0]),
            n(m.x - yaricap * 0.6, m.y + yaricap * 0.6),
            m,
            GRADYAN_UZATMA,
        );
    });
    egik_elips(c, n(m.x - yaricap * 0.36, m.y + yaricap * 0.42), 3.4, 1.7, 0.75, 0xFFFFFF, 0.92);
    let alt = cikar(
        &Yol::elips(daire(m, yaricap * 0.86)),
        &Yol::elips(daire(n(m.x - yaricap * 0.08, m.y + yaricap * 0.08), yaricap * 0.86)),
    );
    boya(c, &alt, 0xFFFFFF, 0.22, false);
    // Dış hat.
    cizgi(c, &dis, 0x06163F, 0.85, 0.8);
}

// MARK: - Kız Kulesi

const ALTIN: [u32; 6] = [0xFFF1B5, 0xE7BE5C, 0xA77A26, 0xF3D47E, 0xC0912F, 0x7C5512];
const ALTIN_KONUM: [f32; 6] = [0.0, 0.2, 0.42, 0.6, 0.8, 1.0];

fn kiz_kulesi(c: &mut Baglam, k: Dikdortgen) {
    let dis = Yol::elips(k);
    let ic_k = k.ic(3.0, 3.0);
    let ic = Yol::elips(ic_k);
    cerceve(c, &dis, &ic, k, &ALTIN, &ALTIN_KONUM);
    kirp(c, &ic, false, |c| {
        c.save_gstate();
        c.translate_by(ic_k.min_x(), ic_k.min_y());
        kiz_kulesi_manzarasi(c, ic_k.w, ic_k.h);
        c.restore_gstate();
    });
    kubbe(c, &ic, ic_k);
}

fn kiz_kulesi_manzarasi(c: &mut Baglam, w: f32, h: f32) {
    let ufuk = h * 0.42;
    // Gün batımı göğü.
    c.draw_linear_gradient(
        &gr(&[0x2A2062, 0x6B3889, 0xD1587C, 0xFF9C57, 0xFFDB8E], &[0.0, 0.3, 0.62, 0.86, 1.0], 1.0),
        n(0.0, h),
        n(0.0, ufuk),
        GRADYAN_UZAT,
    );
    // Güneş ve hâlesi (ufka değiyor).
    let gunes = n(w * 0.71, ufuk + 3.6);
    isinsal(c, gunes, 18.0, &[renk(0xFFEFB0, 0.8), renk(0xFFC46E, 0.35), renk(0xFFC46E, 0.0)], &[0.0, 0.35, 1.0], 1.0, 0.0);
    c.set_fill_color(r1(0xFFF7DC));
    c.fill_ellipse_in(daire(gunes, 5.0));
    // Karşı kıyı: alçak tepeler, kubbe ve minareler.
    let mut kiyi = Yol::new();
    kiyi.move_to(n(0.0, ufuk - 1.0));
    kiyi.add_line_to(n(0.0, ufuk + 2.6));
    kiyi.add_quad_curve_to(n(w * 0.36, ufuk + 1.6), n(w * 0.18, ufuk + 4.0));
    kiyi.add_line_to(n(w * 0.36, ufuk - 1.0));
    kiyi.close_subpath();
    kiyi.move_to(n(w * 0.8, ufuk - 1.0));
    kiyi.add_quad_curve_to(n(w, ufuk + 2.4), n(w * 0.88, ufuk + 2.8));
    kiyi.add_line_to(n(w, ufuk - 1.0));
    kiyi.close_subpath();
    boya(c, &kiyi, 0x5B3268, 1.0, false);
    c.set_fill_color(r1(0x5B3268));
    let cx = w * 0.17;
    c.fill_rect(d(cx - 3.4, ufuk + 1.5, 6.8, 1.8));
    c.add_arc(n(cx, ufuk + 3.2), 2.6, 0.0, PI, false);
    c.fill_path(false);
    for mx in [cx - 4.6, cx + 4.6] {
        c.fill_rect(d(mx - 0.3, ufuk + 1.5, 0.6, 6.5));
        c.move_to(n(mx - 0.35, ufuk + 8.0));
        c.add_line_to(n(mx, ufuk + 9.6));
        c.add_line_to(n(mx + 0.35, ufuk + 8.0));
        c.fill_path(false);
    }
    // Deniz.
    c.save_gstate();
    c.clip_to_rect(d(0.0, 0.0, w, ufuk));
    c.draw_linear_gradient(
        &gr(&[0xF3A672, 0xC2617E, 0x5A3576, 0x251C4E], &[0.0, 0.28, 0.66, 1.0], 1.0),
        n(0.0, ufuk),
        Nokta::SIFIR,
        GRADYAN_UZATMA,
    );
    c.restore_gstate();
    // Güneşin denizdeki yansıması.
    for i in 0..9 {
        let fi = i as f32;
        let y = ufuk - 1.2 - fi * 2.1;
        let g = 9.5 - fi * 0.85;
        c.set_fill_color(renk(0xFFE7AE, 0.75 - fi * 0.07));
        c.fill_rect(d(gunes.x - g / 2.0 + (fi * 1.7).sin() * 0.8, y, g, 0.9));
    }
    // Dalgacıklar.
    let mut r = Rastgele::new(3);
    c.set_fill_color(renk(0xFFD0A0, 0.28));
    for _ in 0..14 {
        let y = r.sayi(2.0, ufuk - 2.0);
        let x = r.sayi(0.0, w - 4.0);
        let g = r.sayi(1.5, 4.0);
        c.fill_rect(d(x, y, g, 0.45));
    }
    // Kız Kulesi ve adacığı.
    kiz_kulesi_silueti(c, w * 0.41, ufuk - 7.6);
    // Martılar.
    c.set_stroke_color(renk(0x2A1A3C, 0.85));
    c.set_line_width(0.6);
    for (mx, my, s) in [(w * 0.2, h * 0.8, 1.0f32), (w * 0.29, h * 0.72, 0.8), (w * 0.55, h * 0.86, 0.65)] {
        c.move_to(n(mx - 2.0 * s, my + 0.5 * s));
        c.add_quad_curve_to(n(mx, my), n(mx - 1.0 * s, my + 1.3 * s));
        c.add_quad_curve_to(n(mx + 2.0 * s, my + 0.5 * s), n(mx + 1.0 * s, my + 1.3 * s));
        c.stroke_path();
    }
    // Yazı.
    let yazi = kalin_metin_yolu("İstanbul", &font("SnellRoundhand-Black", ISTANBUL_PUNTOSU), ISTANBUL_KALINLIGI);
    let bb = kutu(&yazi);
    let yer = tasi(&yazi, w / 2.0 - bb.mid_x(), 3.6 - bb.min_y());
    c.save_gstate();
    golge_koy(c, 0.0, -0.4, 1.2, renk(0x1A1030, 0.7));
    boya(c, &yer, 0xFFF4E0, 1.0, false);
    c.restore_gstate();
}

/// Mac'teki Snell Roundhand Black'in yerine gömülü Great Vibes: daha ince ve küçük olduğu için biraz büyütülür ve kalınlaştırılır.
const ISTANBUL_PUNTOSU: f32 = 11.8;
const ISTANBUL_KALINLIGI: f32 = 0.35;

/// Metin yolu; `kalinlik` > 0 ise glif hatları o kalınlıkta şişirilir (yazı tipi Mac'tekinden inceyse).
fn kalin_metin_yolu(metin: &str, f: &Font, kalinlik: f32) -> Yol {
    let yol = metin_yolu(metin, f);
    if kalinlik <= 0.0 {
        return yol;
    }
    let alan = cizgi_alani(&yol, kalinlik);
    birlesim(&[yol, alan])
}

fn kiz_kulesi_silueti(c: &mut Baglam, x: f32, y: f32) {
    let siluet = r1(0x2A1A3C);
    c.set_fill_color(siluet);
    // Kayalık adacık.
    let mut ada = Yol::new();
    ada.move_to(n(x - 15.0, y - 0.6));
    ada.add_curve_to(n(x - 9.5, y + 2.6), n(x - 13.0, y + 1.4), n(x - 11.5, y + 2.4));
    ada.add_line_to(n(x + 10.5, y + 2.6));
    ada.add_curve_to(n(x + 16.0, y - 0.6), n(x + 12.5, y + 2.4), n(x + 14.5, y + 1.2));
    ada.close_subpath();
    c.add_path(&ada);
    c.fill_path(false);
    // Rıhtım duvarı.
    c.fill_rect(d(x - 10.0, y + 2.4, 20.5, 2.8));
    // Soldaki alçak yapı ve küçük kubbesi.
    c.fill_rect(d(x - 9.2, y + 5.0, 6.6, 4.2));
    c.fill_ellipse_in(d(x - 8.0, y + 7.4, 4.2, 3.8));
    c.fill_rect(d(x - 6.1, y + 10.8, 0.4, 1.4));
    // Sağdaki çatılı yapı.
    c.fill_rect(d(x + 3.0, y + 5.0, 7.0, 3.6));
    c.move_to(n(x + 2.6, y + 8.5));
    c.add_line_to(n(x + 6.5, y + 10.6));
    c.add_line_to(n(x + 10.4, y + 8.5));
    c.fill_path(false);
    // Kule: gövde, balkon silmesi, köşk, külah, direk.
    c.fill_rect(d(x - 3.3, y + 5.0, 6.6, 14.5));
    c.fill_rect(d(x - 4.3, y + 19.2, 8.6, 1.4));
    c.fill_rect(d(x - 2.8, y + 20.5, 5.6, 4.2));
    c.move_to(n(x - 3.6, y + 24.6));
    c.add_quad_curve_to(n(x, y + 31.0), n(x - 1.2, y + 27.0));
    c.add_quad_curve_to(n(x + 3.6, y + 24.6), n(x + 1.2, y + 27.0));
    c.fill_path(false);
    c.fill_rect(d(x - 0.25, y + 30.5, 0.5, 4.4));
    // Bayrak.
    c.set_fill_color(r1(0xE53935));
    c.move_to(n(x + 0.25, y + 34.9));
    c.add_quad_curve_to(n(x + 3.2, y + 34.7), n(x + 1.8, y + 35.4));
    c.add_line_to(n(x + 3.2, y + 33.1));
    c.add_quad_curve_to(n(x + 0.25, y + 33.3), n(x + 1.8, y + 33.8));
    c.fill_path(false);
    // Batan güneşin kenar ışığı (sağ kenarlar).
    c.set_fill_color(renk(0xFF9E62, 0.55));
    c.fill_rect(d(x + 2.8, y + 5.0, 0.5, 14.2));
    c.fill_rect(d(x + 2.3, y + 20.6, 0.5, 4.0));
    // Işıklı pencereler.
    c.set_fill_color(renk(0xFFC86E, 0.95));
    for (px, py) in [
        (x - 1.6, y + 8.0),
        (x + 0.6, y + 8.0),
        (x - 1.6, y + 12.5),
        (x + 0.6, y + 12.5),
        (x - 1.6, y + 16.5),
        (x - 1.6, y + 21.8),
        (x + 0.6, y + 21.8),
        (x - 7.6, y + 6.4),
        (x - 5.0, y + 6.4),
        (x + 5.0, y + 6.2),
        (x + 7.5, y + 6.2),
    ] {
        c.fill_rect(d(px, py, 1.0, 1.4));
    }
    // Denizdeki yansıması.
    c.set_fill_color(renk(0x2A1A3C, 0.35));
    for i in 0..4 {
        let g = 18.0 - i as f32 * 4.0;
        c.fill_rect(d(x - g / 2.0 + (i % 2) as f32 * 0.8, y - 2.0 - i as f32 * 1.6, g, 0.8));
    }
}

// MARK: - Galata Kulesi

/// Üstü yarım daire kemerli plaket.
fn kemer(r: Dikdortgen, kose: f32) -> Yol {
    let yaricap = r.w / 2.0;
    let mut yol = Yol::new();
    yol.move_to(n(r.min_x(), r.max_y() - yaricap));
    yol.add_arc(n(r.mid_x(), r.max_y() - yaricap), yaricap, PI, 0.0, true);
    yol.add_line_to(n(r.max_x(), r.min_y() + kose));
    yol.add_arc_tangent(n(r.max_x(), r.min_y()), n(r.max_x() - kose, r.min_y()), kose);
    yol.add_line_to(n(r.min_x() + kose, r.min_y()));
    yol.add_arc_tangent(n(r.min_x(), r.min_y()), n(r.min_x(), r.min_y() + kose), kose);
    yol.close_subpath();
    yol
}

fn galata(c: &mut Baglam, k: Dikdortgen) {
    let dis = kemer(k, 6.0);
    let ic_k = k.ic(3.0, 3.0);
    let ic = kemer(ic_k, 3.5);
    cerceve(c, &dis, &ic, k, &[0xFFFFFF, 0xF6F3EC, 0xE2DCD0, 0xF4F0E8, 0xCBC3B5], &[0.0, 0.3, 0.55, 0.75, 1.0]);
    cizgi(c, &kemer(k.ic(1.5, 1.5), 4.8), 0x1F4FA3, 0.9, 0.7);
    kirp(c, &ic, false, |c| {
        c.save_gstate();
        c.translate_by(ic_k.min_x(), ic_k.min_y());
        galata_manzarasi(c, ic_k.w, ic_k.h);
        c.restore_gstate();
    });
    kubbe(c, &ic, ic_k);
}

fn galata_manzarasi(c: &mut Baglam, w: f32, h: f32) {
    let ufuk: f32 = 12.0;
    // Akşam göğü.
    c.draw_linear_gradient(
        &gr(&[0x111C47, 0x22397A, 0x4A6DB2, 0x9AA3C9, 0xF0B07A], &[0.0, 0.38, 0.68, 0.86, 1.0], 1.0),
        n(0.0, h),
        n(0.0, ufuk + 2.0),
        GRADYAN_UZAT,
    );
    // Yıldızlar.
    let mut r = Rastgele::new(41);
    for _ in 0..12 {
        let px = r.sayi(3.0, w - 3.0);
        let py = r.sayi(h * 0.6, h - 3.0);
        c.set_fill_color(renk(0xFFFFFF, r.sayi(0.45, 0.9)));
        c.fill_ellipse_in(daire(n(px, py), r.sayi(0.22, 0.42)));
    }
    // Hilal.
    let ay = n(w * 0.22, h * 0.8);
    isinsal(c, ay, 8.0, &[renk(0xFFF2C0, 0.3), renk(0xFFF2C0, 0.0)], &[0.0, 1.0], 1.0, 0.0);
    let hilal = cikar(&Yol::elips(daire(ay, 3.6)), &Yol::elips(daire(n(ay.x + 1.7, ay.y + 0.9), 3.1)));
    boya(c, &hilal, 0xFFF3C6, 1.0, false);
    // Kulenin çevresindeki ışık.
    isinsal(c, n(w / 2.0, 34.0), 18.0, &[renk(0xFFD9A0, 0.3), renk(0xFFD9A0, 0.0)], &[0.0, 1.0], 1.0, 0.0);
    // Karşı kıyı: alçak yapılar ve iki cami (uzakta, biraz açık tonda).
    let uzak: u32 = 0x34477E;
    c.set_fill_color(r1(uzak));
    c.fill_rect(d(0.0, ufuk - 1.0, w, 3.0));
    cami_silueti(c, 9.6, ufuk + 3.4, 0.92, uzak);
    cami_silueti(c, 35.0, ufuk + 3.0, 0.8, uzak);
    c.set_fill_color(renk(0xFFCF66, 0.75));
    for (px, py) in [(4.6f32, ufuk + 0.4), (8.8, ufuk + 0.9), (12.6, ufuk + 0.4), (32.2, ufuk + 0.8), (37.4, ufuk + 0.4), (41.0, ufuk + 0.9)] {
        c.fill_rect(d(px, py, 0.7, 0.9));
    }
    // Ön tepe: Galata'nın evleri, ortada kule.
    let koyu: u32 = 0x18224A;
    let tepe_y = |x: f32| -> f32 { ufuk + 0.4 + 8.4 * (-((x - w / 2.0) / (w * 0.24)).powi(2)).exp() };
    let mut tepe = Yol::new();
    tepe.move_to(n(0.0, ufuk - 1.0));
    let mut tx: f32 = 0.0;
    while tx <= w + 0.5 {
        tepe.add_line_to(n(tx, tepe_y(tx)));
        tx += 1.0;
    }
    tepe.add_line_to(n(w, ufuk - 1.0));
    tepe.close_subpath();
    boya(c, &tepe, koyu, 1.0, false);
    c.set_fill_color(r1(koyu));
    let evler: [(f32, f32, f32); 6] = [(6.6, 3.6, 2.8), (10.4, 3.8, 3.6), (14.2, 3.6, 3.8), (26.6, 3.6, 3.8), (30.2, 3.8, 3.4), (34.0, 3.6, 2.8)];
    for &(ex, eg, eb) in &evler {
        let ey = tepe_y(ex + eg / 2.0) - 1.6;
        c.fill_rect(d(ex, ey, eg, eb));
        c.move_to(n(ex - 0.4, ey + eb));
        c.add_line_to(n(ex + eg / 2.0, ey + eb + 1.5));
        c.add_line_to(n(ex + eg + 0.4, ey + eb));
        c.fill_path(false);
    }
    c.set_fill_color(renk(0xFFCF66, 0.9));
    for (i, &(ex, eg, eb)) in evler.iter().enumerate() {
        let ey = tepe_y(ex + eg / 2.0) - 1.6;
        c.fill_rect(d(ex + if i % 2 == 0 { 0.8 } else { 2.1 }, ey + eb * 0.45, 0.9, 1.1));
    }
    // Kule.
    galata_kulesi(c, w / 2.0, ufuk + 7.5);
    // Haliç: koyu su, ışıkların yansımaları.
    c.save_gstate();
    c.clip_to_rect(d(0.0, 0.0, w, ufuk - 1.0));
    c.draw_linear_gradient(&gr(&[0x2A3F7A, 0x0F1A3E], &[0.0, 1.0], 1.0), n(0.0, ufuk), Nokta::SIFIR, GRADYAN_UZATMA);
    for i in 0..6 {
        let fi = i as f32;
        let g = 4.6 - fi * 0.55;
        c.set_fill_color(renk(0xF3D9A8, 0.5 - fi * 0.07));
        c.fill_rect(d(w / 2.0 - g / 2.0 + (fi * 2.1).sin() * 0.6, ufuk - 2.6 - fi * 1.7, g, 0.7));
    }
    for _ in 0..12 {
        c.set_fill_color(renk(0xFFCF66, r.sayi(0.25, 0.6)));
        let x = r.sayi(1.0, w - 3.0);
        let y = r.sayi(1.0, ufuk - 3.0);
        let g = r.sayi(0.8, 2.4);
        c.fill_rect(d(x, y, g, 0.5));
    }
    c.restore_gstate();
}

/// Kubbe ve iki minareli cami silueti; (x, y) gövdenin üst kenarının ortası.
fn cami_silueti(c: &mut Baglam, x: f32, y: f32, s: f32, renk_kodu: u32) {
    c.set_fill_color(r1(renk_kodu));
    c.fill_rect(d(x - 6.0 * s, y - 5.0, 12.0 * s, 5.0 + 1.2 * s));
    c.fill_ellipse_in(d(x - 6.4 * s, y - 0.2 * s, 4.6 * s, 3.4 * s));
    c.fill_ellipse_in(d(x + 1.8 * s, y - 0.2 * s, 4.6 * s, 3.4 * s));
    c.fill_rect(d(x - 3.4 * s, y + 1.0 * s, 6.8 * s, 1.4 * s));
    c.move_to(n(x + 3.7 * s, y + 2.3 * s));
    c.add_arc(n(x, y + 2.3 * s), 3.7 * s, 0.0, PI, false);
    c.fill_path(false);
    c.fill_rect(d(x - 0.2 * s, y + 5.8 * s, 0.4 * s, 1.4 * s));
    for mx in [x - 8.4 * s, x + 8.4 * s] {
        c.fill_rect(d(mx - 0.55 * s, y - 5.0, 1.1 * s, 5.0 + 11.0 * s));
        c.fill_rect(d(mx - 0.95 * s, y + 7.0 * s, 1.9 * s, 0.6 * s));
        c.move_to(n(mx - 0.6 * s, y + 11.0 * s));
        c.add_line_to(n(mx, y + 13.8 * s));
        c.add_line_to(n(mx + 0.6 * s, y + 11.0 * s));
        c.fill_path(false);
    }
}

/// Küçük kemerli pencere; `alt` pencerenin alt ortası.
fn pencere(c: &mut Baglam, alt: Nokta, yarim: f32, boy: f32, h: u32, a: f32) {
    let mut yol = Yol::new();
    yol.move_to(n(alt.x - yarim, alt.y));
    yol.add_line_to(n(alt.x - yarim, alt.y + boy - yarim));
    yol.add_arc(n(alt.x, alt.y + boy - yarim), yarim, PI, 0.0, true);
    yol.add_line_to(n(alt.x + yarim, alt.y));
    yol.close_subpath();
    boya(c, &yol, h, a, false);
}

/// Taş gövdeli, balkonlu, konik çatılı kule; (x, y) gövdenin tabanının ortası.
fn galata_kulesi(c: &mut Baglam, x: f32, y: f32) {
    let govde_boyu: f32 = 23.5;
    let (alt_g, ust_g): (f32, f32) = (6.5, 5.8);
    let mut govde = Yol::new();
    govde.move_to(n(x - alt_g, y));
    govde.add_line_to(n(x + alt_g, y));
    govde.add_line_to(n(x + ust_g, y + govde_boyu));
    govde.add_line_to(n(x - ust_g, y + govde_boyu));
    govde.close_subpath();
    dogrusal1(
        c,
        &govde,
        &[0xA9784A, 0xE9CC98, 0xF8E7C4, 0xE2C08C, 0x8E6238],
        &[0.0, 0.28, 0.45, 0.72, 1.0],
        n(x - alt_g, 0.0),
        n(x + alt_g, 0.0),
    );
    // Taş sıraları.
    kirp(c, &govde, false, |c| {
        c.set_fill_color(renk(0x6B4A2A, 0.14));
        let mut yy = y + 3.0;
        while yy < y + govde_boyu {
            c.fill_rect(d(x - alt_g, yy, 2.0 * alt_g, 0.35));
            yy += 2.6;
        }
    });
    // Pencereler: iki sıra küçük kemerli pencere, bazıları ışıklı.
    for (i, py) in [y + 4.5, y + 9.5, y + 14.5, y + 19.0].into_iter().enumerate() {
        for (j, px) in [x - 2.6, x + 2.4].into_iter().enumerate() {
            pencere(c, n(px, py), 0.75, 2.0, if (i + j) % 3 == 0 { 0xFFCF66 } else { 0x2A2342 }, 1.0);
        }
    }
    // Balkon katı.
    let balkon_y = y + govde_boyu;
    c.set_fill_color(r1(0x4A3428));
    c.fill_rect(d(x - 7.9, balkon_y - 0.5, 15.8, 0.9));
    dogrusal1(
        c,
        &Yol::dikdortgen(d(x - 7.5, balkon_y + 0.4, 15.0, 3.2)),
        &[0xB0844F, 0xF1DDB2, 0xD8B582, 0x8A6038],
        &[0.0, 0.35, 0.7, 1.0],
        n(x - 7.5, 0.0),
        n(x + 7.5, 0.0),
    );
    for i in 0..5 {
        pencere(c, n(x - 5.6 + i as f32 * 2.8, balkon_y + 0.9), 0.8, 2.3, 0xFFD27A, 1.0);
    }
    c.set_fill_color(r1(0x3A2A20));
    c.fill_rect(d(x - 7.9, balkon_y + 3.5, 15.8, 0.6));
    // Konik çatı.
    let cati_y = balkon_y + 4.0;
    let tepe = n(x, cati_y + 13.0);
    let mut cati = Yol::new();
    cati.move_to(n(x - 7.6, cati_y));
    cati.add_quad_curve_to(tepe, n(x - 3.6, cati_y + 4.5));
    cati.add_quad_curve_to(n(x + 7.6, cati_y), n(x + 3.6, cati_y + 4.5));
    cati.close_subpath();
    dogrusal1(c, &cati, &[0x7D8AA6, 0x56627E, 0x343D57, 0x262C40], &[0.0, 0.35, 0.7, 1.0], n(x - 7.6, 0.0), n(x + 7.6, 0.0));
    kirp(c, &cati, false, |c| {
        for i in -3..=3 {
            c.move_to(n(x + i as f32 * 2.1, cati_y));
            c.add_line_to(tepe);
        }
        c.set_stroke_color(renk(0x000000, 0.18));
        c.set_line_width(0.3);
        c.stroke_path();
    });
    // Alem.
    c.set_fill_color(r1(0xE9C46A));
    c.fill_rect(d(x - 0.25, tepe.y - 0.5, 0.5, 3.0));
    c.fill_ellipse_in(daire(n(x, tepe.y + 0.8), 0.65));
}

// MARK: - Kapadokya

fn kapadokya(c: &mut Baglam, k: Dikdortgen) {
    let dis = Yol::yuvarlak(k, 10.0, 10.0);
    let ic_k = k.ic(3.0, 3.0);
    let ic = Yol::yuvarlak(ic_k, 7.5, 7.5);
    cerceve(c, &dis, &ic, k, &[0xE8A37A, 0xC96B44, 0xA04B2C, 0xD7835A, 0x8A3C20], &[0.0, 0.25, 0.5, 0.72, 1.0]);
    kirp(c, &ic, false, |c| {
        c.save_gstate();
        c.translate_by(ic_k.min_x(), ic_k.min_y());
        kapadokya_manzarasi(c, ic_k.w, ic_k.h);
        c.restore_gstate();
    });
    kubbe(c, &ic, ic_k);
}

fn kapadokya_manzarasi(c: &mut Baglam, w: f32, h: f32) {
    // Sabah göğü.
    c.draw_linear_gradient(
        &gr(&[0x6FAEE0, 0xA9D0EC, 0xF3D3BC, 0xFCE3C0], &[0.0, 0.45, 0.82, 1.0], 1.0),
        n(0.0, h),
        n(0.0, h * 0.42),
        GRADYAN_UZAT,
    );
    isinsal(c, n(w * 0.82, h * 0.44), 22.0, &[renk(0xFFF4D6, 0.7), renk(0xFFF4D6, 0.0)], &[0.0, 1.0], 1.0, 0.0);
    // Uzak yayla.
    let mut yayla = Yol::new();
    yayla.move_to(n(0.0, 16.0));
    for (x, y) in [(0.0, 24.5), (8.0, 25.5), (14.0, 24.0), (24.0, 24.4), (29.0, 27.0), (44.0, 27.2), (50.0, 24.0), (62.0, 25.2), (w, 24.0), (w, 16.0)] {
        yayla.add_line_to(n(x, y));
    }
    yayla.close_subpath();
    boya(c, &yayla, 0xD9B3AA, 1.0, false);
    // Uzak balonlar (pus içinde).
    balon(c, w * 0.53, h * 0.6, 3.8, 4.8, [0x43A047, 0xFDD835], 0.35);
    balon(c, w * 0.08, h * 0.76, 4.4, 5.5, [0xEC407A, 0xFFFFFF], 0.3);
    balon(c, w * 0.42, h * 0.84, 2.8, 3.5, [0xE53935, 0xFDD835], 0.4);
    balon(c, w * 0.74, h * 0.52, 2.6, 3.2, [0xFDD835, 0x1E88E5], 0.45);
    // Orta tepeler.
    let mut tepeler = Yol::new();
    tepeler.move_to(n(0.0, 8.0));
    tepeler.add_line_to(n(0.0, 19.0));
    tepeler.add_curve_to(n(40.0, 19.0), n(12.0, 22.5), n(26.0, 17.0));
    tepeler.add_curve_to(n(w, 20.0), n(52.0, 21.5), n(62.0, 21.0));
    tepeler.add_line_to(n(w, 8.0));
    tepeler.close_subpath();
    boya(c, &tepeler, 0xE5BA92, 1.0, false);
    // Arka sıra peri bacaları (soluk).
    for (x, y, bb, g, sapka) in [(6.5f32, 15.0f32, 11.0f32, 6.2f32, true), (14.5, 16.0, 14.0, 7.0, true), (55.0, 16.0, 12.0, 6.4, true), (63.0, 15.0, 8.5, 6.0, false), (38.5, 16.5, 7.0, 5.4, false)] {
        peribacasi(c, x, y, bb, g, sapka, 0.32, false);
    }
    // Ön sıra peri bacaları.
    peribacasi(c, 11.5, 4.0, 12.0, 10.0, false, 0.0, true);
    peribacasi(c, 23.0, 5.0, 21.0, 10.5, true, 0.0, true);
    peribacasi(c, 33.5, 5.0, 15.0, 9.5, true, 0.0, false);
    peribacasi(c, 46.0, 5.0, 25.0, 11.5, true, 0.0, true);
    peribacasi(c, 58.5, 4.0, 14.0, 10.5, false, 0.0, true);
    // Ön zemin ve çalılar.
    let mut zemin = Yol::new();
    zemin.move_to(n(0.0, 0.0));
    zemin.add_line_to(n(0.0, 7.0));
    zemin.add_curve_to(n(w, 6.5), n(w * 0.3, 4.5), n(w * 0.7, 9.0));
    zemin.add_line_to(n(w, 0.0));
    zemin.close_subpath();
    dogrusal1(c, &zemin, &[0xE7B585, 0xCF9563], &[0.0, 1.0], n(0.0, 8.0), Nokta::SIFIR);
    let mut r = Rastgele::new(19);
    for _ in 0..9 {
        let px = r.sayi(2.0, w - 2.0);
        let py = r.sayi(1.0, 5.0);
        c.set_fill_color(r1(if r.sayi(0.0, 1.0) < 0.5 { 0x6F8A3A } else { 0x8A9B45 }));
        let rx = r.sayi(1.2, 2.2);
        let ry = r.sayi(0.8, 1.3);
        c.fill_ellipse_in(elips(n(px, py), rx, ry));
    }
    // Yakın balonlar.
    balon(c, w * 0.27, h * 0.6, 12.0, 15.5, [0xE53935, 0xFDD835], 0.0);
    balon(c, w * 0.6, h * 0.74, 8.0, 10.0, [0x1E88E5, 0xFFFFFF], 0.06);
    balon(c, w * 0.86, h * 0.63, 6.2, 8.0, [0xFB8C00, 0x8E24AA], 0.12);
}

/// Sıcak hava balonu: dilimli zarf, sepet ve ipleri. (x, y) zarfın ağzı; `g` genişlik, `bb` zarfın boyu.
#[allow(clippy::too_many_arguments)]
fn balon(c: &mut Baglam, x: f32, y: f32, g: f32, bb: f32, renkler: [u32; 2], pus: f32) {
    let pus_rengi: u32 = 0xDCE8F2;
    let birinci = karistir(renkler[0], pus_rengi, pus);
    let ikinci = karistir(renkler[1], pus_rengi, pus);
    let yaricap = g / 2.0;
    let ekvator = y + bb - yaricap;
    let agiz = g * 0.15;
    let mut zarf = Yol::new();
    zarf.move_to(n(x - agiz, y));
    zarf.add_curve_to(
        n(x - yaricap, ekvator),
        n(x - yaricap * 0.55, y + (ekvator - y) * 0.35),
        n(x - yaricap, ekvator - (ekvator - y) * 0.45),
    );
    zarf.add_arc(n(x, ekvator), yaricap, PI, 0.0, true);
    zarf.add_curve_to(
        n(x + agiz, y),
        n(x + yaricap, ekvator - (ekvator - y) * 0.45),
        n(x + yaricap * 0.55, y + (ekvator - y) * 0.35),
    );
    zarf.close_subpath();
    boya(c, &zarf, birinci, 1.0, false);
    for (i, s) in [0.66f32, 0.3].into_iter().enumerate() {
        let t = Donusum::oteleme(x, 0.0).olceklenmis(s, 1.0).otelenmis(-x, 0.0);
        let dilim = zarf.donusturulmus(&t);
        boya(c, &dilim, if i == 0 { ikinci } else { birinci }, 1.0, false);
    }
    kirp(c, &zarf, false, |c| {
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFF, 0.3), renk(0xFFFFFF, 0.0), renk(0x000000, 0.3)], &[0.0, 0.45, 1.0]),
            n(x - yaricap, 0.0),
            n(x + yaricap, 0.0),
            GRADYAN_UZATMA,
        );
    });
    if g > 5.0 {
        parilti(c, n(x - yaricap * 0.4, ekvator + yaricap * 0.4), yaricap * 0.45, 0.45, 1.0, 0.0);
    }
    // İpler ve sepet.
    let sepet_g = (g * 0.2).max(1.0);
    let sepet_y = y - (bb * 0.2).max(1.4);
    c.set_stroke_color(renk(karistir(0x4A3220, pus_rengi, pus), 0.85));
    c.set_line_width((g * 0.03).max(0.25));
    c.stroke_line_segments(&[
        n(x - agiz, y),
        n(x - sepet_g / 2.0, sepet_y + sepet_g * 0.7),
        n(x + agiz, y),
        n(x + sepet_g / 2.0, sepet_y + sepet_g * 0.7),
    ]);
    c.set_fill_color(r1(karistir(0x6D4C2E, pus_rengi, pus)));
    c.fill_rect(d(x - sepet_g / 2.0, sepet_y, sepet_g, sepet_g * 0.75));
}

/// Peri bacası: koni biçimli tüf, kimisinin tepesinde koyu bazalt şapka. (x, y) tabanın ortası.
#[allow(clippy::too_many_arguments)]
fn peribacasi(c: &mut Baglam, x: f32, y: f32, bb: f32, g: f32, sapka: bool, pus: f32, kapi: bool) {
    let pus_rengi: u32 = 0xF2DCCB;
    let mut yol = Yol::new();
    yol.move_to(n(x - g / 2.0, y));
    yol.add_curve_to(n(x - g * 0.17, y + bb * 0.94), n(x - g * 0.34, y + bb * 0.25), n(x - g * 0.2, y + bb * 0.6));
    yol.add_curve_to(n(x + g * 0.17, y + bb * 0.94), n(x - g * 0.15, y + bb + g * 0.12), n(x + g * 0.15, y + bb + g * 0.12));
    yol.add_curve_to(n(x + g / 2.0, y), n(x + g * 0.2, y + bb * 0.6), n(x + g * 0.34, y + bb * 0.25));
    yol.close_subpath();
    let acik = karistir(0xF7DFBD, pus_rengi, pus);
    let orta = karistir(0xE6BF93, pus_rengi, pus);
    let koyu = karistir(0xBF8C60, pus_rengi, pus);
    dogrusal1(c, &yol, &[acik, orta, koyu], &[0.1, 0.5, 1.0], n(x - g / 2.0, 0.0), n(x + g / 2.0, 0.0));
    // Aşınma çizgileri.
    kirp(c, &yol, false, |c| {
        c.set_stroke_color(renk(karistir(0x9A6A42, pus_rengi, pus), 0.22));
        c.set_line_width(0.35);
        for o in [-0.22f32, 0.05, 0.28] {
            c.move_to(n(x + g * o, y));
            c.add_quad_curve_to(n(x + g * o * 0.3, y + bb * 0.85), n(x + g * o * 0.9, y + bb * 0.5));
        }
        c.stroke_path();
    });
    if sapka {
        let sy = y + bb + g * 0.02;
        let mut sapka_yolu = Yol::new();
        sapka_yolu.add_ellipse_in(d(x - g * 0.34, sy - g * 0.1, g * 0.68, g * 0.22));
        sapka_yolu.add_ellipse_in(d(x - g * 0.19, sy - g * 0.02, g * 0.38, g * 0.32));
        dogrusal1(
            c,
            &sapka_yolu,
            &[karistir(0x9A7966, pus_rengi, pus), karistir(0x5C4234, pus_rengi, pus)],
            &[0.0, 1.0],
            n(x - g * 0.3, 0.0),
            n(x + g * 0.3, 0.0),
        );
    }
    if kapi {
        let renk_kodu = karistir(0x5A3524, pus_rengi, pus);
        pencere(c, n(x - g * 0.06, y + bb * 0.1), (g * 0.07).max(0.6), (g * 0.2).max(1.6), renk_kodu, 1.0);
        pencere(c, n(x + g * 0.12, y + bb * 0.42), (g * 0.05).max(0.45), (g * 0.12).max(1.0), renk_kodu, 1.0);
    }
}

// MARK: - Çay bardağı

const BARDAK_AGZI: f32 = 11.2;

fn cay(c: &mut Baglam, k: Dikdortgen) {
    let a = k.ic(2.2, 2.2);
    let cx = a.mid_x();
    // Tabak.
    let tabak_m = n(cx, a.min_y() + 5.0);
    let tabak = Yol::elips(elips(tabak_m, a.w / 2.0, 4.4));
    let tabak_alt = Yol::elips(elips(n(cx, tabak_m.y - 1.2), a.w / 2.0 - 1.6, 3.6));
    // Bardak.
    let taban = tabak_m.y + 0.6;
    let agiz_y = a.max_y() - 1.6;
    let bardak = bardak_yolu(cx, taban, agiz_y);
    let bardak_ici = Cokgen::new(&bardak);
    let bardak_sag = kutu(&bardak).max_x() + 1.0;
    let agiz_elips = Yol::elips(elips(n(cx, agiz_y), BARDAK_AGZI - 0.3, 1.6));
    kesik_kenar(c, &[tabak.clone(), tabak_alt.clone(), bardak.clone(), agiz_elips.clone()], 2.2, 0xFFFFFF);
    // Tabak: kalınlığı, üst yüzü, kırmızı kenar şeridi ve yaldız çizgi.
    boya(c, &tabak_alt, 0xB9B2A8, 1.0, false);
    dogrusal1(c, &tabak, &[0xFFFFFF, 0xEFECE6, 0xD9D4CB], &[0.0, 0.6, 1.0], n(0.0, tabak_m.y + 4.4), n(0.0, tabak_m.y - 4.4));
    let mut serit = Yol::new();
    serit.add_path(&tabak);
    serit.add_ellipse_in(elips(tabak_m, a.w / 2.0 - 1.8, 3.4));
    boya(c, &serit, 0xC62828, 1.0, true);
    cizgi(c, &Yol::elips(elips(tabak_m, a.w / 2.0 - 2.2, 3.2)), 0xD9AE45, 0.9, 0.45);
    boya(c, &Yol::elips(elips(n(cx, tabak_m.y + 0.3), 8.0, 2.0)), 0x000000, 0.08, false);
    // Bardağın içi: kalın cam dip, çay, çayın yüzü, boş kısım.
    let cay_ust = agiz_y - 5.2;
    kirp(c, &bardak, false, |c| {
        // Tavşan kanı çay: kenarlarda koyu, ortada ışığı geçiren kırmızı.
        c.draw_linear_gradient(
            &gr(&[0x6A1308, 0xA82A12, 0xD9542A, 0xE8743A, 0xB8361A, 0x5E1006], &[0.0, 0.18, 0.4, 0.52, 0.8, 1.0], 1.0),
            n(cx - 12.0, 0.0),
            n(cx + 12.0, 0.0),
            GRADYAN_UZATMA,
        );
        // Belde biraz daha koyu, dipte ışık toplanır.
        c.draw_linear_gradient(
            &gradyan(
                &[renk(0xFFB070, 0.35), renk(0x000000, 0.0), renk(0x000000, 0.12), renk(0x000000, 0.0)],
                &[0.0, 0.25, 0.5, 1.0],
            ),
            n(0.0, taban + 3.0),
            n(0.0, cay_ust),
            GRADYAN_UZATMA,
        );
        // Kalın cam dip.
        c.set_fill_color(renk(0xF4E3DA, 0.92));
        c.fill_rect(d(cx - 12.0, taban - 2.0, 24.0, 5.0));
        c.set_fill_color(renk(0xE07A50, 0.35));
        c.fill_ellipse_in(elips(n(cx, taban + 2.6), 5.6, 1.1));
        // Çayın üstündeki boş cam.
        c.set_fill_color(r1(0xF2F7FA));
        c.fill_rect(d(cx - 13.0, cay_ust, 26.0, agiz_y - cay_ust + 2.0));
        c.set_fill_color(renk(0xBFD3DE, 0.5));
        c.fill_rect(d(cx - 13.0, cay_ust, 26.0, 0.6));
    });
    // Çayın yüzü.
    let yuz_g = yari_genislik(&bardak_ici, bardak_sag, cay_ust, cx) - 0.6;
    let yuz = Yol::elips(elips(n(cx, cay_ust), yuz_g, 1.3));
    dogrusal1(c, &yuz, &[0xC8461C, 0xE88A44, 0xB83A16], &[0.0, 0.45, 1.0], n(cx - yuz_g, 0.0), n(cx + yuz_g, 0.0));
    egik_elips(c, n(cx - yuz_g * 0.35, cay_ust + 0.2), 2.2, 0.45, 0.0, 0xFFFFFF, 0.55);
    // Ağız: arka iç duvar ve yaldızlı kenar.
    boya(c, &agiz_elips, 0xE4EEF3, 1.0, false);
    cizgi(c, &agiz_elips, 0xD9AE45, 1.0, 0.9);
    kirp(c, &bardak, false, |c| {
        c.set_fill_color(renk(0xD9AE45, 0.95));
        c.fill_rect(d(cx - 13.0, agiz_y - 2.3, 26.0, 0.7));
    });
    // Cam parlamaları: bardağın duvarına paralel; solda geniş, sağda ince.
    let duvar_cizgisi = |yon: f32, iceri: f32, bas: f32, son: f32| -> Yol {
        let mut yol = Yol::new();
        let mut y = bas;
        while y <= son {
            let p = n(cx + yon * (yari_genislik(&bardak_ici, bardak_sag, y, cx) - iceri), y);
            if y == bas {
                yol.move_to(p);
            } else {
                yol.add_line_to(p);
            }
            y += 0.5;
        }
        yol
    };
    cizgi(c, &duvar_cizgisi(-1.0, 1.9, taban + 2.5, agiz_y - 3.5), 0xFFFFFF, 0.6, 1.2);
    cizgi(c, &duvar_cizgisi(1.0, 1.5, taban + 5.0, taban + 20.0), 0xFFFFFF, 0.35, 0.7);
    cizgi(c, &bardak, 0x5A2A18, 0.35, 0.5);
}

/// Yolun `y` yüksekliğindeki yarım genişliği (ortadan kenara). `sinir`: yolun en sağı + 1.
fn yari_genislik(yol: &Cokgen, sinir: f32, y: f32, orta: f32) -> f32 {
    let mut x = orta;
    while x < sinir && yol.icerir(n(x + 0.1, y)) {
        x += 0.1;
    }
    x - orta
}

/// İnce belli (lale biçimli) çay bardağı: dipte göbek, ortada bel, ağza doğru açılır.
fn bardak_yolu(cx: f32, taban: f32, agiz: f32) -> Yol {
    let bb = agiz - taban;
    let (taban_g, gobek_g, bel_g, agiz_g): (f32, f32, f32, f32) = (5.8, 8.4, 5.9, BARDAK_AGZI);
    let gobek_y = taban + bb * 0.2;
    let bel_y = taban + bb * 0.5;
    let mut yol = Yol::new();
    yol.move_to(n(cx - taban_g, taban));
    yol.add_curve_to(n(cx - gobek_g, gobek_y), n(cx - taban_g - 1.8, taban + 1.0), n(cx - gobek_g, gobek_y - 4.0));
    yol.add_curve_to(n(cx - bel_g, bel_y), n(cx - gobek_g, gobek_y + 4.5), n(cx - bel_g, bel_y - 5.5));
    yol.add_curve_to(n(cx - agiz_g, agiz), n(cx - bel_g, bel_y + 8.0), n(cx - agiz_g + 0.6, agiz - 8.0));
    yol.add_line_to(n(cx + agiz_g, agiz));
    yol.add_curve_to(n(cx + bel_g, bel_y), n(cx + agiz_g - 0.6, agiz - 8.0), n(cx + bel_g, bel_y + 8.0));
    yol.add_curve_to(n(cx + gobek_g, gobek_y), n(cx + bel_g, bel_y - 5.5), n(cx + gobek_g, gobek_y + 4.5));
    yol.add_curve_to(n(cx + taban_g, taban), n(cx + gobek_g, gobek_y - 4.0), n(cx + taban_g + 1.8, taban + 1.0));
    yol.add_quad_curve_to(n(cx - taban_g, taban), n(cx, taban - 1.4));
    yol.close_subpath();
    yol
}

// MARK: - Simit

fn simit(c: &mut Baglam, k: Dikdortgen) {
    let m = k.merkez();
    let dis_r = k.w / 2.0 - 0.6;
    let ic_r: f32 = 14.2;
    // Burgulu hamurun hafifçe dalgalı kenarı.
    let cember = |r0: f32, genlik: f32, faz: f32| -> Yol {
        let mut yol = Yol::new();
        let adet = 200;
        for i in 0..adet {
            let a = i as f32 / adet as f32 * 2.0 * PI;
            let rr = r0 + genlik * (a * 18.0 + faz).sin() + 0.35 * (a * 3.0 + 1.0).sin();
            let p = n(m.x + a.cos() * rr, m.y + a.sin() * rr);
            if i == 0 {
                yol.move_to(p);
            } else {
                yol.add_line_to(p);
            }
        }
        yol.close_subpath();
        yol
    };
    let kutupsal = |r: f32, a: f32| -> Nokta { n(m.x + a.cos() * r, m.y + a.sin() * r) };
    let dis = cember(dis_r, 0.35, 0.0);
    let ic = cember(ic_r, 0.3, 0.6);
    let mut halka = Yol::new();
    halka.add_path(&dis);
    halka.add_path(&ic);
    cizgi(c, &dis, 0x3A1404, 0.6, 1.0);
    kirp(c, &halka, true, |c| {
        // Kesit: iç ve dış kenarlar koyu, ortası (tepesi) açık; pekmezli kabuğun kızıl kahvesi.
        c.draw_radial_gradient(
            &gr(&[0x5A2006, 0xA24A1A, 0xD07A38, 0xB0561E, 0x4A1A04], &[0.0, 0.2, 0.47, 0.76, 1.0], 1.0),
            m,
            ic_r - 0.6,
            m,
            dis_r + 0.6,
            GRADYAN_UZAT,
        );
        // Burgu: iki kol hamur birbirine sarılmış; her turda eğik bir oluk ve aralarında kabarık sırt.
        let sayi = 18;
        for i in 0..sayi {
            let a0 = i as f32 / sayi as f32 * 2.0 * PI;
            let b0 = a0 + PI / sayi as f32;
            let mut sirt = Yol::new();
            sirt.move_to(kutupsal(ic_r + 1.0, b0 + 0.03));
            sirt.add_quad_curve_to(kutupsal(dis_r - 1.2, b0 + 0.27), kutupsal((ic_r + dis_r) / 2.0, b0 + 0.2));
            cizgi(c, &sirt, 0xF5B66C, 0.32, 3.0);
            cizgi(c, &sirt, 0xFFD9A0, 0.28, 1.0);
            let mut oluk = Yol::new();
            oluk.move_to(kutupsal(ic_r - 1.0, a0 - 0.02));
            oluk.add_quad_curve_to(kutupsal(dis_r + 1.0, a0 + 0.3), kutupsal((ic_r + dis_r) / 2.0, a0 + 0.2));
            cizgi(c, &oluk, 0x3A1404, 0.55, 0.9);
        }
        // Yönlü ışık: sol üst aydınlık, sağ alt gölgede.
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFF, 0.18), renk(0xFFFFFF, 0.0), renk(0x000000, 0.28)], &[0.0, 0.5, 1.0]),
            n(k.min_x(), k.max_y()),
            n(k.max_x(), k.min_y()),
            GRADYAN_UZATMA,
        );
        // Susamlar: sık, kimi kızarmış.
        let mut r = Rastgele::new(61);
        for _ in 0..260 {
            let a = r.sayi(0.0, 2.0 * PI);
            let t = r.sayi(0.06, 0.94);
            let p = kutupsal(ic_r + (dis_r - ic_r) * t, a);
            let kenar = 1.0 - (t - 0.5).abs() * 1.1;
            c.save_gstate();
            c.translate_by(p.x, p.y);
            c.rotate_by(r.sayi(0.0, PI));
            let s = d(-0.95, -0.5 * kenar, 1.9, 1.0 * kenar);
            c.set_fill_color(renk(0x3A1404, 0.35));
            c.fill_ellipse_in(s.kaydir(0.2, -0.25));
            let ton = r.sayi(0.0, 1.0);
            c.set_fill_color(r1(if ton < 0.2 {
                0xD9B06A
            } else if ton < 0.5 {
                0xEED7A2
            } else {
                0xFAEDCB
            }));
            c.fill_ellipse_in(s);
            c.restore_gstate();
        }
    });
    cizgi(c, &ic, 0x3A1404, 0.55, 0.7);
    // Fırından çıkmış parlaklık.
    kirp(c, &halka, true, |c| {
        parilti(c, n(m.x - dis_r * 0.55, m.y + dis_r * 0.55), 8.0, 0.4, 0.55, -0.8);
    });
}

// MARK: - Lale

fn lale(c: &mut Baglam, k: Dikdortgen) {
    let a = k.ic(2.2, 2.2);
    let p = |x: f32, y: f32| -> Nokta { n(a.min_x() + x, a.min_y() + y) };
    let orta_x = a.min_x() + 16.8;
    // Yapraklar.
    let mut sol_yaprak = Yol::new();
    sol_yaprak.move_to(p(15.4, 1.5));
    sol_yaprak.add_curve_to(p(1.6, 30.0), p(6.0, 5.0), p(0.8, 17.0));
    sol_yaprak.add_curve_to(p(16.4, 6.5), p(8.5, 21.0), p(13.2, 11.0));
    sol_yaprak.close_subpath();
    let mut sag_yaprak = Yol::new();
    sag_yaprak.move_to(p(18.2, 1.5));
    sag_yaprak.add_curve_to(p(32.2, 22.0), p(27.5, 4.0), p(32.4, 13.0));
    sag_yaprak.add_curve_to(p(17.2, 6.5), p(26.5, 15.0), p(20.6, 9.5));
    sag_yaprak.close_subpath();
    // Sap.
    let mut sap = Yol::new();
    sap.move_to(p(16.8, 1.0));
    sap.add_curve_to(p(16.8, 28.0), p(15.6, 10.0), p(17.8, 19.0));
    let sap_alani = cizgi_alani(&sap, 2.6);
    // Çiçek: iki yan taç yaprak, öndeki orta yaprak; uçları sivri (Osmanlı lalesi gibi).
    let mut sol_tac = Yol::new();
    sol_tac.move_to(p(16.0, 27.0));
    sol_tac.add_curve_to(p(4.2, 51.5), p(7.0, 29.0), p(2.4, 40.0));
    sol_tac.add_curve_to(p(15.2, 41.0), p(9.5, 47.5), p(12.8, 44.0));
    sol_tac.close_subpath();
    let sag_tac = aynala(&sol_tac, orta_x);
    let mut orta_tac = Yol::new();
    orta_tac.move_to(p(16.8, 26.0));
    orta_tac.add_curve_to(p(9.2, 38.5), p(10.8, 27.0), p(8.8, 32.5));
    orta_tac.add_curve_to(p(16.8, 53.4), p(9.6, 45.5), p(14.0, 50.5));
    orta_tac.add_curve_to(p(24.4, 38.5), p(19.6, 50.5), p(24.0, 45.5));
    orta_tac.add_curve_to(p(16.8, 26.0), p(24.8, 32.5), p(22.8, 27.0));
    orta_tac.close_subpath();
    kesik_kenar(
        c,
        &[sol_yaprak.clone(), sag_yaprak.clone(), sap_alani, sol_tac.clone(), sag_tac.clone(), orta_tac.clone()],
        2.2,
        0xFFFFFF,
    );
    // Yapraklar ve sap.
    for (yaprak, bas, son) in [(&sol_yaprak, p(14.0, 3.0), p(3.0, 28.0)), (&sag_yaprak, p(19.0, 3.0), p(31.0, 20.0))] {
        dogrusal1(c, yaprak, &[0x1B5E20, 0x388E3C, 0x66BB6A], &[0.0, 0.6, 1.0], bas, son);
        let mut damar = Yol::new();
        damar.move_to(bas);
        damar.add_quad_curve_to(son, n((bas.x + son.x) / 2.0 + if son.x > bas.x { -3.0 } else { 3.0 }, (bas.y + son.y) / 2.0));
        kirp(c, yaprak, false, |c| cizgi(c, &damar, 0xA5D6A7, 0.55, 0.6));
        cizgi(c, yaprak, 0x0F3D14, 0.6, 0.6);
    }
    c.add_path(&sap);
    c.set_stroke_color(r1(0x2E7D32));
    c.set_line_width(2.6);
    c.stroke_path();
    cizgi(c, &tasi(&sap, -0.5, 0.0), 0x81C784, 0.6, 0.7);
    // Yan taç yaprakları (arkada, biraz koyu).
    for tac in [&sol_tac, &sag_tac] {
        let kk = kutu(tac);
        dogrusal1(c, tac, &[0x8E0E0E, 0xC62828, 0xEF5350], &[0.0, 0.55, 1.0], n(0.0, kk.min_y()), n(0.0, kk.max_y()));
        cizgi(c, tac, 0x5E0A0A, 0.6, 0.6);
    }
    // Orta taç yaprağı.
    dogrusal1(
        c,
        &orta_tac,
        &[0x9E1414, 0xE53935, 0xFF6F60, 0xE53935, 0xA31515],
        &[0.0, 0.3, 0.5, 0.72, 1.0],
        p(9.2, 0.0),
        p(24.4, 0.0),
    );
    kirp(c, &orta_tac, false, |c| {
        c.draw_linear_gradient(
            &gradyan(&[renk(0x6B0A0A, 0.45), renk(0x6B0A0A, 0.0)], &[0.0, 1.0]),
            p(0.0, 26.0),
            p(0.0, 34.0),
            GRADYAN_UZATMA,
        );
        let mut orta = Yol::new();
        orta.move_to(p(16.4, 29.0));
        orta.add_quad_curve_to(p(16.8, 51.0), p(15.6, 41.0));
        cizgi(c, &orta, 0xFFCDD2, 0.55, 0.8);
    });
    cizgi(c, &orta_tac, 0x5E0A0A, 0.65, 0.6);
    // Parlak baskı.
    parilti(c, p(13.5, 44.0), 4.5, 0.3, 0.5, 1.2);
}

// MARK: - Plaka

/// NSFont.systemFont(ofSize:weight: .bold, width: .condensed)
fn plaka_fontu(boy: f32) -> Font {
    dar_sistem_fontu(boy, Agirlik::Kalin)
}

/// Plaka yazısının glif yolu (Barlow Condensed Bold). Ortak yazı motoru dar fontu `Stretch::Normal` ile aradığı
/// için cosmic-text onu bulamayıp başka fonta düşüyor; burada yalnız bu fontu içeren küçük bir motorla dizilir.
fn plaka_yazisi_yolu(metin: &str, boy: f32) -> Yol {
    use cosmic_text::{fontdb, Attrs, Buffer, CacheKey, Command, Family, FontSystem, Metrics, Shaping, Stretch, SwashCache, Weight};
    struct DarMotor {
        fs: FontSystem,
        onbellek: SwashCache,
    }
    thread_local! {
        static MOTOR: std::cell::RefCell<Option<DarMotor>> = const { std::cell::RefCell::new(None) };
    }
    MOTOR.with(|m| {
        let mut m = m.borrow_mut();
        let m = m.get_or_insert_with(|| {
            let mut db = fontdb::Database::new();
            db.load_font_data(include_bytes!("../../fontlar/BarlowCondensed-Bold.ttf").to_vec());
            DarMotor { fs: FontSystem::new_with_locale_and_db("tr-TR".into(), db), onbellek: SwashCache::new() }
        });
        let attrs = Attrs::new().family(Family::Name("Barlow Condensed")).weight(Weight(700)).stretch(Stretch::Condensed);
        let mut tampon = Buffer::new(&mut m.fs, Metrics::new(boy, boy * 1.2));
        tampon.set_text(&mut m.fs, metin, attrs, Shaping::Advanced);
        tampon.shape_until_scroll(&mut m.fs, false);
        let mut yol = Yol::new();
        let mut glifler = Vec::new();
        if let Some(run) = tampon.layout_runs().next() {
            for g in run.glyphs.iter() {
                glifler.push((g.font_id, g.glyph_id, g.font_size, g.x + g.font_size * g.x_offset, -g.font_size * g.y_offset, g.cache_key_flags));
            }
        }
        for (id, glif, buyukluk, x, y, bayrak) in glifler {
            let (anahtar, _, _) = CacheKey::new(id, glif, buyukluk, (0.0, 0.0), bayrak);
            let Some(komutlar) = m.onbellek.get_outline_commands(&mut m.fs, anahtar) else { continue };
            let q = |vx: f32, vy: f32| n(x + vx, -y + vy);
            for k in komutlar {
                match *k {
                    Command::MoveTo(a) => yol.move_to(q(a.x, a.y)),
                    Command::LineTo(a) => yol.add_line_to(q(a.x, a.y)),
                    Command::QuadTo(c1, a) => yol.add_quad_curve_to(q(a.x, a.y), q(c1.x, c1.y)),
                    Command::CurveTo(c1, c2, a) => yol.add_curve_to(q(a.x, a.y), q(c1.x, c1.y), q(c2.x, c2.y)),
                    Command::Close => yol.close_subpath(),
                }
            }
        }
        yol
    })
}

/// Plaka yazısının puntosu: en uzun yazı ("34 İSTANBUL") levhaya sığacak kadar; bütün plakalarda aynı.
fn plaka_puntosu() -> f32 {
    static PUNTO: OnceLock<f32> = OnceLock::new();
    *PUNTO.get_or_init(|| {
        let genislik = kutu(&plaka_yazisi_yolu("34 İSTANBUL", 100.0)).w;
        (100.0 * 92.0 / genislik.max(1.0)).min(24.0)
    })
}

fn plaka(c: &mut Baglam, k: Dikdortgen, metin: &str) {
    let govde = Yol::yuvarlak(k, 4.5, 4.5);
    cizgi(c, &govde, 0x000000, 0.38, 1.0);
    dogrusal1(c, &govde, &[0xFFFFFF, 0xF6F6F4, 0xDCDCD8], &[0.0, 0.55, 1.0], n(0.0, k.max_y()), n(0.0, k.min_y()));
    let ic = k.ic(2.3, 2.3);
    let ic_yol = Yol::yuvarlak(ic, 2.6, 2.6);
    // Mavi TR şeridi.
    let serit = d(ic.min_x(), ic.min_y(), 13.5, ic.h);
    kirp(c, &ic_yol, false, |c| {
        c.clip_to_rect(serit);
        c.draw_linear_gradient(
            &gr(&[0x2C5BD0, 0x1A3F9E, 0x14327F], &[0.0, 0.6, 1.0], 1.0),
            n(0.0, serit.max_y()),
            n(0.0, serit.min_y()),
            GRADYAN_UZATMA,
        );
    });
    let tr = metin_yolu("TR", &sistem_fontu(8.5, Agirlik::Kalin));
    let tr_kutu = kutu(&tr);
    boya(c, &tasi(&tr, serit.mid_x() - tr_kutu.mid_x(), serit.min_y() + 3.2 - tr_kutu.min_y()), 0xFFFFFF, 1.0, false);
    // Siyah çerçeve (kabartma).
    c.save_gstate();
    golge_koy(c, 0.3, -0.4, 0.4, renk(0x000000, 0.3));
    cizgi(c, &ic_yol, 0x121212, 1.0, 1.3);
    c.restore_gstate();
    // Kabartma harfler.
    let f = plaka_fontu(plaka_puntosu());
    let yazi = plaka_yazisi_yolu(metin, f.boy);
    let yk = kutu(&yazi);
    let alan = d(serit.max_x(), ic.min_y(), ic.max_x() - serit.max_x(), ic.h);
    let cap = f.olculer().cap_height;
    let yer = tasi(&yazi, alan.mid_x() - yk.mid_x(), (alan.mid_y() - cap / 2.0).round_ties_even());
    c.save_gstate();
    golge_koy(c, 0.35, -0.5, 0.5, renk(0x000000, 0.35));
    boya(c, &yer, 0x161616, 1.0, false);
    c.restore_gstate();
    let yb = kutu(&yer);
    dogrusal1(c, &yer, &[0x555555, 0x161616, 0x000000], &[0.0, 0.5, 1.0], n(0.0, yb.max_y()), n(0.0, yb.min_y()));
    // Parlama: çapraz geniş bant ve üst kenarda ince ışık.
    kirp(c, &govde, false, |c| {
        c.save_gstate();
        c.translate_by(k.min_x() + k.w * 0.62, k.mid_y());
        c.rotate_by(0.5);
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFF, 0.0), renk(0xFFFFFF, 0.28), renk(0xFFFFFF, 0.0)], &[0.0, 0.5, 1.0]),
            n(-14.0, 0.0),
            n(14.0, 0.0),
            GRADYAN_UZATMA,
        );
        c.restore_gstate();
        cizgi(c, &Yol::yuvarlak(k.ic(0.5, 0.5).kaydir(0.0, -0.3), 4.0, 4.0), 0xFFFFFF, 0.8, 0.6);
    });
}

// MARK: - Harf

const ALFABE: &str = "ABCÇDEFGĞHIİJKLMNOÖPRSŞTUÜVYZ";

/// Harfin dış köşelerinin yarıçapı (pt): Barlow Black'in köşeleri keskin, SF Pro Rounded'ınki yuvarlak.
const HARF_YUVARLAKLIGI: f32 = 3.3;

/// Dış köşeleri `r` yarıçapıyla yuvarlar (morfolojik açma: önce `r` kadar içe, sonra `r` kadar dışa).
/// Açmada büsbütün silinen ince parçalar (çengel, ayraç, nokta) köşe kırpıntılarından ayırt edilip geri eklenir.
fn yuvarlat(yol: &Yol, r: f32) -> Yol {
    let k = kutu(yol);
    if k.bos_mu() || r <= 0.0 {
        return yol.clone();
    }
    let mut sekil = Bolge::new(k);
    sekil.ekle(yol, false);
    let mut asinmis = Bolge::new(k);
    asinmis.ekle(yol, false);
    asinmis.cikar(&cizgi_alani(yol, 2.0 * r));
    let ic = asinmis.yol();
    let mut acik = Bolge::new(k);
    acik.ekle(&ic, false);
    acik.ekle(&cizgi_alani(&ic, 2.0 * r), false);
    let (w, h) = (sekil.w, sekil.h);
    const ESIK: u8 = 128;
    let silinen: Vec<bool> = (0..w * h).map(|i| sekil.a[i] >= ESIK && acik.a[i] < ESIK).collect();
    let komsular = |i: usize| -> [Option<usize>; 4] {
        let (x, y) = (i % w, i / w);
        [
            (x > 0).then(|| i - 1),
            (x + 1 < w).then(|| i + 1),
            (y > 0).then(|| i - w),
            (y + 1 < h).then(|| i + w),
        ]
    };
    // Açılmış şekle uzaklık (adım sayısı), yalnız silinen pikseller üzerinden.
    let mut uzaklik = vec![u32::MAX; w * h];
    let mut kuyruk = std::collections::VecDeque::new();
    for i in 0..w * h {
        if silinen[i] && komsular(i).iter().flatten().any(|&j| acik.a[j] >= ESIK) {
            uzaklik[i] = 1;
            kuyruk.push_back(i);
        }
    }
    while let Some(i) = kuyruk.pop_front() {
        for j in komsular(i).into_iter().flatten() {
            if silinen[j] && uzaklik[j] == u32::MAX {
                uzaklik[j] = uzaklik[i] + 1;
                kuyruk.push_back(j);
            }
        }
    }
    // Silinen bölgenin parçaları: köşe kırpıntısı açılmış şekle yakındır; uzağa uzanan (ya da hiç değmeyen) parça geri gelir.
    let sinir = (1.4 * r * COZUNURLUK) as u32;
    let mut gorulen = vec![false; w * h];
    for bas in 0..w * h {
        if !silinen[bas] || gorulen[bas] {
            continue;
        }
        let mut parca = vec![bas];
        gorulen[bas] = true;
        let mut idx = 0;
        while idx < parca.len() {
            let i = parca[idx];
            idx += 1;
            for j in komsular(i).into_iter().flatten() {
                if silinen[j] && !gorulen[j] {
                    gorulen[j] = true;
                    parca.push(j);
                }
            }
        }
        let en_uzak = parca.iter().map(|&i| uzaklik[i]).max().unwrap_or(0);
        if en_uzak > sinir {
            for &i in &parca {
                for j in std::iter::once(i).chain(komsular(i).into_iter().flatten()) {
                    acik.a[j] = acik.a[j].max(sekil.a[j]);
                }
            }
        }
    }
    acik.yol()
}

/// Mac'te SF Pro Rounded Black; burada gömülü en kalın sistem fontu (Barlow Black).
fn yuvarlak_font(boy: f32) -> Font {
    sistem_fontu(boy, Agirlik::Agir)
}

fn harf(c: &mut Baglam, k: Dikdortgen, renk_no: i32) {
    let alfabe: Vec<char> = ALFABE.chars().collect();
    let adet = alfabe.len() as i32;
    let ana = ana_renk(renk_no);
    let font = yuvarlak_font(100.0);
    let ham = metin_yolu(&alfabe[renk_no.rem_euclid(adet) as usize].to_string(), &font);
    let bb = kutu(&ham);
    if bb.w <= 0.0 || bb.h <= 0.0 {
        return;
    }
    let (derinlik, kayma): (f32, f32) = (2.4, 0.5);
    let alan = d(k.min_x() + 1.0, k.min_y() + 1.0 + derinlik, k.w - 2.0 - kayma, k.h - 2.0 - derinlik);
    // Bütün harfler aynı boyda: ölçü büyük harf yüksekliğinden; sığmazsa küçülür.
    let cap = font.olculer().cap_height;
    let s = (alan.h * 0.84 / cap).min(alan.w / bb.w).min(alan.h / bb.h);
    let t = Donusum::oteleme(alan.mid_x() - bb.mid_x() * s, alan.mid_y() - bb.mid_y() * s).olceklenmis(s, s);
    // Mac'teki yuvarlak yazı tipinin dış köşeleri gibi: köşeler yuvarlatılır.
    let yuz = yuvarlat(&ham.donusturulmus(&t), HARF_YUVARLAKLIGI);
    // Plastik kalıbın yan yüzü: harf alt sağa doğru kaydırılarak.
    let mut parcalar: Vec<Yol> = vec![yuz.clone()];
    let mut adim: f32 = 0.4;
    while adim <= derinlik + 0.01 {
        parcalar.push(tasi(&yuz, kayma * adim / derinlik, -adim));
        adim += 0.4;
    }
    let butun = birlesim(&parcalar);
    let yan = karistir(ana, 0x000000, if ana == 0xF2F2F2 { 0.3 } else { 0.38 });
    cizgi(c, &butun, karistir(ana, 0x000000, 0.7), 0.5, 1.0);
    let bk = kutu(&butun);
    dogrusal1(c, &butun, &[yan, karistir(yan, 0x000000, 0.25)], &[0.0, 1.0], n(0.0, bk.max_y()), n(0.0, bk.min_y()));
    // Ön yüz.
    let yk = kutu(&yuz);
    dogrusal1(
        c,
        &yuz,
        &[karistir(ana, 0xFFFFFF, 0.3), ana, karistir(ana, 0x000000, 0.06)],
        &[0.0, 0.55, 1.0],
        n(0.0, yk.max_y()),
        n(0.0, yk.min_y()),
    );
    // Yuvarlatılmış kenar: üst kenarlarda ışık, alt kenarlarda gölge.
    kirp(c, &yuz, false, |c| {
        let mut disari = Yol::new();
        disari.add_rect(k.ic(-20.0, -20.0));
        disari.add_path(&yuz);
        c.save_gstate();
        golge_koy(c, 0.0, 1.1, 1.6, renk(0x000000, 0.4));
        c.add_path(&disari);
        c.set_fill_color(r1(0x000000));
        c.fill_path(true);
        c.restore_gstate();
        c.save_gstate();
        golge_koy(c, 0.0, -1.1, 1.4, renk(0xFFFFFF, 0.7));
        c.add_path(&disari);
        c.set_fill_color(r1(0x000000));
        c.fill_path(true);
        c.restore_gstate();
        // Üstte parlak plastik yansıma.
        c.draw_linear_gradient(
            &gradyan(&[renk(0xFFFFFF, 0.32), renk(0xFFFFFF, 0.0)], &[0.0, 1.0]),
            n(0.0, yk.max_y()),
            n(0.0, yk.mid_y()),
            GRADYAN_UZATMA,
        );
    });
    cizgi(c, &yuz, karistir(ana, 0x000000, 0.5), 0.35, 0.5);
}

// MARK: - Çilek

fn cilek(c: &mut Baglam, k: Dikdortgen) {
    let cx = k.mid_x();
    let mut govde = Yol::new();
    govde.move_to(n(cx, k.min_y() + 1.0));
    govde.add_curve_to(n(k.max_x() - 1.5, k.min_y() + 25.0), n(cx + 9.0, k.min_y() + 2.5), n(k.max_x() - 1.0, k.min_y() + 14.0));
    govde.add_curve_to(n(cx, k.min_y() + 33.5), n(k.max_x() - 2.0, k.min_y() + 31.0), n(cx + 8.0, k.min_y() + 34.0));
    govde.add_curve_to(n(k.min_x() + 1.5, k.min_y() + 25.0), n(cx - 8.0, k.min_y() + 34.0), n(k.min_x() + 2.0, k.min_y() + 31.0));
    govde.add_curve_to(n(cx, k.min_y() + 1.0), n(k.min_x() + 1.0, k.min_y() + 14.0), n(cx - 9.0, k.min_y() + 2.5));
    govde.close_subpath();
    let govde_ici = Cokgen::new(&govde);
    cizgi(c, &govde, 0x5E0610, 0.6, 1.1);
    kirp(c, &govde, false, |c| {
        isinsal(
            c,
            n(cx - 5.0, k.min_y() + 24.0),
            27.0,
            &[r1(0xFF7A72), r1(0xEC2B33), r1(0xB4101C), r1(0x7C0A14)],
            &[0.0, 0.35, 0.75, 1.0],
            1.0,
            0.0,
        );
    });
    // Çekirdekler: çukurcuk ve sarı tohum.
    let mut r = Rastgele::new(5);
    let mut y = k.min_y() + 4.5;
    let mut sira = 0;
    while y < k.min_y() + 31.0 {
        let mut x = k.min_x() + if sira % 2 == 0 { 3.0 } else { 5.2 };
        while x < k.max_x() - 2.0 {
            let px = x + r.sayi(-0.4, 0.4);
            let py = y + r.sayi(-0.4, 0.4);
            let pay: f32 = 1.6;
            if [n(px - pay, py), n(px + pay, py), n(px, py - pay), n(px, py + pay)].iter().all(|&q| govde_ici.icerir(q)) {
                c.set_fill_color(renk(0x6E0712, 0.4));
                c.fill_ellipse_in(elips(n(px + 0.15, py - 0.2), 0.95, 1.2));
                egik_elips(c, n(px, py + 0.15), 0.55, 0.85, (px - cx) * 0.03, 0xF9E27A, 1.0);
            }
            x += 4.4;
        }
        y += 3.8;
        sira += 1;
    }
    // Parlama.
    kirp(c, &govde, false, |c| {
        parilti(c, n(cx - 8.0, k.min_y() + 22.0), 6.0, 0.55, 0.55, 1.1);
    });
    egik_elips(c, n(cx - 9.5, k.min_y() + 21.5), 1.6, 0.8, 1.1, 0xFFFFFF, 0.8);
    // Yaprak çanağı.
    let merkez = n(cx, k.min_y() + 33.0);
    for (ux, uy, gen) in [
        (-15.0f32, -4.0f32, 2.6f32),
        (-9.0, -7.5, 2.4),
        (-2.5, -5.0, 2.2),
        (4.5, -7.0, 2.4),
        (11.5, -6.5, 2.5),
        (15.5, -2.5, 2.4),
        (-11.0, 2.5, 2.2),
        (9.5, 3.0, 2.2),
    ] {
        let uc = n(merkez.x + ux, merkez.y + uy);
        let (dx, dy) = (uc.x - merkez.x, uc.y - merkez.y);
        let boy = dx.hypot(dy).max(0.01);
        let (nx, ny) = (-dy / boy * gen, dx / boy * gen);
        let orta_n = n(merkez.x + dx * 0.45, merkez.y + dy * 0.45 + 0.8);
        let mut yaprak = Yol::new();
        yaprak.move_to(merkez);
        yaprak.add_quad_curve_to(uc, n(orta_n.x + nx, orta_n.y + ny));
        yaprak.add_quad_curve_to(merkez, n(orta_n.x - nx, orta_n.y - ny));
        yaprak.close_subpath();
        cizgi(c, &yaprak, 0x0F3D14, 0.7, 0.9);
        dogrusal1(c, &yaprak, &[0x66BB6A, 0x2E7D32], &[0.0, 1.0], merkez, uc);
    }
    // Sap.
    let mut sap = Yol::new();
    sap.move_to(n(cx, k.min_y() + 33.0));
    sap.add_quad_curve_to(n(cx + 2.5, k.max_y() - 1.2), n(cx - 0.5, k.max_y() - 4.0));
    cizgi(c, &sap, 0x1B4D1F, 0.8, 3.2);
    cizgi(c, &sap, 0x5D9A35, 1.0, 2.2);
}

// MARK: - Kedi

fn kedi(c: &mut Baglam, k: Dikdortgen) {
    let a = k.ic(2.2, 2.2);
    let (w, h) = (a.w, a.h);
    let mx = a.mid_x();
    // Baş: geniş, yanakları dolgun; üstte iki üçgen kulak.
    let yuz_r = d(a.min_x() + 0.4, a.min_y() + 0.3, w - 0.8, h * 0.76);
    let yuz = Yol::elips(yuz_r);
    let kulak = |yon: f32, oran: f32| -> Yol {
        let dis = n(mx + yon * w * 0.45, a.min_y() + h * 0.5);
        let uc = n(mx + yon * w * 0.35, a.max_y() - 0.3);
        let ic_nokta = n(mx + yon * w * 0.1, a.min_y() + h * 0.72);
        let orta = n((dis.x + uc.x + ic_nokta.x) / 3.0, (dis.y + uc.y + ic_nokta.y) / 3.0);
        let kucult = |p: Nokta| -> Nokta { n(orta.x + (p.x - orta.x) * oran, orta.y + (p.y - orta.y) * oran) };
        let (dd, u, i) = (kucult(dis), kucult(uc), kucult(ic_nokta));
        let mut yol = Yol::new();
        yol.move_to(dd);
        yol.add_quad_curve_to(u, n((dd.x + u.x) / 2.0 + yon * 1.2, (dd.y + u.y) / 2.0 + 1.0));
        yol.add_quad_curve_to(i, n((u.x + i.x) / 2.0 + yon * 1.6, (u.y + i.y) / 2.0 + 1.6));
        yol.close_subpath();
        yol
    };
    let parcalar = [yuz.clone(), kulak(-1.0, 1.0), kulak(1.0, 1.0)];
    let bas = birlesim(&parcalar);
    kesik_kenar(c, &parcalar, 2.2, 0xFFFFFF);
    // Turuncu tekir kürk.
    dogrusal1(c, &bas, &[0xF9BE6E, 0xF09A45, 0xDA7A2C], &[0.0, 0.55, 1.0], n(0.0, a.max_y()), n(0.0, a.min_y()));
    // Kulakların içi.
    for yon in [-1.0f32, 1.0] {
        let ic = tasi(&kulak(yon, 0.55), -yon * 0.4, -0.6);
        let kk = kutu(&ic);
        dogrusal1(c, &ic, &[0xF8B8C4, 0xE98BA0], &[0.0, 1.0], n(0.0, kk.min_y()), n(0.0, kk.max_y()));
    }
    kirp(c, &bas, false, |c| {
        // Alın çizgileri ("M") ve yanak çizgileri.
        c.set_stroke_color(renk(0xC2601C, 0.85));
        c.set_line_cap(LineCap::Round);
        for (x0, y0, x1, y1, kalin) in [
            (mx, a.min_y() + 30.5, mx, a.min_y() + 24.5, 1.7f32),
            (mx - 4.6, a.min_y() + 30.0, mx - 3.0, a.min_y() + 25.0, 1.5),
            (mx + 4.6, a.min_y() + 30.0, mx + 3.0, a.min_y() + 25.0, 1.5),
        ] {
            c.set_line_width(kalin);
            c.move_to(n(x0, y0));
            c.add_line_to(n(x1, y1));
            c.stroke_path();
        }
        c.set_line_width(1.3);
        for yon in [-1.0f32, 1.0] {
            for (yy, uz) in [(a.min_y() + 16.5, 5.5f32), (a.min_y() + 12.5, 4.5)] {
                let x0 = mx + yon * (w / 2.0 + 0.5);
                c.move_to(n(x0, yy + 0.6));
                c.add_quad_curve_to(n(x0 - yon * uz, yy), n(x0 - yon * uz * 0.5, yy + 1.1));
                c.stroke_path();
            }
        }
        // Beyaz ağız ve çene.
        c.set_fill_color(r1(0xFFF8EE));
        c.fill_ellipse_in(daire(n(mx - 3.7, a.min_y() + 8.4), 5.1));
        c.fill_ellipse_in(daire(n(mx + 3.7, a.min_y() + 8.4), 5.1));
        c.fill_ellipse_in(elips(n(mx, a.min_y() + 4.0), 5.2, 3.2));
        c.move_to(n(mx - 2.6, a.min_y() + 11.0));
        c.add_line_to(n(mx, a.min_y() + 21.0));
        c.add_line_to(n(mx + 2.6, a.min_y() + 11.0));
        c.fill_path(false);
        // Al yanaklar.
        c.set_fill_color(renk(0xFF8A9A, 0.35));
        c.fill_ellipse_in(elips(n(mx - 13.5, a.min_y() + 9.0), 3.0, 1.8));
        c.fill_ellipse_in(elips(n(mx + 13.5, a.min_y() + 9.0), 3.0, 1.8));
        // Bıyıklar.
        c.set_stroke_color(renk(0xFFFFFF, 0.9));
        c.set_line_width(0.5);
        for yon in [-1.0f32, 1.0] {
            for (y0, y1) in [(a.min_y() + 10.2, a.min_y() + 12.6), (a.min_y() + 9.2, a.min_y() + 9.0), (a.min_y() + 8.2, a.min_y() + 5.6)] {
                c.move_to(n(mx + yon * 7.4, y0));
                c.add_quad_curve_to(n(mx + yon * 21.0, y1), n(mx + yon * 14.0, (y0 + y1) / 2.0 + 0.8));
                c.stroke_path();
            }
        }
    });
    // Gözler: iri, badem biçimli, yeşil; dikey göz bebeği ve ışıltılar.
    for yon in [-1.0f32, 1.0] {
        let gm = n(mx + yon * 9.6, a.min_y() + 16.8);
        c.save_gstate();
        c.translate_by(gm.x, gm.y);
        c.rotate_by(yon * 0.12);
        c.set_fill_color(r1(0x2E1A0E));
        c.fill_ellipse_in(d(-4.7, -3.8, 9.4, 7.6));
        let iris = Yol::elips(d(-4.0, -3.1, 8.0, 6.2));
        kirp(c, &iris, false, |c| {
            isinsal(c, n(0.0, 1.0), 4.6, &[r1(0xE6F48A), r1(0xA6D13E), r1(0x5E8E1E)], &[0.0, 0.55, 1.0], 1.0, 0.0);
        });
        c.set_fill_color(r1(0x120A05));
        c.fill_ellipse_in(d(-1.05, -3.0, 2.1, 6.0));
        c.set_fill_color(renk(0xFFFFFF, 0.95));
        c.fill_ellipse_in(d(-2.9, 0.4, 2.0, 2.0));
        c.set_fill_color(renk(0xFFFFFF, 0.6));
        c.fill_ellipse_in(d(1.4, -2.1, 0.9, 0.9));
        c.restore_gstate();
    }
    // Burun ve ağız.
    let mut burun = Yol::new();
    burun.move_to(n(mx - 2.3, a.min_y() + 14.0));
    burun.add_quad_curve_to(n(mx + 2.3, a.min_y() + 14.0), n(mx, a.min_y() + 14.8));
    burun.add_quad_curve_to(n(mx, a.min_y() + 11.6), n(mx + 1.6, a.min_y() + 12.4));
    burun.add_quad_curve_to(n(mx - 2.3, a.min_y() + 14.0), n(mx - 1.6, a.min_y() + 12.4));
    burun.close_subpath();
    dogrusal1(c, &burun, &[0xF7A1AE, 0xD9667A], &[0.0, 1.0], n(0.0, a.min_y() + 14.6), n(0.0, a.min_y() + 11.6));
    cizgi(c, &burun, 0x8A3A48, 0.6, 0.4);
    let mut agiz = Yol::new();
    agiz.move_to(n(mx, a.min_y() + 11.6));
    agiz.add_line_to(n(mx, a.min_y() + 10.2));
    agiz.move_to(n(mx - 2.8, a.min_y() + 9.7));
    agiz.add_quad_curve_to(n(mx, a.min_y() + 10.2), n(mx - 1.2, a.min_y() + 8.6));
    agiz.add_quad_curve_to(n(mx + 2.8, a.min_y() + 9.7), n(mx + 1.2, a.min_y() + 8.6));
    cizgi(c, &agiz, 0x5A3020, 0.9, 0.7);
    cizgi(c, &bas, 0x7A4418, 0.75, 0.9);
}

#[cfg(test)]
mod deneme {
    use super::*;

    #[test]
    fn yuvarlatma_kosesi_keser() {
        let y = yuvarlat(&Yol::dikdortgen(d(0.0, 0.0, 10.0, 10.0)), 2.0);
        let c = Cokgen::new(&y);
        assert!(!c.icerir(n(0.3, 0.3)));
        assert!(c.icerir(n(0.9, 0.9)) && c.icerir(n(5.0, 0.2)));
    }

    #[test]
    fn birlesim_ve_cikarma() {
        let a = Yol::elips(d(0.0, 0.0, 10.0, 10.0));
        let b2 = Yol::elips(d(6.0, 0.0, 10.0, 10.0));
        let u = Cokgen::new(&birlesim(&[a.clone(), b2.clone()]));
        assert!(u.icerir(n(1.0, 5.0)) && u.icerir(n(8.0, 5.0)) && u.icerir(n(15.0, 5.0)));
        let f = Cokgen::new(&cikar(&a, &b2));
        assert!(f.icerir(n(1.0, 5.0)) && !f.icerir(n(8.0, 5.0)) && !f.icerir(n(15.0, 5.0)));
    }

    #[test]
    fn butun_miknatislar_cizilir() {
        for t in MiknatisTuru::HEPSI {
            assert_eq!(MiknatisTuru::koddan(t.kod()), Some(t));
            let (resim, golge, boyut) = miknatis_ciz(t, 3, 1.0);
            let g = t.govde_boyutu();
            assert_eq!(boyut, b(g.w + 2.0 * MIKNATIS_PAYI, g.h + 2.0 * MIKNATIS_PAYI));
            assert_eq!((resim.width(), resim.height()), (golge.width(), golge.height()));
            // Ortası dolu, kenar payı boş.
            let orta = resim.pixel(resim.width() / 2, resim.height() / 2).unwrap().alpha();
            assert!(orta > 200 || matches!(t, MiknatisTuru::Simit | MiknatisTuru::Harf), "{}: orta {}", t.kod(), orta);
            assert_eq!(resim.pixel(0, 0).unwrap().alpha(), 0);
            assert!(golge.pixels().iter().any(|p| p.alpha() > 0));
        }
    }
}
