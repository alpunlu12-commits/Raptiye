use raptiye::cizim::*;
fn main() {
    let cikti = std::env::args().nth(1).unwrap();
    for (i, olcek) in [1.0f32, 2.0].iter().enumerate() {
        let mut c = Baglam::new(b(300.0, 120.0), *olcek);
        c.set_fill_color(renk(0xFFE873, 1.0));
        c.fill_rect(d(0.0, 0.0, 300.0, 120.0));
        let f = font(NOT_FONTU, 22.0);
        yaz(&mut c, "Kahve molası ☕️ 🎬 ✓ ❄️", d(10.0, 10.0, 280.0, 100.0), &f, MUREKKEP, 0.92, Hizalama::Sol, false, None, false);
        c.make_image().save_png(format!("{cikti}/emoji{i}.png")).unwrap();
    }
}
