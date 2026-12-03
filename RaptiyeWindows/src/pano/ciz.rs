//! Panonun ekrana çizimi: bir ekran penceresinin istenen parçasına raf, kartlar (gölge, kart, yaprak, raptiye
//! gölgesi, raptiye), ipler, sürüklenen malzeme, düzenlenen yazı ve ipucu çizilir. Kartlar önceden çizilmiş
//! resimlerdir; her karede yalnızca dönüşümle yerlerine konur (Mac'teki CALayer'ların karşılığı).

use tiny_skia::{
    BlendMode, Color, FillRule, FilterQuality, IntRect, LineCap, LineJoin, Paint, Pattern, Pixmap, Rect, SpreadMode, Stroke,
    StrokeDash, Transform,
};

use crate::cizim::{self, d, renk, Baglam, Dikdortgen, Hizalama, Yol};
use crate::model::IP_RENKLERI;

use super::kart::{KartDurumu, V, YAPRAK_SURESI};
use super::Pano;

/// Bir resmi dönüşümle, kenarları yumuşak olarak koyar.
fn resim_koy(pm: &mut Pixmap, r: &Pixmap, ts: Transform, opaklik: f32) {
    if opaklik <= 0.003 {
        return;
    }
    let boya = Paint {
        shader: Pattern::new(r.as_ref(), SpreadMode::Pad, FilterQuality::Bilinear, opaklik.min(1.0), Transform::identity()),
        blend_mode: BlendMode::SourceOver,
        anti_alias: true,
        force_hq_pipeline: false,
    };
    if let Some(rect) = Rect::from_xywh(0.0, 0.0, r.width() as f32, r.height() as f32) {
        pm.fill_rect(rect, &boya, ts, None);
    }
}

/// Resim pikseli (yukarıdan) → resmin pt alanı (y yukarı, sol alt 0,0).
fn resimden_pt(r: &Pixmap, w: f32, h: f32) -> Transform {
    Transform::from_row(w / r.width() as f32, 0.0, 0.0, -h / r.height() as f32, 0.0, h)
}

fn yol_ts(y: &Yol) -> Option<tiny_skia::Path> {
    y.yol()
}

/// İp: raptiyelerin dibine dolanan halkalar ve aralarında hafifçe sarkan, gergin bir eğri (pano px).
fn ip_yolu(p: V, rp: f64, q: V, rq: f64, s: f64) -> Yol {
    let mut yol = Yol::new();
    let dd = (q.x - p.x).hypot(q.y - p.y);
    yol.add_ellipse_in(d((p.x - rp) as f32, (p.y - rp) as f32, (2.0 * rp) as f32, (2.0 * rp) as f32));
    yol.add_ellipse_in(d((q.x - rq) as f32, (q.y - rq) as f32, (2.0 * rq) as f32, (2.0 * rq) as f32));
    if dd <= rp + rq + 2.0 {
        return yol;
    }
    let u = V::new((q.x - p.x) / dd, (q.y - p.y) / dd);
    let a = V::new(p.x + u.x * rp, p.y + u.y * rp);
    let b = V::new(q.x - u.x * rq, q.y - u.y * rq);
    let sarkma = (22.0 * s).min(dd * 0.03);
    let orta = V::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0 - sarkma);
    yol.move_to(a.nokta());
    yol.add_quad_curve_to(b.nokta(), V::new(2.0 * orta.x - (a.x + b.x) / 2.0, 2.0 * orta.y - (a.y + b.y) / 2.0).nokta());
    yol
}

fn ip_ciz(pm: &mut Pixmap, w: Transform, yol: &Yol, renk_kodu: u32, s: f32) {
    let Some(p) = yol_ts(yol) else { return };
    let mut golge = Paint::default();
    golge.set_color(Color::from_rgba(0.0, 0.0, 0.0, 0.22).unwrap());
    golge.anti_alias = true;
    let kalin = Stroke { width: 2.1 * s + 1.2 * s, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
    // Gölge: sağa ve aşağı (pano y yukarı).
    pm.stroke_path(&p, &golge, &kalin, w.pre_translate(1.2 * s, -2.0 * s), None);
    let mut boya = Paint::default();
    boya.set_color(renk(renk_kodu, 1.0));
    boya.anti_alias = true;
    let ince = Stroke { width: 2.1 * s, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
    pm.stroke_path(&p, &boya, &ince, w, None);
}

impl Pano {
    /// `pencere` (pano px) dikdörtgenini kaplayan pencerenin `parca` kısmını (pencere pikseli, yukarıdan) çizer.
    pub fn ciz(&self, pencere: Dikdortgen, parca: IntRect) -> Pixmap {
        let mut pm = Pixmap::new(parca.width(), parca.height()).expect("parça");
        if self.yakalayici && self.acik {
            // Neredeyse görünmez: bütün ekran bırakma alanı olsun diye.
            pm.fill(Color::from_rgba8(0, 0, 0, 1));
        }
        // Pano (px, y yukarı) → parça pikseli.
        let w = Transform::from_row(1.0, 0.0, 0.0, -1.0, -(pencere.x + parca.x() as f32), pencere.max_y() - parca.y() as f32);
        // Parçanın pano dikdörtgeni (çizilecekleri elemek için).
        let alan = d(
            pencere.x + parca.x() as f32,
            pencere.max_y() - parca.y() as f32 - parca.height() as f32,
            parca.width() as f32,
            parca.height() as f32,
        );
        self.raf_ciz(&mut pm, w, &alan);
        let duzenlenen = self.duzenleme.as_ref().map(|d| d.id);
        for k in &self.kartlar {
            if Some(k.id()) == duzenlenen {
                continue;
            }
            if k.sinirlar().kesisir(&alan) {
                self.kart_ciz(&mut pm, w, k);
            }
        }
        self.ipleri_ciz(&mut pm, w, &alan);
        if let Some(id) = duzenlenen {
            if let Some(k) = self.kartlar.iter().find(|k| k.id() == id) {
                self.kart_ciz(&mut pm, w, k);
                self.duzenleme_ciz(&mut pm, w, k);
            }
        }
        self.hayalet_ciz(&mut pm, w);
        self.ipucu_ciz(&mut pm, w, &alan);
        pm
    }

    fn raf_ciz(&self, pm: &mut Pixmap, w: Transform, alan: &Dikdortgen) {
        let Some(raf) = &self.raf else { return };
        if !self.acik {
            return;
        }
        let g = raf.gelis.deger() as f32;
        let kayma = -(1.0 - g) * (raf.alan.h + 20.0 * raf.s);
        let r = raf.alan.kaydir(0.0, kayma);
        if !r.kesisir(alan) {
            return;
        }
        let ts = w.pre_concat(Transform::from_row(
            r.w / raf.resim.width() as f32,
            0.0,
            0.0,
            -r.h / raf.resim.height() as f32,
            r.x,
            r.max_y(),
        ));
        resim_koy(pm, &raf.resim, ts, 1.0);
    }

    fn kart_ciz(&self, pm: &mut Pixmap, w: Transform, k: &KartDurumu) {
        let Some(c) = &k.cizim else { return };
        let g = k.gorunum();
        if g.saydamlik <= 0.003 {
            return;
        }
        let s = c.s;
        let kart = &c.kart;
        let r = kart.raptiye;
        let olcek = (s as f64 * g.olcek) as f32;
        let saydam = g.saydamlik as f32;
        let kart_ts = |merkez: V| {
            w.pre_translate(merkez.x as f32, merkez.y as f32)
                .pre_rotate(g.aci.to_degrees() as f32)
                .pre_scale(olcek, olcek)
                .pre_translate(-r.x, -r.y)
        };
        let resim_esle = resimden_pt(&kart.resim, kart.boyut.w, kart.boyut.h);
        // Gölge.
        let kk = g.kalkma;
        let (ox, oy, op) = if kart.seffaf {
            (1.0 + 6.0 * kk, -(2.0 + 11.0 * kk), 0.4 - 0.06 * kk)
        } else {
            (1.5 + 8.0 * kk, -2.5 - 13.0 * kk, 0.36 + 0.06 * kk)
        };
        if kart.resim.width() > 1 {
            let merkez = V::new(g.merkez.x + ox * s as f64, g.merkez.y + oy * s as f64);
            let pay = c.golge_pay;
            let ts = kart_ts(merkez).pre_concat(resim_esle).pre_translate(-pay, -pay);
            let a0 = (op * (1.0 - kk)) as f32 * saydam;
            let a1 = (op * kk) as f32 * saydam;
            resim_koy(pm, &c.golge[0], ts, a0);
            resim_koy(pm, &c.golge[1], ts, a1);
            // Kart.
            resim_koy(pm, &kart.resim, kart_ts(g.merkez).pre_concat(resim_esle), saydam);
        }
        // Takvimden kopan yaprak (kartın üstünde, raptiyenin altında).
        if let Some(y) = &k.yaprak {
            let t = y.t.min(YAPRAK_SURESI);
            let kopma = 0.2;
            let (mut x, mut yy, mut a, mut b_) = (0.0f64, 0.0f64, 0.0f64, 1.0f64);
            if t < kopma {
                let u = t / kopma;
                a = y.yon * 0.1 * u * u;
                b_ = 1.0 + 0.035 * u;
                x = y.yon * 3.0 * u;
            } else {
                let te = t - kopma;
                let (gg, kk2) = (7000.0, 4.0);
                yy = -(gg / kk2) * (te - (1.0 - (-kk2 * te).exp()) / kk2);
                x = y.yon * (3.0 + 55.0 * te) + (te * 9.0).sin() * 6.0;
                a = y.yon * (0.1 + 1.5 * te) + 0.09 * (te * 12.0).sin();
                b_ = 1.035;
            }
            let u = t / YAPRAK_SURESI;
            let opak = if u < 0.62 { 1.0 } else { (1.0 - (u - 0.62) / 0.38).max(0.0) };
            let r_ = y.alan;
            let ts = kart_ts(g.merkez)
                .pre_translate(r_.mid_x() + x as f32, r_.max_y() + yy as f32)
                .pre_rotate(a.to_degrees() as f32)
                .pre_scale(b_ as f32, b_ as f32)
                .pre_translate(-r_.w / 2.0, -r_.h)
                .pre_concat(resimden_pt(&y.sayfa, r_.w, r_.h));
            resim_koy(pm, &y.sayfa, ts, opak as f32 * saydam);
        }
        // Boyut tutamaçları.
        if self.tutamac_gorunur(k.id()) {
            let ic = kart.icerik_kutusu().ic(-3.0, -3.0);
            let mut yol = Yol::new();
            yol.add_rect(ic);
            for p in [cizim::n(ic.x, ic.y), cizim::n(ic.max_x(), ic.y), cizim::n(ic.x, ic.max_y()), cizim::n(ic.max_x(), ic.max_y())] {
                yol.add_ellipse_in(d(p.x - 4.0, p.y - 4.0, 8.0, 8.0));
            }
            if let Some(p) = yol.yol() {
                let mut boya = Paint::default();
                boya.set_color(Color::from_rgba(0.15, 0.15, 0.15, 0.55).unwrap());
                boya.anti_alias = true;
                let st = Stroke { width: 1.2, dash: StrokeDash::new(vec![5.0, 4.0], 0.0), ..Default::default() };
                pm.stroke_path(&p, &boya, &st, kart_ts(g.merkez), None);
            }
        }
        // Raptiye ve gölgesi (kartla dönmez).
        if kart.raptiyeli {
            let t = &c.tutucu;
            let z = g.raptiye_z;
            let gorunurluk = (2.4 - z).clamp(0.0, 1.0);
            let taban = c.raptiye_taban as f64;
            let sc = taban * (1.0 + 0.14 * z) * (1.0 - 0.06 * g.vurus) * g.raptiye_buyume;
            let (bw, bh) = (t.boyut.w, t.boyut.h);
            let pin_esle = |r: &Pixmap| Transform::from_row(bw / r.width() as f32, 0.0, 0.0, -bh / r.height() as f32, -bw / 2.0, bh / 2.0);
            let (tb, uz) = if t.buzdolabi { ((1.5, -3.5), (6.0, -10.0)) } else { ((3.5, -4.5), (9.0, -13.0)) };
            let u = z.min(1.8);
            let gx = (tb.0 + (uz.0 - tb.0) * u) * taban * s as f64;
            let gy = (tb.1 + (uz.1 - tb.1) * u) * taban * s as f64;
            let gs = taban * (1.0 + 0.28 * u) * g.raptiye_buyume;
            let golge_ts = w
                .pre_translate((g.merkez.x + gx + g.raptiye_kayma.x) as f32, (g.merkez.y + gy + g.raptiye_kayma.y) as f32)
                .pre_scale((gs * s as f64) as f32, (gs * s as f64) as f32)
                .pre_concat(pin_esle(&t.golge));
            let golge_op = gorunurluk * (0.95 - 0.3 * u.min(1.2)) * g.raptiye_saydamlik * g.saydamlik;
            resim_koy(pm, &t.golge, golge_ts, golge_op as f32);
            let pin_ts = w
                .pre_translate(
                    (g.merkez.x + g.raptiye_kayma.x) as f32,
                    (g.merkez.y + z * 1.5 * s as f64 + g.raptiye_kayma.y) as f32,
                )
                .pre_scale((sc * s as f64) as f32, (sc * s as f64) as f32)
                .pre_concat(pin_esle(&t.resim));
            resim_koy(pm, &t.resim, pin_ts, (gorunurluk * g.raptiye_saydamlik * g.saydamlik) as f32);
        }
    }

    fn ipleri_ciz(&self, pm: &mut Pixmap, w: Transform, alan: &Dikdortgen) {
        if !self.acik && self.kartlar.iter().all(|k| k.gizli) {
            return;
        }
        for ip in &self.depo.baglantilar {
            let (Some((a, ra)), Some((b, rb))) = (self.raptiye_yeri(ip.a), self.raptiye_yeri(ip.b)) else { continue };
            if let Some(sinir) = self.ip_alani(ip) {
                if !sinir.kesisir(alan) {
                    continue;
                }
            }
            // İp de kartlar kadar saydam (belirirken, kaybolurken).
            let saydam = [ip.a, ip.b]
                .iter()
                .filter_map(|id| self.kartlar.iter().find(|k| k.id() == *id))
                .map(|k| k.gorunum().saydamlik)
                .fold(1.0f64, f64::min);
            if saydam < 0.05 {
                continue;
            }
            let s = self.ekran_olcegi(a) as f64;
            let renk_kodu = IP_RENKLERI[ip.renk.clamp(0, IP_RENKLERI.len() as i32 - 1) as usize].1;
            ip_ciz(pm, w, &ip_yolu(a, ra, b, rb, s), renk_kodu, s as f32);
        }
        if let Some((bas, r, uc)) = self.gecici_ip() {
            let s = self.ekran_olcegi(bas) as f64;
            ip_ciz(pm, w, &ip_yolu(bas, r, uc, 1.5 * s, s), IP_RENKLERI[self.son_ip_rengi.clamp(0, 4) as usize].1, s as f32);
        }
    }

    fn duzenleme_ciz(&self, pm: &mut Pixmap, w: Transform, k: &KartDurumu) {
        let Some(dz) = &self.duzenleme else { return };
        let Some((resim, alan)) = &dz.katman else { return };
        let Some(c) = &k.cizim else { return };
        let g = k.gorunum();
        let olcek = (c.s as f64 * g.olcek) as f32;
        let r = c.kart.raptiye;
        let ts = w
            .pre_translate(g.merkez.x as f32, g.merkez.y as f32)
            .pre_rotate(g.aci.to_degrees() as f32)
            .pre_scale(olcek, olcek)
            .pre_translate(-r.x, -r.y)
            .pre_concat(Transform::from_row(
                alan.w / resim.width() as f32,
                0.0,
                0.0,
                -alan.h / resim.height() as f32,
                alan.x,
                alan.max_y(),
            ));
        resim_koy(pm, resim, ts, g.saydamlik as f32);
    }

    fn hayalet_ciz(&self, pm: &mut Pixmap, w: Transform) {
        let Some((_, bolge, hedef)) = self.hayalet() else { return };
        let Some(raf) = &self.raf else { return };
        let s = raf.s;
        let x = (bolge.x * s).round().max(0.0) as u32;
        let y = ((raf.boyut.h - bolge.max_y()) * s).round().max(0.0) as u32;
        let (pw, ph) = ((bolge.w * s).round() as u32, (bolge.h * s).round() as u32);
        let Some(parca) = cizim::resim::kirp(&raf.resim, x, y, pw.max(1), ph.max(1)) else { return };
        let ts = w.pre_concat(Transform::from_row(
            hedef.w / parca.width() as f32,
            0.0,
            0.0,
            -hedef.h / parca.height() as f32,
            hedef.x,
            hedef.max_y(),
        ));
        resim_koy(pm, &parca, ts, 0.9);
    }

    fn ipucu_ciz(&self, pm: &mut Pixmap, w: Transform, alan: &Dikdortgen) {
        let (Some((yazi, kalan)), Some(raf)) = (&self.ipucu, &self.raf) else { return };
        let Some(a) = self.ipucu_alani() else { return };
        if !a.kesisir(alan) {
            return;
        }
        let s = raf.s;
        let font = cizim::sistem_fontu(12.5, cizim::Agirlik::Orta);
        let genislik = (raf.boyut.w - 20.0).min(cizim::tek_satir_genisligi(yazi, &font).ceil() + 28.0);
        let boyut = cizim::b(genislik, 26.0);
        let mut c = Baglam::new(boyut, s);
        let mut yol = Yol::new();
        yol.add_rounded_rect(d(0.0, 0.0, genislik, 26.0), 9.0, 9.0);
        c.set_fill_color(Color::from_rgba(0.1, 0.1, 0.1, 0.82).unwrap());
        c.add_path(&yol);
        c.fill_path(false);
        cizim::yaz(&mut c, yazi, d(10.0, 0.0, genislik - 20.0, 26.0), &font, 0xFFFFFF, 1.0, Hizalama::Orta, true, None, false);
        let r = c.resim();
        let x = raf.alan.x + (raf.boyut.w - genislik - 8.0) * s;
        let y = raf.alan.max_y() + 6.0 * s;
        let ts = w.pre_concat(Transform::from_row(genislik * s / r.width() as f32, 0.0, 0.0, -26.0 * s / r.height() as f32, x, y + 26.0 * s));
        let opak = (*kalan / 0.25).clamp(0.0, 1.0) as f32;
        resim_koy(pm, &r, ts, opak);
        let _ = FillRule::Winding;
    }
}
