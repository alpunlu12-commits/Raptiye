//! Uygulama simgesini (mantar::ikon) birkaç boyda PNG'ye yazar; Betik ICO'ya paketler.
use raptiye::cizim::*;
fn main() {
    let klasor = std::env::args().nth(1).expect("klasör");
    for boy in [16u32, 20, 24, 32, 40, 48, 64, 128, 256] {
        let mut c = Baglam::new(b(boy as f32, boy as f32), 1.0);
        mantar::ikon(&mut c, d(0.0, 0.0, boy as f32, boy as f32));
        c.make_image().save_png(format!("{klasor}/ikon-{boy}.png")).unwrap();
    }
}
