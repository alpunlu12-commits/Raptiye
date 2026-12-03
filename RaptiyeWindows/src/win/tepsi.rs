//! Görev çubuğunun sağındaki simge ve menüsü (Mac'teki menü çubuğu simgesinin karşılığı); menü yardımcıları.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::model::{MantarDokusu, MantarTonu, PanoTuru};
use crate::pano::{MenuOgesi, V};
use crate::takvim::TakvimSehri;

use super::{ana, genis, isle, pano, pano_oku, sistem};

fn simge(boy: i32) -> HICON {
    unsafe {
        LoadImageW(super::ornek(), PCWSTR(1 as *const u16), IMAGE_ICON, boy, boy, LR_DEFAULTCOLOR)
            .map(|h| HICON(h.0))
            .unwrap_or_else(|_| sistem::cizilmis_simge(boy))
    }
}

fn veri() -> NOTIFYICONDATAW {
    let mut n = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: ana(),
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: super::WM_TEPSI,
        ..Default::default()
    };
    let ipucu = genis("Raptiye");
    for (i, c) in ipucu.iter().take(127).enumerate() {
        n.szTip[i] = *c;
    }
    n
}

pub(crate) fn ekle() {
    unsafe {
        let mut n = veri();
        n.hIcon = simge(GetSystemMetrics(SM_CXSMICON));
        let _ = Shell_NotifyIconW(NIM_DELETE, &n);
        if !Shell_NotifyIconW(NIM_ADD, &n).as_bool() {
            sistem::gunluk("Tepsi simgesi eklenemedi.");
        }
    }
}

pub(crate) fn kaldir() {
    unsafe {
        let n = veri();
        let _ = Shell_NotifyIconW(NIM_DELETE, &n);
    }
}

/// Menü öğelerinden Win32 menüsü.
unsafe fn menu_yap(ogeler: &[MenuOgesi]) -> HMENU {
    let m = CreatePopupMenu().unwrap_or_default();
    for o in ogeler {
        if o.ayirac {
            let _ = AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null());
            continue;
        }
        let ad = genis(&o.baslik.replace('&', "&&"));
        if !o.alt.is_empty() {
            let alt = menu_yap(&o.alt);
            let _ = AppendMenuW(m, MF_POPUP | MF_STRING, alt.0 as usize, PCWSTR(ad.as_ptr()));
            continue;
        }
        let mut bayrak = MF_STRING;
        if o.isaretli {
            bayrak |= MF_CHECKED;
        }
        if !o.etkin {
            bayrak |= MF_GRAYED;
        }
        let _ = AppendMenuW(m, bayrak, o.komut as usize, PCWSTR(ad.as_ptr()));
    }
    m
}

/// Menüyü gösterir, seçilen komutu döndürür (0: hiçbiri). `nokta` pano uzayında; yoksa farenin yeri.
pub(crate) fn menu_goster(ogeler: &[MenuOgesi], nokta: Option<V>) -> u32 {
    unsafe {
        let m = menu_yap(ogeler);
        let p = match nokta {
            Some(v) => POINT { x: v.x.round() as i32, y: (-v.y).round() as i32 },
            None => {
                let mut p = POINT::default();
                let _ = GetCursorPos(&mut p);
                p
            }
        };
        // Bilinen kural: menü kendiliğinden kapanabilsin diye sahibi öne alınır, sonra boş ileti gönderilir.
        let _ = SetForegroundWindow(ana());
        let secim = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, p.x, p.y, 0, ana(), None);
        let _ = PostMessageW(ana(), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(m);
        secim.0 as u32
    }
}

// MARK: - Tepsi menüsü

const K_PANO: u32 = 1;
const K_YENI_NOT: u32 = 2;
const K_TAKVIM: u32 = 3;
const K_HEPSINI_KALDIR: u32 = 4;
const K_ORNEK: u32 = 5;
const K_ORNEK_KALDIR: u32 = 6;
const K_YAPRAK: u32 = 7;
const K_KLASOR: u32 = 8;
const K_CIK: u32 = 9;
const K_TUR: u32 = 20; // +0, +1
const K_TON: u32 = 30; // +0..2
const K_DOKU: u32 = 40; // +0, +1
const K_CERCEVE: u32 = 50;
const K_RAF: u32 = 51;
const K_DONUSUM: u32 = 52;
const K_SES: u32 = 53;
const K_MASAUSTU: u32 = 54;
const K_BASLAT: u32 = 55;
const K_ACILISTA: u32 = 56;
const K_DUVAR: u32 = 57;
const K_SEHIR: u32 = 100; // +i

fn oge(baslik: &str, komut: u32, isaretli: bool) -> MenuOgesi {
    MenuOgesi { baslik: baslik.into(), komut, isaretli, etkin: true, ..Default::default() }
}
fn ayirac() -> MenuOgesi {
    MenuOgesi { ayirac: true, ..Default::default() }
}
fn alt(baslik: &str, ogeler: Vec<MenuOgesi>) -> MenuOgesi {
    MenuOgesi { baslik: baslik.into(), etkin: true, alt: ogeler, ..Default::default() }
}

pub(crate) fn tepsi_menusu() {
    let Some((acik, a, kart_sayisi)) = pano_oku(|p| (p.acik, p.depo.ayarlar.clone(), p.kartlar.len())) else { return };
    let mantar = a.tur == PanoTuru::Mantar;
    let mut ayarlar = vec![
        alt(
            "Pano Türü",
            vec![
                oge(PanoTuru::Mantar.ad(), K_TUR, mantar),
                oge(PanoTuru::Buzdolabi.ad(), K_TUR + 1, !mantar),
            ],
        ),
        alt(
            "Renk",
            MantarTonu::HEPSI.iter().enumerate().map(|(i, t)| oge(a.tur.ton_adi(*t), K_TON + i as u32, a.ton == *t)).collect(),
        ),
    ];
    if mantar {
        ayarlar.push(alt(
            "Doku",
            vec![
                oge(MantarDokusu::Ince.ad(), K_DOKU, a.doku == MantarDokusu::Ince),
                oge(MantarDokusu::Iri.ad(), K_DOKU + 1, a.doku == MantarDokusu::Iri),
            ],
        ));
    }
    ayarlar.push(oge(if mantar { "Ahşap çerçeve" } else { "Kapı kenarı ve kulp" }, K_CERCEVE, a.cerceve));
    ayarlar.push(oge("Sağ altta malzeme kutusu", K_RAF, a.malzeme_kutusu));
    ayarlar.push(oge("Açılırken masaüstü panoya dönüşsün", K_DONUSUM, a.donusum));
    ayarlar.push(oge(&format!("{} sesi", a.tur.tutucu()), K_SES, a.ses));
    ayarlar.push(oge("Masaüstünden sürüklenenleri de iğnele", K_MASAUSTU, a.masaustune_ignele));
    let sehirler: Vec<MenuOgesi> = TakvimSehri::HEPSI
        .iter()
        .enumerate()
        .map(|(i, s)| oge(s.ad(), K_SEHIR + i as u32, a.takvim_sehri == s.kod()))
        .collect();
    ayarlar.push(alt("Takvimde güneş saatleri", sehirler));
    ayarlar.push(ayirac());
    ayarlar.push(oge("Windows açılınca Raptiye'yi başlat", K_BASLAT, sistem::baslangicta_mi()));
    ayarlar.push(oge("Raptiye açılınca panoyu göster", K_ACILISTA, a.acilista_goster));
    ayarlar.push(oge("Mantarı duvar kağıdı olarak uygula (uyumluluk)", K_DUVAR, a.duvar_kagidi_yontemi));

    let mut ogeler = vec![
        oge(if acik { "Panoyu Kapat" } else { "Panoyu Göster" }, K_PANO, false),
        ayirac(),
        oge("Yeni Not", K_YENI_NOT, false),
        oge("Takvim As", K_TAKVIM, false),
    ];
    if kart_sayisi > 0 {
        ogeler.push(oge("Bütün Kartları Kaldır…", K_HEPSINI_KALDIR, false));
    }
    ogeler.push(ayirac());
    ogeler.push(alt("Ayarlar", ayarlar));
    ogeler.push(alt(
        "Çekim",
        vec![oge("Örnek Pano Kur", K_ORNEK, false), oge("Örnek Kartları Kaldır", K_ORNEK_KALDIR, false), oge("Takvim Yaprağını Kopar", K_YAPRAK, false)],
    ));
    ogeler.push(oge("Raptiye Klasörünü Aç", K_KLASOR, false));
    ogeler.push(ayirac());
    ogeler.push(oge("Çıkış", K_CIK, false));

    let secim = menu_goster(&ogeler, None);
    komut(secim);
}

fn ayarla(f: impl FnOnce(&mut crate::model::Ayarlar), arka_plan: bool, tutucular: bool) {
    pano(|p| {
        f(&mut p.depo.ayarlar);
        p.ayarlar_degisti(arka_plan, tutucular);
    });
}

fn komut(k: u32) {
    match k {
        0 => {}
        K_PANO => {
            pano(|p| if p.acik { p.gizle(true) } else { p.goster(true) });
        }
        K_YENI_NOT => {
            pano(|p| p.yeni_not(None, crate::model::Malzeme::Not));
        }
        K_TAKVIM => {
            pano(|p| p.takvim_ekle(None));
        }
        K_HEPSINI_KALDIR => {
            let n = pano_oku(|p| p.kartlar.len()).unwrap_or(0);
            if sistem::sor(
                "Bütün kartlar kaldırılsın mı?",
                &format!("Panodaki {n} kart sökülecek. Dosyalarına dokunulmaz, yalnızca panodan kalkarlar."),
                "Kaldır",
                "Vazgeç",
            ) {
                pano(|p| p.hepsini_kaldir(false));
            }
        }
        K_ORNEK => {
            pano(|p| p.ornek_pano_kur());
        }
        K_ORNEK_KALDIR => {
            pano(|p| p.hepsini_kaldir(true));
        }
        K_YAPRAK => {
            pano(|p| p.takvim_yaprak_kopar());
        }
        K_KLASOR => sistem::ac(&crate::model::veri_klasoru().to_string_lossy()),
        K_CIK => {
            super::cik();
            return;
        }
        x if x == K_TUR || x == K_TUR + 1 => {
            let tur = if x == K_TUR { PanoTuru::Mantar } else { PanoTuru::Buzdolabi };
            ayarla(|a| a.tur = tur, true, true);
        }
        x if (K_TON..K_TON + 3).contains(&x) => ayarla(|a| a.ton = MantarTonu::HEPSI[(x - K_TON) as usize], true, false),
        x if x == K_DOKU || x == K_DOKU + 1 => {
            let d = if x == K_DOKU { MantarDokusu::Ince } else { MantarDokusu::Iri };
            ayarla(|a| a.doku = d, true, false);
        }
        K_CERCEVE => ayarla(|a| a.cerceve = !a.cerceve, true, false),
        K_RAF => ayarla(|a| a.malzeme_kutusu = !a.malzeme_kutusu, false, false),
        K_DONUSUM => ayarla(|a| a.donusum = !a.donusum, false, false),
        K_SES => ayarla(|a| a.ses = !a.ses, false, false),
        K_MASAUSTU => ayarla(|a| a.masaustune_ignele = !a.masaustune_ignele, false, false),
        K_ACILISTA => ayarla(|a| a.acilista_goster = !a.acilista_goster, false, false),
        K_DUVAR => {
            ayarla(|a| a.duvar_kagidi_yontemi = !a.duvar_kagidi_yontemi, false, false);
            if pano_oku(|p| p.acik).unwrap_or(false) {
                super::mantar::gizle(false);
                super::mantar::goster(false);
            }
        }
        K_BASLAT => sistem::baslangicta(!sistem::baslangicta_mi()),
        x if x >= K_SEHIR && ((x - K_SEHIR) as usize) < TakvimSehri::HEPSI.len() => {
            let s = TakvimSehri::HEPSI[(x - K_SEHIR) as usize];
            pano(|p| {
                p.depo.ayarlar.takvim_sehri = s.kod().to_string();
                p.depo.kirli = true;
                let takvimler: Vec<usize> =
                    (0..p.kartlar.len()).filter(|&i| p.kartlar[i].oge.tur == crate::model::Tur::Takvim).collect();
                for i in takvimler {
                    p.kart_cizimini_yenile(i);
                }
            });
        }
        _ => {}
    }
    isle();
    let _ = HWND::default();
    let _ = w!("");
}
