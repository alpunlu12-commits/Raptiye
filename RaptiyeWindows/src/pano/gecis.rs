//! Süreye bağlı geçiş (Mac'teki `Gecis`): bir değeri belli sürede, seçilen eğriyle hedefe götürür.
//! Adımlar art arda eklenebilir.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Egri {
    Hizlanan,
    Yavaslayan,
    Yumusak,
}

#[derive(Clone, Debug)]
pub struct Gecis {
    deger: f64,
    adimlar: Vec<(f64, f64, Egri)>,
    bas: f64,
    gecen: f64,
}

impl Gecis {
    pub fn new(deger: f64) -> Self {
        Gecis { deger, adimlar: Vec::new(), bas: 0.0, gecen: 0.0 }
    }
    pub fn deger(&self) -> f64 {
        self.deger
    }
    pub fn suruyor(&self) -> bool {
        !self.adimlar.is_empty()
    }
    fn son_hedef(&self) -> f64 {
        self.adimlar.last().map(|a| a.0).unwrap_or(self.deger)
    }
    pub fn ayarla(&mut self, d: f64) {
        self.deger = d;
        self.adimlar.clear();
        self.gecen = 0.0;
    }
    /// Süren geçişi bırakıp yenisini başlatır.
    pub fn git(&mut self, hedef: f64, sure: f64, egri: Egri) {
        self.adimlar.clear();
        self.sonra(hedef, sure, egri);
    }
    /// Süren geçişin ardına ekler.
    pub fn sonra(&mut self, hedef: f64, sure: f64, egri: Egri) {
        if self.adimlar.is_empty() {
            self.bas = self.deger;
            self.gecen = 0.0;
        }
        self.adimlar.push((hedef, sure, egri));
    }
    pub fn bekle(&mut self, sure: f64) {
        let h = self.son_hedef();
        self.sonra(h, sure, Egri::Yumusak);
    }
    pub fn ilerle(&mut self, dt: f64) {
        let mut kalan = dt;
        while let Some(&(hedef, sure, egri)) = self.adimlar.first() {
            let adim = (kalan.min(sure - self.gecen)).max(0.0);
            self.gecen += adim;
            kalan -= adim;
            let t = if sure > 0.0 { (self.gecen / sure).min(1.0) } else { 1.0 };
            let e = match egri {
                Egri::Hizlanan => t * t * t,
                Egri::Yavaslayan => 1.0 - (1.0 - t).powi(3),
                Egri::Yumusak => t * t * (3.0 - 2.0 * t),
            };
            self.deger = self.bas + (hedef - self.bas) * e;
            if t < 1.0 {
                break;
            }
            self.adimlar.remove(0);
            self.bas = self.deger;
            self.gecen = 0.0;
            if kalan <= 0.0 {
                break;
            }
        }
    }
}
