//! Resimler: tiny-skia Pixmap (önceden çarpılmış RGBA, satırlar yukarıdan aşağı). Okuma/yazma, küçültme,
//! gürültü, bulanıklaştırma ve kenar genişletme (Core Image filtrelerinin karşılıkları).

use tiny_skia::{IntSize, Pixmap, PremultipliedColorU8};

pub type Resim = Pixmap;

pub fn bos(w: u32, h: u32) -> Resim {
    Pixmap::new(w.max(1), h.max(1)).expect("resim boyu")
}

/// Düz (önceden çarpılmamış) RGBA verisinden resim.
pub fn rgba_den(w: u32, h: u32, veri: &[u8]) -> Option<Resim> {
    if w == 0 || h == 0 || veri.len() < (w * h * 4) as usize {
        return None;
    }
    let mut v = Vec::with_capacity((w * h * 4) as usize);
    for p in veri.chunks_exact(4).take((w * h) as usize) {
        let a = p[3] as u32;
        v.push(((p[0] as u32 * a + 127) / 255) as u8);
        v.push(((p[1] as u32 * a + 127) / 255) as u8);
        v.push(((p[2] as u32 * a + 127) / 255) as u8);
        v.push(p[3]);
    }
    Pixmap::from_vec(v, IntSize::from_wh(w, h)?)
}

/// Düz RGBA verisi (önceden çarpılmamış).
pub fn rgba_duz(r: &Resim) -> Vec<u8> {
    let mut v = Vec::with_capacity(r.data().len());
    for p in r.pixels() {
        let c = p.demultiply();
        v.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    v
}

/// Kodlanmış resim verisini (PNG, JPEG, GIF, WebP, BMP) okur; EXIF yönünü düzeltir, en uzun kenarı `en_fazla`ya indirir.
pub fn veriden(veri: &[u8], en_fazla: u32) -> Option<Resim> {
    use image::ImageDecoder;
    let okuyucu = image::ImageReader::new(std::io::Cursor::new(veri)).with_guessed_format().ok()?;
    let mut cozucu = okuyucu.into_decoder().ok()?;
    let yon = cozucu.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut res = image::DynamicImage::from_decoder(cozucu).ok()?;
    res.apply_orientation(yon);
    dinamikten(res, en_fazla)
}

pub fn dosyadan(yol: &std::path::Path, en_fazla: u32) -> Option<Resim> {
    let veri = std::fs::read(yol).ok()?;
    veriden(&veri, en_fazla)
}

fn dinamikten(res: image::DynamicImage, en_fazla: u32) -> Option<Resim> {
    let rgba = res.to_rgba8();
    let (w, h) = rgba.dimensions();
    if en_fazla > 0 && w.max(h) > en_fazla {
        let oran = en_fazla as f32 / w.max(h) as f32;
        let nw = ((w as f32 * oran).round() as u32).max(1);
        let nh = ((h as f32 * oran).round() as u32).max(1);
        // Kenarda renk sızmasın diye önce çarpılmış veride küçült.
        let on = rgba_den(w, h, rgba.as_raw())?;
        return Some(olcekle(&on, nw, nh));
    }
    let (w, h) = rgba.dimensions();
    rgba_den(w, h, rgba.as_raw())
}

pub fn png_veri(r: &Resim) -> Vec<u8> {
    r.encode_png().unwrap_or_default()
}

pub fn png_oku(veri: &[u8]) -> Option<Resim> {
    veriden(veri, 0)
}

/// JPEG (saydamlık beyazın üstüne düşer).
pub fn jpeg_veri(r: &Resim, kalite: u8) -> Vec<u8> {
    let mut rgb = Vec::with_capacity((r.width() * r.height() * 3) as usize);
    for p in r.pixels() {
        let a = 255 - p.alpha() as u32;
        rgb.push((p.red() as u32 + a).min(255) as u8);
        rgb.push((p.green() as u32 + a).min(255) as u8);
        rgb.push((p.blue() as u32 + a).min(255) as u8);
    }
    let mut cikti = Vec::new();
    let mut k = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cikti, kalite);
    if k.encode(&rgb, r.width(), r.height(), image::ExtendedColorType::Rgb8).is_err() {
        return Vec::new();
    }
    cikti
}

/// Yüksek kaliteli yeniden boyutlandırma (önceden çarpılmış veride, Catmull-Rom).
pub fn olcekle(r: &Resim, w: u32, h: u32) -> Resim {
    let (w, h) = (w.max(1), h.max(1));
    if w == r.width() && h == r.height() {
        return r.clone();
    }
    let kaynak: image::RgbaImage =
        image::ImageBuffer::from_raw(r.width(), r.height(), r.data().to_vec()).expect("resim verisi");
    // Çok küçültmede önce yarıya yarıya inmek kaliteyi korur ve hızlıdır.
    let mut ara = kaynak;
    while ara.width() / 2 >= w * 2 && ara.height() / 2 >= h * 2 {
        let (aw, ah) = (ara.width() / 2, ara.height() / 2);
        ara = image::imageops::resize(&ara, aw, ah, image::imageops::FilterType::Triangle);
    }
    let son = image::imageops::resize(&ara, w, h, image::imageops::FilterType::CatmullRom);
    let mut v = son.into_raw();
    // Catmull-Rom önceden çarpılmış veride renk > alfa taşması yapabilir: düzelt.
    for p in v.chunks_exact_mut(4) {
        let a = p[3];
        p[0] = p[0].min(a);
        p[1] = p[1].min(a);
        p[2] = p[2].min(a);
    }
    Pixmap::from_vec(v, IntSize::from_wh(w, h).unwrap()).expect("resim")
}

/// Dikdörtgen bir parça (piksel cinsinden, yukarıdan).
pub fn kirp(r: &Resim, x: u32, y: u32, w: u32, h: u32) -> Option<Resim> {
    r.clone_rect(tiny_skia::IntRect::from_xywh(x as i32, y as i32, w, h)?)
}

/// Core Image CIRandomGenerator + CIColorControls(doygunluk 0, kontrast) + Gauss bulanıklığı:
/// gri gürültü (opak). MantarCizici.gurultu.
pub fn gurultu(w: u32, h: u32, bulanik: f32, kontrast: f32, tohum: u64) -> Resim {
    let mut r = super::temel::Rastgele::new(tohum);
    let mut v = Vec::with_capacity((w * h * 4) as usize);
    for _ in 0..(w * h) {
        let x = r.sonraki();
        let k = (x & 0xFFFF) as f32 / 65535.0;
        let y = ((x >> 16) & 0xFFFF) as f32 / 65535.0;
        let m = ((x >> 32) & 0xFFFF) as f32 / 65535.0;
        let lum = 0.2126 * k + 0.7152 * y + 0.0722 * m;
        let g = ((lum - 0.5) * kontrast + 0.5).clamp(0.0, 1.0);
        let b = (g * 255.0).round() as u8;
        v.extend_from_slice(&[b, b, b, 255]);
    }
    let mut res = Pixmap::from_vec(v, IntSize::from_wh(w.max(1), h.max(1)).unwrap()).unwrap();
    if bulanik > 0.0 {
        bulaniklastir(&mut res, bulanik);
    }
    res
}

/// Gauss bulanıklığı (üç kutu bulanıklığıyla yaklaşık), bütün kanallar. Kenarlar uzatılır (clampedToExtent gibi).
pub fn bulaniklastir(r: &mut Resim, sigma: f32) {
    if sigma <= 0.2 {
        return;
    }
    let (w, h) = (r.width() as usize, r.height() as usize);
    let kutular = kutu_boylari(sigma);
    let veri = r.data_mut();
    let mut ara = vec![0u8; veri.len()];
    for &yaricap in &kutular {
        kutu_yatay(veri, &mut ara, w, h, 4, yaricap);
        kutu_dikey(&ara, veri, w, h, 4, yaricap);
    }
}

/// Tek kanallı (alfa) Gauss bulanıklığı.
pub fn alfa_bulaniklastir(alfa: &mut [u8], w: usize, h: usize, sigma: f32) {
    if sigma <= 0.2 {
        return;
    }
    let mut ara = vec![0u8; alfa.len()];
    for &yaricap in &kutu_boylari(sigma) {
        kutu_yatay(alfa, &mut ara, w, h, 1, yaricap);
        kutu_dikey(&ara, alfa, w, h, 1, yaricap);
    }
}

fn kutu_boylari(sigma: f32) -> [usize; 3] {
    // "Boxes for Gauss": n = 3 kutu.
    let n = 3.0f32;
    let w_ideal = (12.0 * sigma * sigma / n + 1.0).sqrt();
    let mut wl = w_ideal.floor() as i32;
    if wl % 2 == 0 {
        wl -= 1;
    }
    let wu = wl + 2;
    let m_ideal = (12.0 * sigma * sigma - n * (wl * wl) as f32 - 4.0 * n * wl as f32 - 3.0 * n) / (-4.0 * wl as f32 - 4.0);
    let m = m_ideal.round() as i32;
    let mut s = [0usize; 3];
    for (i, k) in s.iter_mut().enumerate() {
        let boy = if (i as i32) < m { wl } else { wu };
        *k = ((boy.max(1) - 1) / 2) as usize;
    }
    s
}

fn kutu_yatay(kaynak: &[u8], hedef: &mut [u8], w: usize, h: usize, kanal: usize, r: usize) {
    if r == 0 {
        hedef.copy_from_slice(kaynak);
        return;
    }
    let bolen = (2 * r + 1) as u32;
    for y in 0..h {
        let satir = y * w * kanal;
        for k in 0..kanal {
            let al = |x: isize| -> u32 { kaynak[satir + (x.clamp(0, w as isize - 1) as usize) * kanal + k] as u32 };
            let mut toplam: u32 = 0;
            for x in -(r as isize)..=(r as isize) {
                toplam += al(x);
            }
            for x in 0..w {
                hedef[satir + x * kanal + k] = ((toplam + bolen / 2) / bolen) as u8;
                toplam += al(x as isize + r as isize + 1);
                toplam -= al(x as isize - r as isize);
            }
        }
    }
}

fn kutu_dikey(kaynak: &[u8], hedef: &mut [u8], w: usize, h: usize, kanal: usize, r: usize) {
    if r == 0 {
        hedef.copy_from_slice(kaynak);
        return;
    }
    let bolen = (2 * r + 1) as u32;
    for x in 0..w {
        for k in 0..kanal {
            let al = |y: isize| -> u32 { kaynak[(y.clamp(0, h as isize - 1) as usize) * w * kanal + x * kanal + k] as u32 };
            let mut toplam: u32 = 0;
            for y in -(r as isize)..=(r as isize) {
                toplam += al(y);
            }
            for y in 0..h {
                hedef[y * w * kanal + x * kanal + k] = ((toplam + bolen / 2) / bolen) as u8;
                toplam += al(y as isize + r as isize + 1);
                toplam -= al(y as isize - r as isize);
            }
        }
    }
}

/// Alfa kanalını `yaricap` piksellik daireyle genişletir (CIMorphologyMaximum). Yumuşak kenarlı sonuç.
/// Uzaklık dönüşümüyle (iki geçişli 3-4 pah): kenar dairesele çok yakın çıkar.
pub fn alfa_genislet(alfa: &[u8], w: usize, h: usize, yaricap: f32) -> Vec<u8> {
    const BUYUK: u32 = u32::MAX / 4;
    let mut uz = vec![BUYUK; w * h];
    for i in 0..w * h {
        if alfa[i] >= 128 {
            uz[i] = 0;
        }
    }
    // 3-4 pah dönüşümü (birim 3 = 1 piksel).
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut v = uz[i];
            if x > 0 {
                v = v.min(uz[i - 1] + 3);
            }
            if y > 0 {
                v = v.min(uz[i - w] + 3);
                if x > 0 {
                    v = v.min(uz[i - w - 1] + 4);
                }
                if x + 1 < w {
                    v = v.min(uz[i - w + 1] + 4);
                }
            }
            uz[i] = v;
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            let mut v = uz[i];
            if x + 1 < w {
                v = v.min(uz[i + 1] + 3);
            }
            if y + 1 < h {
                v = v.min(uz[i + w] + 3);
                if x + 1 < w {
                    v = v.min(uz[i + w + 1] + 4);
                }
                if x > 0 {
                    v = v.min(uz[i + w - 1] + 4);
                }
            }
            uz[i] = v;
        }
    }
    let mut cikti = vec![0u8; w * h];
    for i in 0..w * h {
        let mesafe = uz[i] as f32 / 3.0;
        let a = (yaricap + 0.5 - mesafe).clamp(0.0, 1.0);
        cikti[i] = (a * 255.0).round() as u8;
        if alfa[i] > cikti[i] {
            cikti[i] = alfa[i];
        }
    }
    cikti
}

/// Resmin alfa kanalı (satırlar yukarıdan).
pub fn alfa_kanali(r: &Resim) -> Vec<u8> {
    r.pixels().iter().map(|p| p.alpha()).collect()
}

/// Alfa maskesinden düz renkli resim (gölge, çıkartma kenarı için).
pub fn alfadan_renkli(alfa: &[u8], w: u32, h: u32, renk: u32, opaklik: f32) -> Resim {
    let (r, g, b) = (((renk >> 16) & 0xFF) as u32, ((renk >> 8) & 0xFF) as u32, (renk & 0xFF) as u32);
    let mut v = Vec::with_capacity(alfa.len() * 4);
    for &a0 in alfa {
        let a = ((a0 as f32) * opaklik).round().clamp(0.0, 255.0) as u32;
        v.extend_from_slice(&[
            ((r * a + 127) / 255) as u8,
            ((g * a + 127) / 255) as u8,
            ((b * a + 127) / 255) as u8,
            a as u8,
        ]);
    }
    Pixmap::from_vec(v, IntSize::from_wh(w.max(1), h.max(1)).unwrap()).unwrap()
}

/// Tek bir pikselin düz rengi (r, g, b, a) 0...255.
pub fn piksel(r: &Resim, x: u32, y: u32) -> (u8, u8, u8, u8) {
    match r.pixel(x, y) {
        Some(p) => {
            let c = p.demultiply();
            (c.red(), c.green(), c.blue(), c.alpha())
        }
        None => (0, 0, 0, 0),
    }
}

pub fn premul(r: u8, g: u8, b: u8, a: u8) -> PremultipliedColorU8 {
    let f = |c: u8| ((c as u32 * a as u32 + 127) / 255) as u8;
    PremultipliedColorU8::from_rgba(f(r), f(g), f(b), a).unwrap()
}
