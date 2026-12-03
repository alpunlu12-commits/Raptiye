//! Core Graphics'in (CGContext, CGMutablePath) tiny-skia üstünde karşılığı.
//!
//! Mac sürümündeki çizim kodu neredeyse satır satır taşınabilsin diye yöntem adları CG'deki gibidir:
//! `c.save_gstate()`, `c.set_fill_color(...)`, `c.fill_rect(...)`, `c.add_path(...)`, `c.clip()`...
//! Koordinatlar nokta (pt) cinsinden ve **y yukarı doğru**dur (sol alt köşe 0,0), tıpkı
//! `MantarCizici.baglam(boyut, olcek)` ile açılan bağlam gibi. Gölge ölçüleri CG'deki gibi CTM'den
//! bağımsızdır ve Mac'teki Retina (2x) görünümüne göre ölçeklenir (bkz. `golge_olcegi`).

use std::rc::Rc;

use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, GradientStop, LineCap, LineJoin, LinearGradient, Mask, MaskType, Paint, Path,
    PathBuilder, Pattern, Pixmap, PixmapPaint, Point, RadialGradient, Rect, Shader, SpreadMode, Stroke, StrokeDash, Transform,
};

use super::resim::{self, Resim};
use super::temel::*;

// MARK: - Yol (CGMutablePath)

#[derive(Clone, Copy, Debug)]
enum Komut {
    Tasi(Nokta),
    Cizgi(Nokta),
    Karesel(Nokta, Nokta),
    Egri(Nokta, Nokta, Nokta),
    Kapat,
}

/// CGMutablePath karşılığı. Koordinatlar y yukarı.
#[derive(Clone, Debug, Default)]
pub struct Yol {
    komutlar: Vec<Komut>,
    simdiki: Option<Nokta>,
    alt_bas: Option<Nokta>,
}

impl Yol {
    pub fn new() -> Self {
        Yol::default()
    }
    pub fn bos_mu(&self) -> bool {
        self.komutlar.is_empty()
    }
    pub fn simdiki_nokta(&self) -> Option<Nokta> {
        self.simdiki
    }

    pub fn move_to(&mut self, p: Nokta) {
        self.komutlar.push(Komut::Tasi(p));
        self.simdiki = Some(p);
        self.alt_bas = Some(p);
    }
    pub fn add_line_to(&mut self, p: Nokta) {
        if self.simdiki.is_none() {
            self.move_to(p);
            return;
        }
        self.komutlar.push(Komut::Cizgi(p));
        self.simdiki = Some(p);
    }
    pub fn add_quad_curve_to(&mut self, p: Nokta, kontrol: Nokta) {
        if self.simdiki.is_none() {
            self.move_to(kontrol);
        }
        self.komutlar.push(Komut::Karesel(kontrol, p));
        self.simdiki = Some(p);
    }
    pub fn add_curve_to(&mut self, p: Nokta, kontrol1: Nokta, kontrol2: Nokta) {
        if self.simdiki.is_none() {
            self.move_to(kontrol1);
        }
        self.komutlar.push(Komut::Egri(kontrol1, kontrol2, p));
        self.simdiki = Some(p);
    }
    pub fn close_subpath(&mut self) {
        if self.simdiki.is_some() {
            self.komutlar.push(Komut::Kapat);
            self.simdiki = self.alt_bas;
        }
    }
    pub fn add_lines(&mut self, noktalar: &[Nokta]) {
        for (i, p) in noktalar.iter().enumerate() {
            if i == 0 {
                self.move_to(*p);
            } else {
                self.add_line_to(*p);
            }
        }
    }
    pub fn add_rect(&mut self, r: Dikdortgen) {
        self.move_to(n(r.x, r.y));
        self.add_line_to(n(r.max_x(), r.y));
        self.add_line_to(n(r.max_x(), r.max_y()));
        self.add_line_to(n(r.x, r.max_y()));
        self.close_subpath();
    }
    pub fn add_ellipse_in(&mut self, r: Dikdortgen) {
        // CG: saat yönünün tersine, en sağdaki noktadan başlar.
        let (cx, cy, rx, ry) = (r.mid_x(), r.mid_y(), r.w / 2.0, r.h / 2.0);
        let k = 0.552_284_8_f32;
        self.move_to(n(cx + rx, cy));
        self.add_curve_to(n(cx, cy + ry), n(cx + rx, cy + ry * k), n(cx + rx * k, cy + ry));
        self.add_curve_to(n(cx - rx, cy), n(cx - rx * k, cy + ry), n(cx - rx, cy + ry * k));
        self.add_curve_to(n(cx, cy - ry), n(cx - rx, cy - ry * k), n(cx - rx * k, cy - ry));
        self.add_curve_to(n(cx + rx, cy), n(cx + rx * k, cy - ry), n(cx + rx, cy - ry * k));
        self.close_subpath();
    }
    /// CGPath(roundedRect:cornerWidth:cornerHeight:)
    pub fn add_rounded_rect(&mut self, r: Dikdortgen, kw: f32, kh: f32) {
        let kw = kw.min(r.w / 2.0).max(0.0);
        let kh = kh.min(r.h / 2.0).max(0.0);
        if kw <= 0.0 || kh <= 0.0 {
            self.add_rect(r);
            return;
        }
        let k = 0.552_284_8_f32;
        let (x0, y0, x1, y1) = (r.x, r.y, r.max_x(), r.max_y());
        self.move_to(n(x0 + kw, y0));
        self.add_line_to(n(x1 - kw, y0));
        self.add_curve_to(n(x1, y0 + kh), n(x1 - kw + kw * k, y0), n(x1, y0 + kh - kh * k));
        self.add_line_to(n(x1, y1 - kh));
        self.add_curve_to(n(x1 - kw, y1), n(x1, y1 - kh + kh * k), n(x1 - kw + kw * k, y1));
        self.add_line_to(n(x0 + kw, y1));
        self.add_curve_to(n(x0, y1 - kh), n(x0 + kw - kw * k, y1), n(x0, y1 - kh + kh * k));
        self.add_line_to(n(x0, y0 + kh));
        self.add_curve_to(n(x0 + kw, y0), n(x0, y0 + kh - kh * k), n(x0 + kw - kw * k, y0));
        self.close_subpath();
    }
    /// CGMutablePath.addArc(center:radius:startAngle:endAngle:clockwise:). Açılar radyan, y yukarı
    /// (açı +x'ten +y'ye doğru artar). Yolun bir noktası varsa yayın başına çizgi çekilir.
    pub fn add_arc(&mut self, merkez: Nokta, yaricap: f32, bas: f32, son: f32, saat_yonu: bool) {
        let tam = std::f32::consts::TAU;
        let mut fark = son - bas;
        if saat_yonu {
            if fark > 0.0 {
                fark -= ((fark / tam).floor() + 1.0) * tam;
            }
            if fark < -tam {
                fark = -tam;
            }
        } else {
            if fark < 0.0 {
                fark += ((-fark / tam).floor() + 1.0) * tam;
            }
            if fark > tam {
                fark = tam;
            }
        }
        let ilk = n(merkez.x + yaricap * bas.cos(), merkez.y + yaricap * bas.sin());
        if self.simdiki.is_some() {
            self.add_line_to(ilk);
        } else {
            self.move_to(ilk);
        }
        if fark.abs() < 1e-6 {
            return;
        }
        let parca = (fark.abs() / (std::f32::consts::FRAC_PI_2)).ceil().max(1.0) as usize;
        let adim = fark / parca as f32;
        let k = 4.0 / 3.0 * (adim / 4.0).tan();
        let mut a = bas;
        for _ in 0..parca {
            let b2 = a + adim;
            let (c0, s0, c1, s1) = (a.cos(), a.sin(), b2.cos(), b2.sin());
            let p1 = n(merkez.x + yaricap * (c0 - k * s0), merkez.y + yaricap * (s0 + k * c0));
            let p2 = n(merkez.x + yaricap * (c1 + k * s1), merkez.y + yaricap * (s1 - k * c1));
            let p3 = n(merkez.x + yaricap * c1, merkez.y + yaricap * s1);
            self.add_curve_to(p3, p1, p2);
            a = b2;
        }
    }
    /// CGMutablePath.addArc(tangent1End:tangent2End:radius:)
    pub fn add_arc_tangent(&mut self, t1: Nokta, t2: Nokta, yaricap: f32) {
        let p0 = match self.simdiki {
            Some(p) => p,
            None => {
                self.move_to(t1);
                return;
            }
        };
        let (v1x, v1y) = (p0.x - t1.x, p0.y - t1.y);
        let (v2x, v2y) = (t2.x - t1.x, t2.y - t1.y);
        let l1 = v1x.hypot(v1y);
        let l2 = v2x.hypot(v2y);
        if l1 < 1e-6 || l2 < 1e-6 || yaricap <= 0.0 {
            self.add_line_to(t1);
            return;
        }
        let (u1x, u1y, u2x, u2y) = (v1x / l1, v1y / l1, v2x / l2, v2y / l2);
        let cos = (u1x * u2x + u1y * u2y).clamp(-1.0, 1.0);
        let aci = cos.acos();
        if aci.abs() < 1e-4 || (std::f32::consts::PI - aci).abs() < 1e-4 {
            self.add_line_to(t1);
            return;
        }
        let mesafe = yaricap / (aci / 2.0).tan();
        let a = n(t1.x + u1x * mesafe, t1.y + u1y * mesafe);
        let bnok = n(t1.x + u2x * mesafe, t1.y + u2y * mesafe);
        // Merkez: açıortay üzerinde.
        let (bx, by) = (u1x + u2x, u1y + u2y);
        let bl = bx.hypot(by);
        let mm = yaricap / (aci / 2.0).sin();
        let m = n(t1.x + bx / bl * mm, t1.y + by / bl * mm);
        let bas = (a.y - m.y).atan2(a.x - m.x);
        let son = (bnok.y - m.y).atan2(bnok.x - m.x);
        // Dönüş yönü: p0 → t1 → t2 sola mı dönüyor?
        let capraz = (t1.x - p0.x) * (t2.y - t1.y) - (t1.y - p0.y) * (t2.x - t1.x);
        self.add_line_to(a);
        self.add_arc(m, yaricap, bas, son, capraz < 0.0);
    }
    /// Başka bir yolu (isteğe bağlı dönüşümle) ekler.
    pub fn add_path(&mut self, diger: &Yol) {
        for k in &diger.komutlar {
            match *k {
                Komut::Tasi(p) => self.move_to(p),
                Komut::Cizgi(p) => self.add_line_to(p),
                Komut::Karesel(c, p) => self.add_quad_curve_to(p, c),
                Komut::Egri(c1, c2, p) => self.add_curve_to(p, c1, c2),
                Komut::Kapat => self.close_subpath(),
            }
        }
    }
    /// CGAffineTransform uygulanmış kopya (`d` dönüşümü kullanıcı koordinatında, y yukarı).
    pub fn donusturulmus(&self, d: &Donusum) -> Yol {
        let mut y = Yol::new();
        let f = |p: Nokta| d.uygula(p);
        for k in &self.komutlar {
            match *k {
                Komut::Tasi(p) => y.move_to(f(p)),
                Komut::Cizgi(p) => y.add_line_to(f(p)),
                Komut::Karesel(c, p) => y.add_quad_curve_to(f(p), f(c)),
                Komut::Egri(c1, c2, p) => y.add_curve_to(f(p), f(c1), f(c2)),
                Komut::Kapat => y.close_subpath(),
            }
        }
        y
    }
    /// Yolun sınırları (kontrol noktaları dahil, CGPath.boundingBox gibi değil boundingBoxOfPath'e yakın).
    pub fn sinirlar(&self) -> Option<Dikdortgen> {
        let p = self.yol()?;
        let r = p.compute_tight_bounds().unwrap_or(p.bounds());
        Some(d(r.left(), r.top(), r.width(), r.height()))
    }
    pub fn yol(&self) -> Option<Path> {
        let mut pb = PathBuilder::new();
        let mut acik = false;
        for k in &self.komutlar {
            match *k {
                Komut::Tasi(p) => {
                    pb.move_to(p.x, p.y);
                    acik = true;
                }
                Komut::Cizgi(p) => pb.line_to(p.x, p.y),
                Komut::Karesel(c, p) => pb.quad_to(c.x, c.y, p.x, p.y),
                Komut::Egri(c1, c2, p) => pb.cubic_to(c1.x, c1.y, c2.x, c2.y, p.x, p.y),
                Komut::Kapat => {
                    if acik {
                        pb.close()
                    }
                }
            }
        }
        pb.finish()
    }
    /// Nokta yolun içinde mi (sıfır olmayan sarım kuralı)?
    pub fn icerir(&self, p: Nokta) -> bool {
        let Some(yol) = self.yol() else { return false };
        let mut m = match Mask::new(1, 1) {
            Some(m) => m,
            None => return false,
        };
        m.fill_path(&yol, FillRule::Winding, false, Transform::from_translate(-p.x + 0.5, -p.y + 0.5));
        m.data()[0] > 127
    }
    /// Kolaylık: dikdörtgen yolu.
    pub fn dikdortgen(r: Dikdortgen) -> Yol {
        let mut y = Yol::new();
        y.add_rect(r);
        y
    }
    pub fn elips(r: Dikdortgen) -> Yol {
        let mut y = Yol::new();
        y.add_ellipse_in(r);
        y
    }
    pub fn yuvarlak(r: Dikdortgen, kw: f32, kh: f32) -> Yol {
        let mut y = Yol::new();
        y.add_rounded_rect(r, kw, kh);
        y
    }
}

// MARK: - Dönüşüm (CGAffineTransform)

/// CGAffineTransform: x' = a·x + c·y + tx, y' = b·x + d·y + ty.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Donusum {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub tx: f32,
    pub ty: f32,
}

impl Donusum {
    pub const BIRIM: Donusum = Donusum { a: 1.0, b: 0.0, c: 0.0, d: 1.0, tx: 0.0, ty: 0.0 };
    pub fn oteleme(tx: f32, ty: f32) -> Donusum {
        Donusum { tx, ty, ..Donusum::BIRIM }
    }
    pub fn olcek(sx: f32, sy: f32) -> Donusum {
        Donusum { a: sx, d: sy, ..Donusum::BIRIM }
    }
    pub fn donme(aci: f32) -> Donusum {
        let (s, c) = aci.sin_cos();
        Donusum { a: c, b: s, c: -s, d: c, tx: 0.0, ty: 0.0 }
    }
    /// self ∘ o: önce `o`, sonra self (CGAffineTransform.concatenating'in tersi sırası değil: `o.concatenating(self)`).
    pub fn sonra(&self, o: &Donusum) -> Donusum {
        // Sonuç(p) = self(o(p))
        Donusum {
            a: self.a * o.a + self.c * o.b,
            b: self.b * o.a + self.d * o.b,
            c: self.a * o.c + self.c * o.d,
            d: self.b * o.c + self.d * o.d,
            tx: self.a * o.tx + self.c * o.ty + self.tx,
            ty: self.b * o.tx + self.d * o.ty + self.ty,
        }
    }
    /// CGAffineTransform.translatedBy: önce öteleme, sonra self.
    pub fn otelenmis(&self, tx: f32, ty: f32) -> Donusum {
        self.sonra(&Donusum::oteleme(tx, ty))
    }
    pub fn olceklenmis(&self, sx: f32, sy: f32) -> Donusum {
        self.sonra(&Donusum::olcek(sx, sy))
    }
    pub fn dondurulmus(&self, aci: f32) -> Donusum {
        self.sonra(&Donusum::donme(aci))
    }
    pub fn uygula(&self, p: Nokta) -> Nokta {
        n(self.a * p.x + self.c * p.y + self.tx, self.b * p.x + self.d * p.y + self.ty)
    }
    pub fn ters(&self) -> Option<Donusum> {
        let det = self.a * self.d - self.b * self.c;
        if det.abs() < 1e-12 {
            return None;
        }
        let (a, b, c, d) = (self.d / det, -self.b / det, -self.c / det, self.a / det);
        Some(Donusum { a, b, c, d, tx: -(a * self.tx + c * self.ty), ty: -(b * self.tx + d * self.ty) })
    }
    fn ts(&self) -> Transform {
        Transform::from_row(self.a, self.b, self.c, self.d, self.tx, self.ty)
    }
}

// MARK: - Gradyan (CGGradient)

#[derive(Clone, Debug)]
pub struct Gradyan {
    pub duraklar: Vec<(f32, Color)>,
}

/// MantarCizici.gradyan(renkler, konumlar). Renkler `renk(0xRRGGBB, alfa)` ile.
pub fn gradyan(renkler: &[Color], konumlar: &[f32]) -> Gradyan {
    let mut duraklar: Vec<(f32, Color)> = renkler
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let k = konumlar
                .get(i)
                .copied()
                .unwrap_or(if renkler.len() > 1 { i as f32 / (renkler.len() - 1) as f32 } else { 0.0 });
            (k.clamp(0.0, 1.0), *c)
        })
        .collect();
    duraklar.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    Gradyan { duraklar }
}

impl Gradyan {
    fn duraklari(&self, alfa: f32) -> Vec<GradientStop> {
        self.duraklar
            .iter()
            .map(|(k, c)| {
                let mut c2 = *c;
                c2.apply_opacity(alfa);
                GradientStop::new(*k, c2)
            })
            .collect()
    }
    fn ilk(&self) -> Color {
        self.duraklar.first().map(|d| d.1).unwrap_or(Color::TRANSPARENT)
    }
}

/// CGGradientDrawingOptions
#[derive(Clone, Copy, Debug, Default)]
pub struct GradyanSecenek {
    pub once: bool,
    pub sonra: bool,
}
pub const GRADYAN_UZAT: GradyanSecenek = GradyanSecenek { once: true, sonra: true };
pub const GRADYAN_UZATMA: GradyanSecenek = GradyanSecenek { once: false, sonra: false };

// MARK: - Bağlam (CGContext)

#[derive(Clone, Copy, Debug)]
pub struct Golge {
    pub dx: f32,
    pub dy: f32,
    pub bulaniklik: f32,
    pub renk: Color,
}

#[derive(Clone)]
struct Durum {
    ctm: Donusum,
    maske: Option<Rc<Mask>>,
    alfa: f32,
    karisim: BlendMode,
    golge: Option<Golge>,
    kalite: FilterQuality,
    yumusat: bool,
    dolgu: Color,
    cizgi: Color,
    kalinlik: f32,
    uc: LineCap,
    birlesim: LineJoin,
    gonye: f32,
    kesik: Option<(Vec<f32>, f32)>,
}

struct Katman {
    piksel: Pixmap,
    durum: Durum,
    yigin_boyu: usize,
}

/// CGContext karşılığı: `olcek` kat çözünürlüklü, nokta biriminde, y yukarı, şeffaf bitmap bağlam.
pub struct Baglam {
    pub piksel: Pixmap,
    pub olcek: f32,
    pub boyut: Boyut,
    durum: Durum,
    yigin: Vec<Durum>,
    katmanlar: Vec<Katman>,
    yol: Yol,
}

/// Gölge ölçüleri CG'de CTM'den bağımsızdır (taban uzayı, Mac'te Retina'da piksel). Mac'teki görünüm
/// korunsun diye Mac'in 2x ekranına göre: 1 birim = olcek/2 piksel.
pub fn golge_olcegi(olcek: f32) -> f32 {
    olcek / 2.0
}

impl Baglam {
    /// MantarCizici.baglam(boyut, olcek)
    pub fn new(boyut: Boyut, olcek: f32) -> Baglam {
        let w = ((boyut.w * olcek).ceil() as u32).max(1);
        let h = ((boyut.h * olcek).ceil() as u32).max(1);
        Self::piksellerle(resim::bos(w, h), boyut, olcek)
    }

    /// Hazır bir pikselin üstüne çizen bağlam (taban: y yukarı, `olcek` kat).
    pub fn piksellerle(piksel: Pixmap, boyut: Boyut, olcek: f32) -> Baglam {
        let h = piksel.height() as f32;
        let ctm = Donusum { a: olcek, b: 0.0, c: 0.0, d: -olcek, tx: 0.0, ty: h };
        Baglam {
            piksel,
            olcek,
            boyut,
            durum: Durum {
                ctm,
                maske: None,
                alfa: 1.0,
                karisim: BlendMode::SourceOver,
                golge: None,
                kalite: FilterQuality::Bicubic,
                yumusat: true,
                dolgu: Color::BLACK,
                cizgi: Color::BLACK,
                kalinlik: 1.0,
                uc: LineCap::Butt,
                birlesim: LineJoin::Miter,
                gonye: 10.0,
                kesik: None,
            },
            yigin: Vec::new(),
            katmanlar: Vec::new(),
            yol: Yol::new(),
        }
    }

    pub fn genislik_px(&self) -> u32 {
        self.piksel.width()
    }
    pub fn yukseklik_px(&self) -> u32 {
        self.piksel.height()
    }

    /// CGContext.makeImage()
    pub fn make_image(&self) -> Resim {
        self.piksel.clone()
    }
    pub fn resim(self) -> Resim {
        self.piksel
    }

    // Durum
    pub fn save_gstate(&mut self) {
        self.yigin.push(self.durum.clone());
    }
    pub fn restore_gstate(&mut self) {
        if let Some(d) = self.yigin.pop() {
            self.durum = d;
        }
    }
    pub fn ctm(&self) -> Donusum {
        self.durum.ctm
    }
    pub fn translate_by(&mut self, x: f32, y: f32) {
        self.durum.ctm = self.durum.ctm.otelenmis(x, y);
    }
    pub fn scale_by(&mut self, x: f32, y: f32) {
        self.durum.ctm = self.durum.ctm.olceklenmis(x, y);
    }
    /// Radyan, y yukarı uzayda saat yönünün tersine.
    pub fn rotate_by(&mut self, aci: f32) {
        self.durum.ctm = self.durum.ctm.dondurulmus(aci);
    }
    pub fn concatenate(&mut self, t: &Donusum) {
        self.durum.ctm = self.durum.ctm.sonra(t);
    }
    pub fn set_alpha(&mut self, a: f32) {
        self.durum.alfa = a.clamp(0.0, 1.0);
    }
    pub fn set_blend_mode(&mut self, k: BlendMode) {
        self.durum.karisim = k;
    }
    pub fn set_fill_color(&mut self, c: Color) {
        self.durum.dolgu = c;
    }
    pub fn set_stroke_color(&mut self, c: Color) {
        self.durum.cizgi = c;
    }
    pub fn set_line_width(&mut self, w: f32) {
        self.durum.kalinlik = w;
    }
    pub fn set_line_cap(&mut self, c: LineCap) {
        self.durum.uc = c;
    }
    pub fn set_line_join(&mut self, j: LineJoin) {
        self.durum.birlesim = j;
    }
    pub fn set_miter_limit(&mut self, m: f32) {
        self.durum.gonye = m;
    }
    /// CGContext.setLineDash(phase:lengths:) — boş dizi kesikliği kaldırır.
    pub fn set_line_dash(&mut self, faz: f32, uzunluklar: &[f32]) {
        self.durum.kesik = if uzunluklar.is_empty() { None } else { Some((uzunluklar.to_vec(), faz)) };
    }
    pub fn set_should_antialias(&mut self, a: bool) {
        self.durum.yumusat = a;
    }
    /// .none → Nearest, .low/.medium → Bilinear, .high → Bicubic
    pub fn set_interpolation_quality(&mut self, k: FilterQuality) {
        self.durum.kalite = k;
    }
    /// CGContext.setShadow(offset:blur:color:). Ölçüler CTM'den bağımsız (bkz. golge_olcegi).
    pub fn set_shadow(&mut self, dx: f32, dy: f32, bulaniklik: f32, renk: Color) {
        self.durum.golge = Some(Golge { dx, dy, bulaniklik, renk });
    }
    /// CGContext.setShadow(offset:blur:) — renk verilmezse CG'nin varsayılanı: siyah, 1/3 saydam.
    pub fn set_shadow_default(&mut self, dx: f32, dy: f32, bulaniklik: f32) {
        self.set_shadow(dx, dy, bulaniklik, Color::from_rgba(0.0, 0.0, 0.0, 1.0 / 3.0).unwrap());
    }
    pub fn clear_shadow(&mut self) {
        self.durum.golge = None;
    }

    // Yol
    pub fn begin_path(&mut self) {
        self.yol = Yol::new();
    }
    pub fn move_to(&mut self, p: Nokta) {
        self.yol.move_to(p);
    }
    pub fn add_line_to(&mut self, p: Nokta) {
        self.yol.add_line_to(p);
    }
    pub fn add_quad_curve_to(&mut self, p: Nokta, kontrol: Nokta) {
        self.yol.add_quad_curve_to(p, kontrol);
    }
    pub fn add_curve_to(&mut self, p: Nokta, k1: Nokta, k2: Nokta) {
        self.yol.add_curve_to(p, k1, k2);
    }
    pub fn add_arc(&mut self, m: Nokta, r: f32, bas: f32, son: f32, saat_yonu: bool) {
        self.yol.add_arc(m, r, bas, son, saat_yonu);
    }
    pub fn add_arc_tangent(&mut self, t1: Nokta, t2: Nokta, r: f32) {
        self.yol.add_arc_tangent(t1, t2, r);
    }
    pub fn add_rect(&mut self, r: Dikdortgen) {
        self.yol.add_rect(r);
    }
    pub fn add_ellipse_in(&mut self, r: Dikdortgen) {
        self.yol.add_ellipse_in(r);
    }
    pub fn add_lines(&mut self, noktalar: &[Nokta]) {
        self.yol.add_lines(noktalar);
    }
    pub fn close_path(&mut self) {
        self.yol.close_subpath();
    }
    /// CGContext.addPath: yol, eklendiği andaki CTM ile değil, çizildiği andaki CTM ile çizilir (CG'deki gibi değil ama
    /// Mac kodunda yol eklendikten sonra CTM değişmediği için aynı sonucu verir).
    pub fn add_path(&mut self, y: &Yol) {
        self.yol.add_path(y);
    }
    pub fn path_is_empty(&self) -> bool {
        self.yol.bos_mu()
    }

    /// CGContext.fillPath() (eo: çift-tek kuralı)
    pub fn fill_path(&mut self, eo: bool) {
        let y = std::mem::take(&mut self.yol);
        self.doldur(&y, eo);
    }
    pub fn stroke_path(&mut self) {
        let y = std::mem::take(&mut self.yol);
        self.ciz(&y);
    }
    /// CGContext.drawPath(using: .fillStroke)
    pub fn fill_stroke_path(&mut self, eo: bool) {
        let y = std::mem::take(&mut self.yol);
        self.doldur(&y, eo);
        self.ciz(&y);
    }
    pub fn fill_rect(&mut self, r: Dikdortgen) {
        self.doldur(&Yol::dikdortgen(r), false);
    }
    pub fn fill_ellipse_in(&mut self, r: Dikdortgen) {
        self.doldur(&Yol::elips(r), false);
    }
    pub fn stroke_rect(&mut self, r: Dikdortgen) {
        self.ciz(&Yol::dikdortgen(r));
    }
    pub fn stroke_ellipse_in(&mut self, r: Dikdortgen) {
        self.ciz(&Yol::elips(r));
    }
    pub fn stroke_line_segments(&mut self, noktalar: &[Nokta]) {
        let mut y = Yol::new();
        for c in noktalar.chunks_exact(2) {
            y.move_to(c[0]);
            y.add_line_to(c[1]);
        }
        self.ciz(&y);
    }
    /// CGContext.clear(rect): o alanı şeffaf yapar.
    pub fn clear_rect(&mut self, r: Dikdortgen) {
        self.save_gstate();
        self.durum.golge = None;
        self.durum.karisim = BlendMode::Clear;
        self.durum.alfa = 1.0;
        self.doldur(&Yol::dikdortgen(r), false);
        self.restore_gstate();
    }

    /// Verilen yolu doldurur (bağlamın yolunu kullanmadan).
    pub fn doldur(&mut self, y: &Yol, eo: bool) {
        let Some(yol) = y.yol() else { return };
        let mut boya = Paint::default();
        boya.set_color(self.durum.dolgu);
        boya.anti_alias = self.durum.yumusat;
        let kural = if eo { FillRule::EvenOdd } else { FillRule::Winding };
        self.yolu_boya(&yol, boya, Some(kural), None);
    }
    /// Verilen yolu çizer (bağlamın yolunu kullanmadan).
    pub fn ciz(&mut self, y: &Yol) {
        let Some(yol) = y.yol() else { return };
        let mut boya = Paint::default();
        boya.set_color(self.durum.cizgi);
        boya.anti_alias = self.durum.yumusat;
        let mut stroke = Stroke {
            width: self.durum.kalinlik.max(0.0),
            miter_limit: self.durum.gonye,
            line_cap: self.durum.uc,
            line_join: self.durum.birlesim,
            dash: None,
        };
        if let Some((u, faz)) = &self.durum.kesik {
            let mut u = u.clone();
            if u.len() % 2 == 1 {
                u.extend_from_within(..);
            }
            stroke.dash = StrokeDash::new(u, *faz);
        }
        if stroke.width == 0.0 {
            // CG'de 0 kalınlık en ince çizgi demek.
            stroke.width = 1.0 / self.olcek.max(0.01);
        }
        self.yolu_boya(&yol, boya, None, Some(stroke));
    }

    /// Kırpma: bağlamın yolu (CGContext.clip()).
    pub fn clip(&mut self, eo: bool) {
        let y = std::mem::take(&mut self.yol);
        self.clip_to_path(&y, eo);
    }
    pub fn clip_to_rect(&mut self, r: Dikdortgen) {
        self.clip_to_path(&Yol::dikdortgen(r), false);
    }
    pub fn clip_to_path(&mut self, y: &Yol, eo: bool) {
        let kural = if eo { FillRule::EvenOdd } else { FillRule::Winding };
        let (w, h) = (self.piksel.width(), self.piksel.height());
        let ts = self.durum.ctm.ts();
        let mut yeni = match &self.durum.maske {
            Some(m) => (**m).clone(),
            None => {
                let mut m = Mask::new(w, h).unwrap();
                m.data_mut().fill(255);
                m
            }
        };
        match y.yol() {
            Some(yol) => yeni.intersect_path(&yol, kural, self.durum.yumusat, ts),
            None => yeni.data_mut().fill(0),
        }
        self.durum.maske = Some(Rc::new(yeni));
    }
    /// CGContext.clip(to:mask:) — resmin alfası (gri resimde parlaklığı) maske olur, `r` alanına gerilir.
    pub fn clip_to_mask(&mut self, r: Dikdortgen, maske_resmi: &Resim, parlaklik: bool) {
        let (w, h) = (self.piksel.width(), self.piksel.height());
        let mut katman = resim::bos(w, h);
        let ts = self.resim_donusumu(maske_resmi, r);
        katman.draw_pixmap(
            0,
            0,
            maske_resmi.as_ref(),
            &PixmapPaint { opacity: 1.0, blend_mode: BlendMode::SourceOver, quality: FilterQuality::Bilinear },
            ts,
            None,
        );
        let tur = if parlaklik { MaskType::Luminance } else { MaskType::Alpha };
        let mut yeni = Mask::from_pixmap(katman.as_ref(), tur);
        if let Some(eski) = &self.durum.maske {
            for (a, b) in yeni.data_mut().iter_mut().zip(eski.data()) {
                *a = ((*a as u32 * *b as u32 + 127) / 255) as u8;
            }
        }
        self.durum.maske = Some(Rc::new(yeni));
    }
    pub fn reset_clip(&mut self) {
        self.durum.maske = None;
    }

    /// CGContext.drawLinearGradient
    pub fn draw_linear_gradient(&mut self, g: &Gradyan, bas: Nokta, son: Nokta, secenek: GradyanSecenek) {
        let (dx, dy) = (son.x - bas.x, son.y - bas.y);
        let l = dx.hypot(dy);
        if l < 1e-6 {
            return;
        }
        let (ux, uy) = (dx / l, dy / l);
        let (vx, vy) = (-uy, ux);
        let buyuk = 1.0e5_f32;
        let geri = if secenek.once { buyuk } else { 0.0 };
        let ileri = if secenek.sonra { buyuk } else { 0.0 };
        let a = n(bas.x - ux * geri, bas.y - uy * geri);
        let z = n(son.x + ux * ileri, son.y + uy * ileri);
        let mut y = Yol::new();
        y.move_to(n(a.x + vx * buyuk, a.y + vy * buyuk));
        y.add_line_to(n(z.x + vx * buyuk, z.y + vy * buyuk));
        y.add_line_to(n(z.x - vx * buyuk, z.y - vy * buyuk));
        y.add_line_to(n(a.x - vx * buyuk, a.y - vy * buyuk));
        y.close_subpath();
        let duraklar = g.duraklari(1.0);
        let shader = if duraklar.len() == 1 {
            Some(Shader::SolidColor(g.ilk()))
        } else {
            LinearGradient::new(
                Point::from_xy(bas.x, bas.y),
                Point::from_xy(son.x, son.y),
                duraklar,
                SpreadMode::Pad,
                Transform::identity(),
            )
        };
        let Some(shader) = shader else { return };
        let Some(yol) = y.yol() else { return };
        let mut boya = Paint::default();
        boya.shader = shader;
        boya.anti_alias = true;
        self.yolu_boya(&yol, boya, Some(FillRule::Winding), None);
    }

    /// CGContext.drawRadialGradient (başlangıç yarıçapı aynı merkezde ise tam, değilse yaklaşık).
    pub fn draw_radial_gradient(&mut self, g: &Gradyan, m0: Nokta, r0: f32, m1: Nokta, r1: f32, secenek: GradyanSecenek) {
        if r1 <= 0.0 {
            return;
        }
        let oran = (r0 / r1).clamp(0.0, 0.999);
        let mut duraklar: Vec<GradientStop> = Vec::new();
        for (k, c) in &g.duraklar {
            duraklar.push(GradientStop::new(oran + k * (1.0 - oran), *c));
        }
        let shader = if duraklar.len() == 1 {
            Some(Shader::SolidColor(g.ilk()))
        } else {
            RadialGradient::new(
                Point::from_xy(m0.x, m0.y),
                Point::from_xy(m1.x, m1.y),
                r1,
                duraklar,
                SpreadMode::Pad,
                Transform::identity(),
            )
        };
        let Some(shader) = shader else { return };
        let mut y = Yol::new();
        if secenek.sonra {
            y.add_rect(d(-1.0e5, -1.0e5, 2.0e5, 2.0e5));
        } else {
            y.add_ellipse_in(d(m1.x - r1, m1.y - r1, 2.0 * r1, 2.0 * r1));
        }
        if !secenek.once && r0 > 0.0 {
            y.add_ellipse_in(d(m0.x - r0, m0.y - r0, 2.0 * r0, 2.0 * r0));
        }
        let Some(yol) = y.yol() else { return };
        let mut boya = Paint::default();
        boya.shader = shader;
        boya.anti_alias = true;
        self.yolu_boya(&yol, boya, Some(FillRule::EvenOdd), None);
    }

    fn resim_donusumu(&self, r: &Resim, hedef: Dikdortgen) -> Transform {
        // Resim pikseli (u, v aşağı) → kullanıcı (y yukarı): x = minX + u·w/W, y = maxY − v·h/H
        let m = Donusum {
            a: hedef.w / r.width() as f32,
            b: 0.0,
            c: 0.0,
            d: -hedef.h / r.height() as f32,
            tx: hedef.x,
            ty: hedef.max_y(),
        };
        self.durum.ctm.sonra(&m).ts()
    }

    /// CGContext.draw(image, in: rect)
    pub fn draw_image(&mut self, r: &Resim, hedef: Dikdortgen) {
        if hedef.w.abs() < 1e-6 || hedef.h.abs() < 1e-6 {
            return;
        }
        // Çok küçültülecekse önce iyi kalitede küçült (tiny-skia'da mip yok).
        let ts = self.resim_donusumu(r, hedef);
        let (sx, sy) = ts.get_scale();
        let kucuk;
        let (kaynak, ts) = if (sx < 0.6 || sy < 0.6) && self.durum.kalite != FilterQuality::Nearest {
            let nw = ((r.width() as f32 * sx).round() as u32).max(1);
            let nh = ((r.height() as f32 * sy).round() as u32).max(1);
            kucuk = resim::olcekle(r, nw, nh);
            (&kucuk, self.resim_donusumu(&kucuk, hedef))
        } else {
            (r, ts)
        };
        let kalite = self.durum.kalite;
        let kaynak = kaynak.clone();
        // Sınırlar: hedef dikdörtgenin dönüşmüş köşeleri.
        let sinir = self.cihaz_sinirlari(&Yol::dikdortgen(hedef), 0.0);
        self.ciz_ortak(sinir, |p, ts_ek, maske, karisim, alfa| {
            // Kenarları yumuşak (döndürülmüş resimde de) çizilsin diye: dikdörtgen yol, resim deseniyle doldurulur.
            let boya = Paint {
                shader: Pattern::new(kaynak.as_ref(), SpreadMode::Pad, kalite, alfa, Transform::identity()),
                blend_mode: karisim,
                anti_alias: true,
                force_hq_pipeline: false,
            };
            if let Some(r) = Rect::from_xywh(0.0, 0.0, kaynak.width() as f32, kaynak.height() as f32) {
                p.fill_rect(r, &boya, ts.post_concat(ts_ek), maske);
            }
        });
    }

    /// Bir pikseli (resim) cihaz koordinatında, dönüşümsüz koyar (x, y piksel, yukarıdan).
    pub fn draw_pixels_at(&mut self, r: &Resim, x: i32, y: i32) {
        let alfa = self.durum.alfa;
        let k = self.durum.karisim;
        let m = self.durum.maske.clone();
        self.piksel.draw_pixmap(
            x,
            y,
            r.as_ref(),
            &PixmapPaint { opacity: alfa, blend_mode: k, quality: FilterQuality::Nearest },
            Transform::identity(),
            m.as_deref(),
        );
    }

    /// CGContext.beginTransparencyLayer
    pub fn begin_transparency_layer(&mut self) {
        let (w, h) = (self.piksel.width(), self.piksel.height());
        let eski = std::mem::replace(&mut self.piksel, resim::bos(w, h));
        self.katmanlar.push(Katman { piksel: eski, durum: self.durum.clone(), yigin_boyu: self.yigin.len() });
        self.durum.alfa = 1.0;
        self.durum.karisim = BlendMode::SourceOver;
        self.durum.golge = None;
        self.durum.maske = None;
    }
    /// CGContext.endTransparencyLayer: katman, başlarkenki alfa, karışım, gölge ve kırpmayla birleştirilir.
    pub fn end_transparency_layer(&mut self) {
        let Some(k) = self.katmanlar.pop() else { return };
        self.yigin.truncate(k.yigin_boyu);
        let katman = std::mem::replace(&mut self.piksel, k.piksel);
        self.durum = k.durum;
        let (w, h) = (katman.width() as i32, katman.height() as i32);
        self.birlestir(&katman, 0, 0, Some((0, 0, w, h)));
    }

    // MARK: - İç çizim

    /// Yolun cihazdaki sınırları (piksel, yukarıdan): (x0, y0, x1, y1).
    fn cihaz_sinirlari(&self, y: &Yol, pay: f32) -> Option<(i32, i32, i32, i32)> {
        let r = y.sinirlar()?;
        let ctm = self.durum.ctm;
        let koseler = [n(r.x, r.y), n(r.max_x(), r.y), n(r.x, r.max_y()), n(r.max_x(), r.max_y())];
        let mut x0 = f32::MAX;
        let mut y0 = f32::MAX;
        let mut x1 = f32::MIN;
        let mut y1 = f32::MIN;
        for k in koseler {
            let p = ctm.uygula(k);
            x0 = x0.min(p.x);
            y0 = y0.min(p.y);
            x1 = x1.max(p.x);
            y1 = y1.max(p.y);
        }
        Some(((x0 - pay).floor() as i32, (y0 - pay).floor() as i32, (x1 + pay).ceil() as i32, (y1 + pay).ceil() as i32))
    }

    fn yolu_boya(&mut self, yol: &Path, boya: Paint<'static>, kural: Option<FillRule>, stroke: Option<Stroke>) {
        let ts = self.durum.ctm.ts();
        let pay = stroke.as_ref().map(|s| s.width * self.olcek.max(1.0) * (s.miter_limit.max(1.0)) + 2.0).unwrap_or(2.0);
        let r = yol.bounds();
        let sinir = self.cihaz_sinirlari(&Yol::dikdortgen(d(r.left(), r.top(), r.width(), r.height())), pay);
        self.ciz_ortak(sinir, move |p, ts_ek, maske, karisim, alfa| {
            let mut boya = boya;
            boya.blend_mode = karisim;
            if alfa < 0.999 {
                boya.shader.apply_opacity(alfa);
            }
            let ts2 = ts.post_concat(ts_ek);
            match (&kural, &stroke) {
                (Some(k), _) => p.fill_path(yol, &boya, *k, ts2, maske),
                (None, Some(s)) => p.stroke_path(yol, &boya, s, ts2, maske),
                _ => {}
            }
        });
    }

    /// Ortak çizim: gölge yoksa doğrudan (alfa ve karışımla), varsa geçici katmana çizip gölgesiyle birleştirir.
    /// `f(pixmap, ek_donusum, maske)`: ek dönüşüm, geçici katmanın kaymasını içerir.
    fn ciz_ortak<F>(&mut self, sinir: Option<(i32, i32, i32, i32)>, f: F)
    where
        F: FnOnce(&mut Pixmap, Transform, Option<&Mask>, BlendMode, f32),
    {
        let (w, h) = (self.piksel.width() as i32, self.piksel.height() as i32);
        let alfa = self.durum.alfa;
        let karisim = self.durum.karisim;
        let golge = self.durum.golge;
        if golge.is_none() {
            // Gölgesiz: doğrudan, alfa ve karışım boyada (şeklin kapsamı korunur; .clear gibi kipler de doğru çalışır).
            let m = self.durum.maske.clone();
            f(&mut self.piksel, Transform::identity(), m.as_deref(), karisim, alfa);
            return;
        }
        // Geçici katman: çizimin sınırları (gölge payıyla), bağlamın içinde.
        let (mut x0, mut y0, mut x1, mut y1) = sinir.unwrap_or((0, 0, w, h));
        x0 = x0.clamp(0, w);
        y0 = y0.clamp(0, h);
        x1 = x1.clamp(0, w);
        y1 = y1.clamp(0, h);
        if let Some(g) = golge {
            // Gölge kayınca katmanın dışından da içeri girebilir: kaynağı gölgenin tersine genişlet.
            let gs = golge_olcegi(self.olcek);
            let pay = (g.bulaniklik * gs * 1.5).ceil() as i32 + 2;
            let (gx, gy) = ((g.dx * gs).round() as i32, (-g.dy * gs).round() as i32);
            if let Some((a0, b0, a1, b1)) = sinir {
                x0 = (a0.min(a0 - gx) - pay).clamp(0, w);
                y0 = (b0.min(b0 - gy) - pay).clamp(0, h);
                x1 = (a1.max(a1 - gx) + pay).clamp(0, w);
                y1 = (b1.max(b1 - gy) + pay).clamp(0, h);
            } else {
                x0 = 0;
                y0 = 0;
                x1 = w;
                y1 = h;
            }
        }
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let mut katman = resim::bos((x1 - x0) as u32, (y1 - y0) as u32);
        f(&mut katman, Transform::from_translate(-x0 as f32, -y0 as f32), None, BlendMode::SourceOver, 1.0);
        self.birlestir(&katman, x0, y0, Some((x0, y0, x1, y1)));
    }

    /// Bir katmanı (cihaz koordinatında x, y'ye konmuş) gölgesi, alfası, karışımı ve kırpmasıyla bağlama ekler.
    fn birlestir(&mut self, katman: &Pixmap, x: i32, y: i32, _sinir: Option<(i32, i32, i32, i32)>) {
        let alfa = self.durum.alfa;
        let karisim = self.durum.karisim;
        let maske = self.durum.maske.clone();
        if let Some(g) = self.durum.golge {
            let gs = golge_olcegi(self.olcek);
            let sigma = (g.bulaniklik * gs / 2.0).max(0.0);
            let pay = (sigma * 3.0).ceil() as i32 + 1;
            let (kw, kh) = (katman.width() as i32 + 2 * pay, katman.height() as i32 + 2 * pay);
            let mut alfa_k = vec![0u8; (kw * kh) as usize];
            for (i, p) in katman.pixels().iter().enumerate() {
                let (px, py) = (i as i32 % katman.width() as i32, i as i32 / katman.width() as i32);
                alfa_k[((py + pay) * kw + px + pay) as usize] = p.alpha();
            }
            resim::alfa_bulaniklastir(&mut alfa_k, kw as usize, kh as usize, sigma);
            let c = g.renk;
            let rgb = ((c.red() * 255.0).round() as u32) << 16 | ((c.green() * 255.0).round() as u32) << 8 | (c.blue() * 255.0).round() as u32;
            let golge_resmi = resim::alfadan_renkli(&alfa_k, kw as u32, kh as u32, rgb, c.alpha() * alfa);
            let (gx, gy) = ((g.dx * gs).round() as i32, (-g.dy * gs).round() as i32);
            self.piksel.draw_pixmap(
                x - pay + gx,
                y - pay + gy,
                golge_resmi.as_ref(),
                &PixmapPaint { opacity: 1.0, blend_mode: BlendMode::SourceOver, quality: FilterQuality::Nearest },
                Transform::identity(),
                maske.as_deref(),
            );
        }
        self.piksel.draw_pixmap(
            x,
            y,
            katman.as_ref(),
            &PixmapPaint { opacity: alfa, blend_mode: karisim, quality: FilterQuality::Nearest },
            Transform::identity(),
            maske.as_deref(),
        );
    }

    /// Yazı modülü için: verilen yolu (kullanıcı koordinatında) belirtilen renkle doldurur.
    pub(crate) fn renkli_doldur(&mut self, y: &Yol, renk: Color) {
        let eski = self.durum.dolgu;
        self.durum.dolgu = renk;
        self.doldur(y, false);
        self.durum.dolgu = eski;
    }
}

/// Resmi kutunun içine oranını bozmadan sığdırır (MantarCizici.sigdir).
pub fn sigdir(r: &Resim, kutu: Dikdortgen) -> Dikdortgen {
    let oran = r.width() as f32 / r.height().max(1) as f32;
    if oran > kutu.w / kutu.h {
        let h = kutu.w / oran;
        d(kutu.x, kutu.mid_y() - h / 2.0, kutu.w, h)
    } else {
        let w = kutu.h * oran;
        d(kutu.mid_x() - w / 2.0, kutu.y, w, kutu.h)
    }
}
