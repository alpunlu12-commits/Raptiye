//! Geometri, renk ve tekrarlanabilir rastgele sayılar. Mac sürümündeki CGPoint/CGSize/CGRect ve
//! MantarCizici yardımcılarının karşılığı. Bütün ölçüler nokta (pt), y yukarı doğru (Core Graphics gibi).

use tiny_skia::Color;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Nokta {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Boyut {
    pub w: f32,
    pub h: f32,
}

/// Dikdörtgen: (x, y) sol alt köşe (y yukarı), w genişlik, h yükseklik.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dikdortgen {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn n(x: f32, y: f32) -> Nokta {
    Nokta { x, y }
}
pub const fn b(w: f32, h: f32) -> Boyut {
    Boyut { w, h }
}
pub const fn d(x: f32, y: f32, w: f32, h: f32) -> Dikdortgen {
    Dikdortgen { x, y, w, h }
}

impl Nokta {
    pub const SIFIR: Nokta = n(0.0, 0.0);
    pub fn uzaklik(self, o: Nokta) -> f32 {
        (self.x - o.x).hypot(self.y - o.y)
    }
    pub fn arti(self, dx: f32, dy: f32) -> Nokta {
        n(self.x + dx, self.y + dy)
    }
}

impl Boyut {
    pub fn carp(self, s: f32) -> Boyut {
        b(self.w * s, self.h * s)
    }
}

impl Dikdortgen {
    pub fn boyuttan(boyut: Boyut) -> Dikdortgen {
        d(0.0, 0.0, boyut.w, boyut.h)
    }
    pub fn min_x(&self) -> f32 {
        self.x
    }
    pub fn min_y(&self) -> f32 {
        self.y
    }
    pub fn max_x(&self) -> f32 {
        self.x + self.w
    }
    pub fn max_y(&self) -> f32 {
        self.y + self.h
    }
    pub fn mid_x(&self) -> f32 {
        self.x + self.w / 2.0
    }
    pub fn mid_y(&self) -> f32 {
        self.y + self.h / 2.0
    }
    pub fn merkez(&self) -> Nokta {
        n(self.mid_x(), self.mid_y())
    }
    pub fn boyut(&self) -> Boyut {
        b(self.w, self.h)
    }
    /// CGRect.insetBy(dx:dy:) gibi (negatif değer büyütür).
    pub fn ic(&self, dx: f32, dy: f32) -> Dikdortgen {
        d(self.x + dx, self.y + dy, self.w - 2.0 * dx, self.h - 2.0 * dy)
    }
    /// CGRect.offsetBy(dx:dy:)
    pub fn kaydir(&self, dx: f32, dy: f32) -> Dikdortgen {
        d(self.x + dx, self.y + dy, self.w, self.h)
    }
    pub fn icerir(&self, p: Nokta) -> bool {
        p.x >= self.x && p.x <= self.max_x() && p.y >= self.y && p.y <= self.max_y()
    }
    pub fn icerir_kutu(&self, r: &Dikdortgen) -> bool {
        r.x >= self.x && r.y >= self.y && r.max_x() <= self.max_x() && r.max_y() <= self.max_y()
    }
    pub fn kesisir(&self, r: &Dikdortgen) -> bool {
        self.x < r.max_x() && r.x < self.max_x() && self.y < r.max_y() && r.y < self.max_y()
    }
    pub fn birlesim(&self, r: &Dikdortgen) -> Dikdortgen {
        if self.w <= 0.0 || self.h <= 0.0 {
            return *r;
        }
        if r.w <= 0.0 || r.h <= 0.0 {
            return *self;
        }
        let x0 = self.x.min(r.x);
        let y0 = self.y.min(r.y);
        let x1 = self.max_x().max(r.max_x());
        let y1 = self.max_y().max(r.max_y());
        d(x0, y0, x1 - x0, y1 - y0)
    }
    pub fn kesisim(&self, r: &Dikdortgen) -> Option<Dikdortgen> {
        let x0 = self.x.max(r.x);
        let y0 = self.y.max(r.y);
        let x1 = self.max_x().min(r.max_x());
        let y1 = self.max_y().min(r.max_y());
        if x1 > x0 && y1 > y0 {
            Some(d(x0, y0, x1 - x0, y1 - y0))
        } else {
            None
        }
    }
    pub fn bos_mu(&self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }
}

/// 0xRRGGBB rengini ve saydamlığı tiny-skia rengine çevirir (MantarCizici.renk).
pub fn renk(h: u32, a: f32) -> Color {
    Color::from_rgba(
        ((h >> 16) & 0xFF) as f32 / 255.0,
        ((h >> 8) & 0xFF) as f32 / 255.0,
        (h & 0xFF) as f32 / 255.0,
        a.clamp(0.0, 1.0),
    )
    .unwrap_or(Color::BLACK)
}

/// İki rengi karıştırır (`t` = 0 ise `a`, 1 ise `b`). MantarCizici.karistir.
pub fn karistir(a: u32, b: u32, t: f32) -> u32 {
    let kanal = |kaydir: u32| -> u32 {
        let x = ((a >> kaydir) & 0xFF) as f32;
        let y = ((b >> kaydir) & 0xFF) as f32;
        ((x + (y - x) * t).round().clamp(0.0, 255.0) as u32) << kaydir
    };
    kanal(16) | kanal(8) | kanal(0)
}

/// Tekrarlanabilir rastgele sayı üreteci (MantarRastgele, splitmix64): aynı tohum, aynı doku.
#[derive(Clone, Debug)]
pub struct Rastgele {
    durum: u64,
}

impl Rastgele {
    pub fn new(tohum: u64) -> Self {
        Rastgele { durum: tohum.wrapping_add(0x9E37_79B9_7F4A_7C15) }
    }
    pub fn sonraki(&mut self) -> u64 {
        self.durum = self.durum.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.durum;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// `a` ile `b` arasında düzgün dağılımlı sayı.
    pub fn sayi(&mut self, a: f32, b: f32) -> f32 {
        let u = (self.sonraki() >> 11) as f64 / (1u64 << 53) as f64;
        (a as f64 + (b as f64 - a as f64) * u) as f32
    }
    /// 0..n arasında tam sayı.
    pub fn tam(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.sonraki() % n as u64) as usize
        }
    }
}

/// Swift'teki `Double.random(in:)` yerine: tohumsuz, saate dayalı rastgele sayı.
pub fn zar(a: f32, b: f32) -> f32 {
    use std::cell::Cell;
    thread_local! {
        static D: Cell<u64> = Cell::new({
            let t = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(1);
            t ^ 0xA5A5_5A5A_1234_5678
        });
    }
    D.with(|c| {
        let mut r = Rastgele { durum: c.get() };
        let v = r.sayi(a, b);
        c.set(r.durum);
        v
    })
}
