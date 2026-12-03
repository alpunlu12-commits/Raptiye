//! Yazı: cosmic-text ile dizgi (satır kaydırma, hizalama, eksik harflerde yedek font, emoji), glif
//! çizgileri vektör olarak çizilir (her ölçekte ve açıda keskin). Renkli emoji resim olarak çizilir.
//!
//! Mac'teki font adları (Noteworthy-Bold, Copperplate-Bold, Bodoni...) exe'ye gömülü açık lisanslı
//! fontlara eşlenir; böylece Windows'ta ve Mac'teki önizlemelerde aynı görünür.

use std::cell::RefCell;

use cosmic_text::{
    fontdb, Align, Attrs, Buffer, CacheKey, CacheKeyFlags, Command, Family, FontSystem, Metrics, Shaping, Style, SwashCache,
    SwashContent, Weight, Wrap,
};
use tiny_skia::Color;

use super::baglam::{Baglam, Yol};
use super::resim;
use super::temel::*;

const FONTLAR: &[&[u8]] = &[
    include_bytes!("../../fontlar/Kalam-Bold.ttf"),
    include_bytes!("../../fontlar/Kalam-Regular.ttf"),
    include_bytes!("../../fontlar/AbrilFatface-Regular.ttf"),
    include_bytes!("../../fontlar/CrimsonText-Regular.ttf"),
    include_bytes!("../../fontlar/CrimsonText-Bold.ttf"),
    include_bytes!("../../fontlar/CrimsonText-Italic.ttf"),
    include_bytes!("../../fontlar/MarcellusSC-Regular.ttf"),
    include_bytes!("../../fontlar/GreatVibes-Regular.ttf"),
    include_bytes!("../../fontlar/Barlow-Medium.ttf"),
    include_bytes!("../../fontlar/Barlow-Bold.ttf"),
    include_bytes!("../../fontlar/Barlow-Black.ttf"),
    include_bytes!("../../fontlar/BarlowCondensed-Bold.ttf"),
];

/// Emoji ve semboller için sistem fontları (yoksa atlanır).
fn sistem_font_yollari() -> Vec<std::path::PathBuf> {
    let mut v = Vec::new();
    #[cfg(windows)]
    {
        let kok = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        for f in ["seguiemj.ttf", "seguisym.ttf", "segoeui.ttf", "consola.ttf"] {
            v.push(std::path::Path::new(&kok).join("Fonts").join(f));
        }
    }
    #[cfg(target_os = "macos")]
    {
        for f in [
            "/System/Library/Fonts/Apple Color Emoji.ttc",
            "/System/Library/Fonts/Apple Symbols.ttf",
            "/System/Library/Fonts/Supplemental/Zapf Dingbats.ttf",
            "/System/Library/Fonts/Menlo.ttc",
        ] {
            v.push(f.into());
        }
    }
    v
}

struct Motor {
    fs: FontSystem,
    onbellek: SwashCache,
}

thread_local! {
    static MOTOR: RefCell<Option<Motor>> = const { RefCell::new(None) };
}

fn motorla<R>(f: impl FnOnce(&mut Motor) -> R) -> R {
    MOTOR.with(|m| {
        let mut m = m.borrow_mut();
        if m.is_none() {
            let mut db = fontdb::Database::new();
            for veri in FONTLAR {
                db.load_font_data(veri.to_vec());
            }
            for yol in sistem_font_yollari() {
                if yol.exists() {
                    let _ = db.load_font_file(&yol);
                }
            }
            db.set_sans_serif_family("Barlow");
            db.set_serif_family("Crimson Text");
            let fs = FontSystem::new_with_locale_and_db("tr-TR".into(), db);
            *m = Some(Motor { fs, onbellek: SwashCache::new() });
        }
        f(m.as_mut().unwrap())
    })
}

// MARK: - Font

/// NSFont karşılığı: aile, ağırlık, eğiklik, punto. `sahte_kalin`: glif çizgisine eklenen kalınlık (em oranı).
#[derive(Clone, Debug, PartialEq)]
pub struct Font {
    pub aile: &'static str,
    pub agirlik: u16,
    pub italik: bool,
    pub boy: f32,
    pub sahte_kalin: f32,
}

/// NSFont.Weight karşılığı.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Agirlik {
    Ince,
    Normal,
    Orta,
    Yari,
    Kalin,
    Agir,
    Siyah,
}

/// Mac'teki font adı → gömülü font. Bilinmeyen adlar sistem fontuna (Barlow) düşer.
pub fn font(ad: &str, boy: f32) -> Font {
    let f = |aile: &'static str, agirlik: u16, italik: bool, sahte: f32| Font { aile, agirlik, italik, boy, sahte_kalin: sahte };
    match ad {
        "Noteworthy-Bold" | "MarkerFelt-Wide" | "ChalkboardSE-Bold" => f("Kalam", 700, false, 0.0),
        "Noteworthy-Light" | "Noteworthy" | "MarkerFelt-Thin" | "ChalkboardSE-Regular" => f("Kalam", 400, false, 0.0),
        "Copperplate-Bold" => f("Marcellus SC", 400, false, 0.035),
        "Copperplate" | "Copperplate-Light" => f("Marcellus SC", 400, false, 0.0),
        "BodoniSvtyTwoITCTT-Bold" | "BodoniSvtyTwoOSITCTT-Bold" => {
            if boy >= 36.0 {
                f("Abril Fatface", 400, false, 0.0)
            } else {
                f("Crimson Text", 700, false, 0.0)
            }
        }
        "BodoniSvtyTwoITCTT-Book" | "BodoniSvtyTwoOSITCTT-Book" | "Didot" | "Georgia" | "TimesNewRomanPSMT" => {
            f("Crimson Text", 400, false, 0.0)
        }
        "BodoniSvtyTwoITCTT-BookIta" | "Didot-Italic" | "Georgia-Italic" => f("Crimson Text", 400, true, 0.0),
        "Didot-Bold" | "Georgia-Bold" | "TimesNewRomanPS-BoldMT" => f("Crimson Text", 700, false, 0.0),
        "SnellRoundhand-Black" | "SnellRoundhand-Bold" | "SnellRoundhand" | "Zapfino" => f("Great Vibes", 400, false, 0.0),
        "HelveticaNeue-Bold" | "Helvetica-Bold" | "Arial-BoldMT" | "AvenirNext-Bold" => f("Barlow", 700, false, 0.0),
        "HelveticaNeue-CondensedBold" | "AvenirNextCondensed-Bold" => f("Barlow Condensed", 700, false, 0.0),
        "HelveticaNeue-CondensedBlack" | "AvenirNextCondensed-Heavy" | "Impact" => f("Barlow Condensed", 700, false, 0.03),
        "HelveticaNeue-Black" | "AvenirNext-Heavy" => f("Barlow", 900, false, 0.0),
        _ => f("Barlow", 500, false, 0.0),
    }
}

/// NSFont.systemFont(ofSize:weight:)
pub fn sistem_fontu(boy: f32, agirlik: Agirlik) -> Font {
    let (a, s) = match agirlik {
        Agirlik::Ince | Agirlik::Normal | Agirlik::Orta => (500, 0.0),
        Agirlik::Yari => (500, 0.02),
        Agirlik::Kalin => (700, 0.0),
        Agirlik::Agir => (900, 0.0),
        Agirlik::Siyah => (900, 0.02),
    };
    Font { aile: "Barlow", agirlik: a, italik: false, boy, sahte_kalin: s }
}

/// NSFont.systemFont(ofSize:weight:width: .condensed)
pub fn dar_sistem_fontu(boy: f32, agirlik: Agirlik) -> Font {
    let s = if matches!(agirlik, Agirlik::Agir | Agirlik::Siyah) { 0.03 } else { 0.0 };
    Font { aile: "Barlow Condensed", agirlik: 700, italik: false, boy, sahte_kalin: s }
}

#[derive(Clone, Copy, Debug)]
pub struct FontOlculeri {
    pub ascender: f32,
    /// NSFont gibi negatif.
    pub descender: f32,
    pub leading: f32,
    pub cap_height: f32,
    pub x_height: f32,
}

impl Font {
    pub fn boyunda(&self, boy: f32) -> Font {
        Font { boy, ..self.clone() }
    }
    pub fn point_size(&self) -> f32 {
        self.boy
    }
    fn attrs(&self) -> Attrs<'static> {
        Attrs::new()
            .family(Family::Name(self.aile))
            .weight(Weight(self.agirlik))
            .style(if self.italik { Style::Italic } else { Style::Normal })
            .stretch(self.genislik())
    }
    fn genislik(&self) -> cosmic_text::Stretch {
        if self.aile == "Barlow Condensed" {
            cosmic_text::Stretch::Condensed
        } else {
            cosmic_text::Stretch::Normal
        }
    }
    pub fn olculer(&self) -> FontOlculeri {
        let boy = self.boy;
        let attrs = self.attrs();
        motorla(|m| {
            let _ = attrs;
            let sorgu = fontdb::Query {
                families: &[fontdb::Family::Name(self.aile)],
                weight: fontdb::Weight(self.agirlik),
                stretch: self.genislik(),
                style: if self.italik { fontdb::Style::Italic } else { fontdb::Style::Normal },
            };
            let id = m.fs.db().query(&sorgu);
            let font = id.and_then(|id| m.fs.get_font(id));
            match font {
                Some(f) => {
                    let o = f.as_swash().metrics(&[]);
                    let s = boy / o.units_per_em.max(1) as f32;
                    FontOlculeri {
                        ascender: o.ascent * s,
                        descender: -o.descent * s,
                        leading: o.leading * s,
                        cap_height: o.cap_height * s,
                        x_height: o.x_height * s,
                    }
                }
                None => FontOlculeri {
                    ascender: boy * 0.8,
                    descender: -boy * 0.2,
                    leading: 0.0,
                    cap_height: boy * 0.7,
                    x_height: boy * 0.5,
                },
            }
        })
    }
    pub fn ascender(&self) -> f32 {
        self.olculer().ascender
    }
    pub fn descender(&self) -> f32 {
        self.olculer().descender
    }
    pub fn leading(&self) -> f32 {
        self.olculer().leading
    }
    /// Doğal satır yüksekliği (ascender − descender + leading).
    pub fn satir_yuksekligi(&self) -> f32 {
        let o = self.olculer();
        o.ascender - o.descender + o.leading
    }
}

// MARK: - Dizgi

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hizalama {
    Sol,
    Orta,
    Sag,
}

struct Glif {
    font_id: fontdb::ID,
    glif: u16,
    boy: f32,
    x: f32,
    y: f32,
    /// İlerleme genişliği.
    w: f32,
    /// Metindeki bayt aralığı.
    bas: usize,
    son: usize,
    renkli: bool,
    bayrak: CacheKeyFlags,
}

struct Satir {
    /// Metindeki (\n ile ayrılmış) satırın sırası.
    mantiksal: usize,
    /// O mantıksal satırın metindeki başlangıcı (bayt).
    mantiksal_bas: usize,
    /// Satırın üstü (yukarıdan aşağı ölçülen).
    ust: f32,
    yukseklik: f32,
    taban: f32,
    genislik: f32,
    glifler: Vec<Glif>,
}

struct Duzen {
    satirlar: Vec<Satir>,
    yukseklik: f32,
    genislik: f32,
}

#[cfg(windows)]
const EMOJI_AILESI: &str = "Segoe UI Emoji";
#[cfg(target_os = "macos")]
const EMOJI_AILESI: &str = "Apple Color Emoji";
#[cfg(not(any(windows, target_os = "macos")))]
const EMOJI_AILESI: &str = "Noto Color Emoji";

/// Karakter emoji olarak (renkli) çizilmeli mi?
fn emoji_mi(c: char, sonraki: Option<char>) -> bool {
    let u = c as u32;
    if (0x1F000..=0x1FAFF).contains(&u) {
        return true;
    }
    if sonraki == Some('\u{FE0F}') && (0x2000..=0x2BFF).contains(&u) {
        return true;
    }
    matches!(c, '☕' | '⚡' | '⛄' | '⛅' | '⌚' | '⌛' | '⏰' | '⏳' | '✅' | '❌' | '❓' | '❗' | '⭐' | '⚽' | '⚾' | '✨' | '⛔')
}

/// Metni emoji olan ve olmayan parçalara böler (ZWJ dizileri, ten rengi ve VS16 emojiyle birlikte kalır).
fn emoji_parcalari(metin: &str) -> Vec<(&str, bool)> {
    let karakterler: Vec<(usize, char)> = metin.char_indices().collect();
    let mut parcalar: Vec<(&str, bool)> = Vec::new();
    let mut bas = 0usize;
    let mut simdiki: Option<bool> = None;
    for (k, &(i, c)) in karakterler.iter().enumerate() {
        let sonraki = karakterler.get(k + 1).map(|x| x.1);
        let u = c as u32;
        let ek = c == '\u{FE0F}' || c == '\u{200D}' || (0x1F3FB..=0x1F3FF).contains(&u) || (0xE0020..=0xE007F).contains(&u);
        let e = if ek { simdiki.unwrap_or(false) } else { emoji_mi(c, sonraki) || (simdiki == Some(true) && k > 0 && karakterler[k - 1].1 == '\u{200D}') };
        match simdiki {
            Some(s) if s == e => {}
            Some(s) => {
                parcalar.push((&metin[bas..i], s));
                bas = i;
                simdiki = Some(e);
            }
            None => simdiki = Some(e),
        }
    }
    if let Some(s) = simdiki {
        parcalar.push((&metin[bas..], s));
    }
    parcalar
}

/// Satır yüksekliği: `satir` verilirse o (çizgili kağıt), yoksa doğal yüksekliğin 0.9'u (NSParagraphStyle.lineHeightMultiple).
fn satir_boyu(f: &Font, satir: Option<f32>) -> f32 {
    satir.unwrap_or_else(|| (f.satir_yuksekligi() * 0.9).max(1.0))
}

fn duzenle(metin: &str, f: &Font, genislik: Option<f32>, satir: Option<f32>, hiza: Hizalama) -> Duzen {
    let satir_h = satir_boyu(f, satir);
    let attrs = f.attrs();
    let metin = if metin.is_empty() { " " } else { metin };
    motorla(|m| {
        let mut tampon = Buffer::new(&mut m.fs, Metrics::new(f.boy, satir_h));
        tampon.set_wrap(&mut m.fs, if genislik.is_some() { Wrap::WordOrGlyph } else { Wrap::None });
        tampon.set_size(&mut m.fs, genislik.map(|g| g.max(1.0)), None);
        // Emojiler renkli emoji fontundan gelsin (yoksa sembol fontundaki soluk siyah-beyaz hali seçilebiliyor).
        let parcalar = emoji_parcalari(metin);
        if parcalar.iter().any(|(_, e)| *e) {
            // Ağırlık tam eşleşmezse cosmic-text emoji fontunu varsayılan saymıyor: emoji fontu normal ağırlıkta.
            let emoji_attrs = attrs.clone().family(Family::Name(EMOJI_AILESI)).weight(Weight::NORMAL).style(Style::Normal);
            let spans: Vec<(&str, Attrs)> =
                parcalar.iter().map(|(p, e)| (*p, if *e { emoji_attrs.clone() } else { attrs.clone() })).collect();
            tampon.set_rich_text(&mut m.fs, spans, attrs.clone(), Shaping::Advanced);
        } else {
            tampon.set_text(&mut m.fs, metin, attrs.clone(), Shaping::Advanced);
        }
        let al = match hiza {
            Hizalama::Sol => Align::Left,
            Hizalama::Orta => Align::Center,
            Hizalama::Sag => Align::Right,
        };
        for satir in tampon.lines.iter_mut() {
            satir.set_align(Some(al));
        }
        tampon.shape_until_scroll(&mut m.fs, false);
        let mut satirlar = Vec::new();
        let mut toplam: f32 = 0.0;
        let mut en_genis: f32 = 0.0;
        let mut baslar = vec![0usize];
        for (i, ch) in metin.char_indices() {
            if ch == '\n' {
                baslar.push(i + 1);
            }
        }
        for run in tampon.layout_runs() {
            let kayma = baslar.get(run.line_i).copied().unwrap_or(0);
            let mut glifler = Vec::new();
            for g in run.glyphs.iter() {
                let renkli = m
                    .fs
                    .db()
                    .face(g.font_id)
                    .map(|yuz| yuz.families.iter().any(|(ad, _)| ad.contains("Emoji")))
                    .unwrap_or(false);
                glifler.push(Glif {
                    font_id: g.font_id,
                    glif: g.glyph_id,
                    boy: g.font_size,
                    x: g.x + g.font_size * g.x_offset,
                    y: -g.font_size * g.y_offset,
                    w: g.w,
                    bas: g.start + kayma,
                    son: g.end + kayma,
                    renkli,
                    bayrak: g.cache_key_flags,
                });
            }
            toplam = toplam.max(run.line_top + run.line_height);
            en_genis = en_genis.max(run.line_w);
            satirlar.push(Satir {
                mantiksal: run.line_i,
                mantiksal_bas: kayma,
                ust: run.line_top,
                yukseklik: run.line_height,
                taban: run.line_y,
                genislik: run.line_w,
                glifler,
            });
        }
        Duzen { satirlar, yukseklik: toplam, genislik: en_genis }
    })
}

/// NSAttributedString.boundingRect(with: (genislik, ∞)): kullanılan genişlik ve yükseklik.
pub fn yazi_olcusu(metin: &str, f: &Font, genislik: f32, satir: Option<f32>) -> Boyut {
    let d = duzenle(metin, f, Some(genislik), satir, Hizalama::Sol);
    b(d.genislik, d.yukseklik)
}

/// Tek satırın genişliği (NSString.size(withAttributes:).width).
pub fn tek_satir_genisligi(metin: &str, f: &Font) -> f32 {
    duzenle(metin, f, None, None, Hizalama::Sol).genislik
}

/// MantarCizici.sigan: metnin `alan`a sığdığı en büyük punto (`en_buyuk` ile `en_kucuk` arasında, 1'er azalarak).
pub fn sigan(metin: &str, font_adi: &str, alan: Boyut, en_buyuk: f32, en_kucuk: f32) -> Font {
    let mut boy = en_buyuk;
    while boy > en_kucuk {
        let f = font(font_adi, boy);
        if yazi_olcusu(metin, &f, alan.w, None).h <= alan.h {
            return f;
        }
        boy -= 1.0;
    }
    font(font_adi, en_kucuk)
}

/// Yazının çizim seçenekleri (MantarCizici.yaz'ın parametreleri).
#[derive(Clone, Debug)]
pub struct YaziStili {
    pub font: Font,
    pub renk: u32,
    pub alfa: f32,
    pub hizalama: Hizalama,
    pub dikey_ortala: bool,
    pub satir: Option<f32>,
    pub ustu_cizili: bool,
}

impl YaziStili {
    pub fn new(font: Font, renk: u32, hizalama: Hizalama) -> Self {
        YaziStili { font, renk, alfa: 0.92, hizalama, dikey_ortala: false, satir: None, ustu_cizili: false }
    }
}

/// MantarCizici.yaz: metni `alan`ın içine yazar (üstten başlar; `dikey_ortala` ise ortalar). Sığmayan satırlar çizilmez.
#[allow(clippy::too_many_arguments)]
pub fn yaz(
    c: &mut Baglam,
    metin: &str,
    alan: Dikdortgen,
    font: &Font,
    renk_kodu: u32,
    alfa: f32,
    hizalama: Hizalama,
    dikey_ortala: bool,
    satir: Option<f32>,
    ustu_cizili: bool,
) {
    if metin.is_empty() {
        return;
    }
    let duzen = duzenle(metin, font, Some(alan.w), satir, hizalama);
    let mut hedef = alan;
    if dikey_ortala {
        let h = duzen.yukseklik.ceil();
        if h < alan.h {
            hedef = d(alan.x, alan.y + (alan.h - h) / 2.0, alan.w, h + 2.0);
        }
    }
    let renk_ = renk(renk_kodu, alfa);
    let ust = hedef.max_y();
    // NSString çizimi gibi: alana kısmen giren satır da çizilir, taşan kısmı kırpılır.
    let tasiyor = duzen.yukseklik > hedef.h + 0.5;
    if tasiyor {
        c.save_gstate();
        c.clip_to_rect(hedef);
    }
    for s in &duzen.satirlar {
        if s.ust >= hedef.h {
            break;
        }
        let taban = ust - s.taban;
        glifleri_ciz(c, &s.glifler, hedef.x, taban, font, renk_);
        if ustu_cizili && !s.glifler.is_empty() {
            let o = font.olculer();
            let y = taban + o.x_height * 0.5;
            let x0 = hedef.x + s.glifler.iter().map(|g| g.x).fold(f32::MAX, f32::min);
            let x1 = hedef.x + s.glifler.iter().map(|g| g.x + g.w).fold(f32::MIN, f32::max);
            let mut y_ = Yol::new();
            y_.add_rect(d(x0, y - font.boy * 0.03, x1 - x0, font.boy * 0.065));
            c.renkli_doldur(&y_, renk(renk_kodu, (alfa + 0.25).min(1.0)));
        }
    }
    if tasiyor {
        c.restore_gstate();
    }
}

/// Kolay kullanım: YaziStili ile.
pub fn yaz_stil(c: &mut Baglam, metin: &str, alan: Dikdortgen, s: &YaziStili) {
    yaz(c, metin, alan, &s.font, s.renk, s.alfa, s.hizalama, s.dikey_ortala, s.satir, s.ustu_cizili);
}

/// Tek satırı `(x, taban)` noktasına yazar (NSString.draw(at:) — buradaki nokta taban çizgisinin solu).
pub fn satir_yaz(c: &mut Baglam, metin: &str, x: f32, taban: f32, font: &Font, renk_kodu: u32, alfa: f32) {
    let duzen = duzenle(metin, font, None, None, Hizalama::Sol);
    if let Some(s) = duzen.satirlar.first() {
        glifleri_ciz(c, &s.glifler, x, taban, font, renk(renk_kodu, alfa));
    }
}

fn glif_yolu(m: &mut Motor, g: &Glif, x: f32, taban: f32, yol: &mut Yol) -> bool {
    let (anahtar, _, _) = CacheKey::new(g.font_id, g.glif, g.boy, (0.0, 0.0), g.bayrak);
    let Some(komutlar) = m.onbellek.get_outline_commands(&mut m.fs, anahtar) else { return false };
    let ox = x + g.x;
    let oy = taban - g.y;
    let p = |vx: f32, vy: f32| n(ox + vx, oy + vy);
    for k in komutlar {
        match *k {
            Command::MoveTo(a) => yol.move_to(p(a.x, a.y)),
            Command::LineTo(a) => yol.add_line_to(p(a.x, a.y)),
            Command::QuadTo(c1, a) => yol.add_quad_curve_to(p(a.x, a.y), p(c1.x, c1.y)),
            Command::CurveTo(c1, c2, a) => yol.add_curve_to(p(a.x, a.y), p(c1.x, c1.y), p(c2.x, c2.y)),
            Command::Close => yol.close_subpath(),
        }
    }
    true
}

fn glifleri_ciz(c: &mut Baglam, glifler: &[Glif], x: f32, taban: f32, font: &Font, renk_: Color) {
    let t = c.ctm();
    let olcek = (t.a * t.d - t.b * t.c).abs().sqrt().max(0.25);
    let mut yol = Yol::new();
    let mut resimler: Vec<(resim::Resim, Dikdortgen)> = Vec::new();
    motorla(|m| {
        for g in glifler {
            if g.renkli {
                // Renkli emoji: cihaz çözünürlüğünde resim.
                let (anahtar, _, _) = CacheKey::new(g.font_id, g.glif, g.boy * olcek, (0.0, 0.0), g.bayrak);
                if let Some(r) = m.onbellek.get_image_uncached(&mut m.fs, anahtar) {
                    let (w, h) = (r.placement.width, r.placement.height);
                    if w > 0 && h > 0 {
                        let res = match r.content {
                            SwashContent::Color => resim::rgba_den(w, h, &r.data),
                            SwashContent::Mask => {
                                let a: Vec<u8> = r.data.clone();
                                let rr = (renk_.red() * 255.0) as u32;
                                let gg = (renk_.green() * 255.0) as u32;
                                let bb = (renk_.blue() * 255.0) as u32;
                                Some(resim::alfadan_renkli(&a, w, h, rr << 16 | gg << 8 | bb, renk_.alpha()))
                            }
                            _ => None,
                        };
                        if let Some(res) = res {
                            let sol = x + g.x + r.placement.left as f32 / olcek;
                            let ust = taban - g.y + r.placement.top as f32 / olcek;
                            resimler.push((res, d(sol, ust - h as f32 / olcek, w as f32 / olcek, h as f32 / olcek)));
                        }
                    }
                }
                continue;
            }
            glif_yolu(m, g, x, taban, &mut yol);
        }
    });
    if !yol.bos_mu() {
        c.renkli_doldur(&yol, renk_);
        if font.sahte_kalin > 0.0 {
            c.save_gstate();
            c.set_stroke_color(renk_);
            c.set_line_width(font.boy * font.sahte_kalin);
            c.set_line_join(tiny_skia::LineJoin::Round);
            c.ciz(&yol);
            c.restore_gstate();
        }
    }
    for (r, alan) in resimler {
        c.save_gstate();
        c.set_alpha(renk_.alpha());
        c.draw_image(&r, alan);
        c.restore_gstate();
    }
}

/// CTLine ile metnin glif yolu (Miknatislar.metinYolu): taban çizgisi y = 0, x 0'dan başlar. Renkli emojiler atlanır.
pub fn metin_yolu(metin: &str, font: &Font) -> Yol {
    let duzen = duzenle(metin, font, None, None, Hizalama::Sol);
    let mut yol = Yol::new();
    if let Some(s) = duzen.satirlar.first() {
        motorla(|m| {
            for g in &s.glifler {
                if !g.renkli {
                    glif_yolu(m, g, 0.0, 0.0, &mut yol);
                }
            }
        });
    }
    yol
}

// MARK: - Düzenleme için: imleç yeri ve tıklanan harf

/// `indeks` (bayt) konumundaki imlecin yeri: alanın sol üstüne göre (x, üstten y, yükseklik), y aşağı doğru.
pub fn imlec_konumu(metin: &str, f: &Font, genislik: f32, satir: Option<f32>, hiza: Hizalama, indeks: usize) -> (f32, f32, f32) {
    let satir_h = satir_boyu(f, satir);
    if metin.is_empty() {
        let x = match hiza {
            Hizalama::Sol => 0.0,
            Hizalama::Orta => genislik / 2.0,
            Hizalama::Sag => genislik,
        };
        return (x, 0.0, satir_h);
    }
    let duzen = duzenle(metin, f, Some(genislik), satir, hiza);
    let indeks = indeks.min(metin.len());
    let no = metin[..indeks].matches('\n').count();
    let ayni = || duzen.satirlar.iter().filter(|s| s.mantiksal == no);
    for s in ayni() {
        for g in &s.glifler {
            if g.bas == indeks {
                return (g.x, s.ust, s.yukseklik);
            }
        }
    }
    let mut sag = None;
    for s in ayni() {
        for g in &s.glifler {
            if g.son == indeks {
                sag = Some((g.x + g.w, s.ust, s.yukseklik));
            }
        }
    }
    if let Some(r) = sag {
        return r;
    }
    if let Some(s) = ayni().next() {
        let x = match hiza {
            Hizalama::Sol => 0.0,
            Hizalama::Orta => genislik / 2.0,
            Hizalama::Sag => genislik,
        };
        return (x, s.ust, s.yukseklik);
    }
    (0.0, duzen.yukseklik, satir_h)
}

/// Alanın sol üstüne göre (x, üstten y) noktasına en yakın imleç indeksi (bayt).
pub fn indeks_bul(metin: &str, f: &Font, genislik: f32, satir: Option<f32>, hiza: Hizalama, x: f32, y: f32) -> usize {
    if metin.is_empty() {
        return 0;
    }
    let duzen = duzenle(metin, f, Some(genislik), satir, hiza);
    let mut secilen = duzen.satirlar.last();
    for s in &duzen.satirlar {
        if y < s.ust + s.yukseklik {
            secilen = Some(s);
            break;
        }
    }
    let Some(s) = secilen else { return metin.len() };
    if s.glifler.is_empty() {
        return s.mantiksal_bas.min(metin.len());
    }
    for g in &s.glifler {
        if x < g.x + g.w / 2.0 {
            return g.bas.min(metin.len());
        }
    }
    s.glifler.last().map(|g| g.son).unwrap_or(metin.len()).min(metin.len())
}
