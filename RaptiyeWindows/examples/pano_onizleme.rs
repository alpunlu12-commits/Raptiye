//! Panoyu Mac'te sahte bir ekranla kurar, örnek kartları asar, birkaç etkileşim dener ve ekranı PNG'ye döker.
//! Kullanım: pano_onizleme <çıktı klasörü>
use std::cell::Cell;
use std::rc::Rc;

use raptiye::cizim::{self, d, Dikdortgen};
use raptiye::model::PanoDeposu;
use raptiye::pano::{Ekran, Ortam, Pano, Tuslar, V};

struct SahteOrtam {
    ekran: Ekran,
    fare: Rc<Cell<V>>,
}

impl Ortam for SahteOrtam {
    fn ekranlar(&self) -> Vec<Ekran> {
        vec![self.ekran]
    }
    fn fare(&self) -> V {
        self.fare.get()
    }
    fn bugun(&self) -> chrono::NaiveDate {
        chrono::Local::now().date_naive()
    }
    fn dosya_onizlemesi(&self, _yol: &std::path::Path) -> Option<cizim::Resim> {
        None
    }
}

fn kaydet(pano: &Pano, ekran: &Ekran, arka: &cizim::Resim, yol: &str) {
    let (w, h) = (ekran.cerceve.w as u32, ekran.cerceve.h as u32);
    let ust = pano.ciz(ekran.cerceve, tiny_skia::IntRect::from_xywh(0, 0, w, h).unwrap());
    let mut son = arka.clone();
    son.draw_pixmap(0, 0, ust.as_ref(), &tiny_skia::PixmapPaint::default(), tiny_skia::Transform::identity(), None);
    son.save_png(yol).unwrap();
    println!("yazıldı {yol}");
}

fn adim(pano: &mut Pano, sn: f64) {
    let n = (sn * 60.0) as usize;
    for _ in 0..n {
        pano.tik(1.0 / 60.0);
    }
}

fn main() {
    let cikti = std::env::args().nth(1).expect("çıktı klasörü");
    let veri = format!("{cikti}/veri");
    let _ = std::fs::remove_dir_all(&veri);
    std::env::set_var("RAPTIYE_KLASOR", &veri);
    let olcek: f32 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let (w, h) = (1920.0 * olcek, 1080.0 * olcek);
    let ekran = Ekran { cerceve: d(0.0, -h, w, h), gorunur: d(0.0, -h + 48.0 * olcek, w, h - 48.0 * olcek), olcek, ana: true };
    let fare = Rc::new(Cell::new(V::new(900.0, -500.0)));
    let depo = PanoDeposu::ac(veri.into());
    let mut pano = Pano::new(depo, Box::new(SahteOrtam { ekran, fare: fare.clone() }));
    let t0 = std::time::Instant::now();
    let arka = cizim::mantar::mantar(cizim::b(1920.0, 1080.0), olcek, 1, 7, Some(0.0), true);
    println!("mantar {:?}", t0.elapsed());
    pano.goster(false);
    pano.ornek_pano_kur();
    adim(&mut pano, 4.0);
    println!("kart sayısı {}", pano.kartlar.len());
    kaydet(&pano, &ekran, &arka, &format!("{cikti}/1-ornek.png"));

    // Bir notu tutup sürükle: ortada sallanırken fotoğraf.
    let i = pano.kartlar.iter().position(|k| k.oge.metin.starts_with("Abacus")).unwrap();
    let p0 = pano.kartlar[i].pivot;
    let tut = V::new(p0.x, p0.y - 80.0 * olcek as f64);
    pano.fare_bas(tut, 1, Tuslar::default());
    for k in 1..=20 {
        let t = k as f64 / 20.0;
        pano.fare_surukle(V::new(tut.x + 500.0 * t * olcek as f64, tut.y - 150.0 * t * olcek as f64));
        adim(&mut pano, 1.0 / 60.0);
    }
    kaydet(&pano, &ekran, &arka, &format!("{cikti}/2-surukleme.png"));
    pano.fare_birak(V::new(tut.x + 500.0 * olcek as f64, tut.y - 150.0 * olcek as f64));
    adim(&mut pano, 2.0);
    // Yeni not, yazı yaz.
    pano.yeni_not(None, raptiye::model::Malzeme::Not);
    adim(&mut pano, 0.6);
    for c in "Kahve molası ☕️\n1. süt\n2. ekmek".chars() {
        let t = if c == '\n' { raptiye::pano::Tus::Enter } else { raptiye::pano::Tus::Karakter(c) };
        pano.tus(t);
    }
    adim(&mut pano, 0.3);
    kaydet(&pano, &ekran, &arka, &format!("{cikti}/3-yazarken.png"));
    pano.duzenlemeyi_bitir();
    adim(&mut pano, 1.5);
    kaydet(&pano, &ekran, &arka, &format!("{cikti}/4-bitti.png"));
    let istekler: Vec<String> = pano.istekler.iter().map(|i| format!("{i:?}").chars().take(60).collect()).collect();
    println!("istekler: {}", istekler.join(" | "));
    let _ = Dikdortgen::default();
}
