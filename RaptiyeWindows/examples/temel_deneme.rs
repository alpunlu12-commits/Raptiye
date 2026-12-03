//! Çizim temelinin denemesi: gölge, gradyan, yazı, emoji, kırpma. PNG'yi çıktı klasörüne yazar.
use raptiye::cizim::*;

fn main() {
    let cikti = std::env::args().nth(1).unwrap_or_else(|| "deneme.png".into());
    let mut c = Baglam::new(b(420.0, 300.0), 2.0);
    c.set_fill_color(renk(0xC9A36B, 1.0));
    c.fill_rect(d(0.0, 0.0, 420.0, 300.0));
    // Gölgeli sarı not, gradyanlı.
    c.save_gstate();
    c.set_shadow(3.0, -5.0, 8.0, renk(0x000000, 0.5));
    c.set_fill_color(renk(0xFFE873, 1.0));
    c.fill_rect(d(20.0, 80.0, 188.0, 188.0));
    c.restore_gstate();
    c.save_gstate();
    c.clip_to_rect(d(20.0, 80.0, 188.0, 188.0));
    let g = gradyan(&[renk(0x000000, 0.0), renk(0x000000, 0.2)], &[0.0, 1.0]);
    c.draw_linear_gradient(&g, n(150.0, 140.0), n(208.0, 80.0), GRADYAN_UZATMA);
    c.restore_gstate();
    let f = font(NOT_FONTU, 22.0);
    yaz(&mut c, "Kahve molası ☕️ 15.00\nğüşıöç İĞÜŞÖÇ", d(36.0, 100.0, 156.0, 150.0), &f, MUREKKEP, 0.92, Hizalama::Sol, false, None, false);
    // Dairesel gradyan raptiye.
    let g2 = gradyan(&[renk(0xFF8A80, 1.0), renk(0xE53935, 1.0), renk(0x8E1C1A, 1.0)], &[0.0, 0.5, 1.0]);
    c.save_gstate();
    c.set_shadow(2.0, -3.0, 3.0, renk(0x000000, 0.45));
    c.begin_transparency_layer();
    c.add_ellipse_in(d(100.0, 250.0, 22.0, 22.0));
    c.clip(false);
    c.draw_radial_gradient(&g2, n(107.0, 266.0), 0.0, n(111.0, 261.0), 12.0, GRADYAN_UZAT);
    c.end_transparency_layer();
    c.restore_gstate();
    // Takvim yazıları.
    let ff = font("BodoniSvtyTwoITCTT-Bold", 76.0);
    yaz(&mut c, "2", d(230.0, 150.0, 160.0, 100.0), &ff, 0x8B1A1A, 1.0, Hizalama::Orta, false, None, false);
    yaz(&mut c, "✦ YAPRAK TAKVİM ✦", d(230.0, 260.0, 170.0, 20.0), &font("Copperplate-Bold", 11.5), 0x222222, 1.0, Hizalama::Orta, false, None, false);
    yaz(&mut c, "Salı · Cemaziyelevvel", d(230.0, 120.0, 170.0, 20.0), &font("BodoniSvtyTwoITCTT-BookIta", 12.0), 0x222222, 1.0, Hizalama::Orta, false, None, true);
    let yol = metin_yolu("İstanbul", &font("SnellRoundhand-Black", 28.0));
    c.translate_by(240.0, 40.0);
    c.rotate_by(0.15);
    c.set_fill_color(renk(0x1565C0, 1.0));
    c.add_path(&yol);
    c.fill_path(false);
    c.make_image().save_png(&cikti).unwrap();
    println!("yazıldı: {cikti}");
}
