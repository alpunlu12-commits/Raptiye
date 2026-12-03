//! Masaüstünün mantara dönüşmesi. Mantar, masaüstü simgelerinin ALTINDA ama duvar kağıdının üstünde durmalı:
//! bunun için Gezgin'in masaüstü katmanına (WorkerW / Progman) çocuk pencere olarak eklenir. Windows 11 24H2'den
//! itibaren yapı değişti (WorkerW, Progman'ın çocuğu); iki yapı da desteklenir. Bulunamazsa ya da ayarlardan
//! seçilirse mantar gerçek duvar kağıdı olarak uygulanır ve pano kapanınca eski duvar kağıdı geri konur.

use std::sync::Mutex;

use windows::core::{w, PCWSTR, PWSTR};
use windows::Win32::Foundation::{BOOL, COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL};
use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper, DWPOS_FILL};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::cizim::{self, b, Resim};
use crate::model::PanoTuru;

use super::{ana, pano_oku, sistem, uyg};

/// Bir ekranın mantar resmi (BGRA, opak) ve onu gösteren pencere.
pub(crate) struct MantarCizimi {
    w: i32,
    h: i32,
    dc: HDC,
    bmp: HBITMAP,
    eski: HGDIOBJ,
}

impl Drop for MantarCizimi {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.eski);
            let _ = DeleteObject(self.bmp);
            let _ = DeleteDC(self.dc);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kip {
    /// Windows 10 / 11 (23H2'ye kadar): simgelerin arkasındaki ayrı WorkerW penceresi.
    Eski { workerw: HWND },
    /// Windows 11 24H2+: Progman'ın çocukları; mantar SHELLDLL_DefView'un altına, WorkerW'nin üstüne.
    Yeni { progman: HWND, defview: HWND, workerw: HWND },
    /// Gerçek duvar kağıdı olarak.
    DuvarKagidi,
}

#[derive(Default)]
pub(crate) struct MantarKatmani {
    pencereler: Vec<(HWND, Box<MantarCizimi>)>,
    kip: Option<Kip>,
    gorunur: bool,
    /// Belirme animasyonu (katmanlı pencerelerde saydamlık 0 → 255).
    belirme: Option<f64>,
    /// Hangi ayarlarla çizildi (değişince yeniden çizilir).
    anahtar: String,
    uretiliyor: bool,
    hazir_resimler: Vec<Option<Resim>>,
    animasyonlu: bool,
}

static URETILEN: Mutex<Option<(String, Vec<Resim>)>> = Mutex::new(None);

fn ayar_anahtari() -> String {
    pano_oku(|p| {
        let a = &p.depo.ayarlar;
        let ekranlar: Vec<String> = p.ekranlar().iter().map(|e| format!("{:?}{}", e.cerceve, e.olcek)).collect();
        format!("{:?}|{:?}|{:?}|{}|{}", a.tur, a.ton, a.doku, a.cerceve, ekranlar.join(";"))
    })
    .unwrap_or_default()
}

/// Ekranların mantar resimlerini arka planda üretir.
fn uret() {
    let anahtar = ayar_anahtari();
    let Some((ekranlar, tur, ton, doku_iri, cerceve)) = pano_oku(|p| {
        let a = &p.depo.ayarlar;
        (p.ekranlar(), a.tur, a.ton.no(), a.doku == crate::model::MantarDokusu::Iri, a.cerceve)
    }) else {
        return;
    };
    let zaten = uyg(|u| {
        if u.mantar.uretiliyor {
            return true;
        }
        u.mantar.uretiliyor = true;
        false
    })
    .unwrap_or(true);
    if zaten {
        return;
    }
    let ana_h = ana().0 as isize;
    std::thread::spawn(move || {
        let t0 = std::time::Instant::now();
        let mut resimler = Vec::new();
        for (i, e) in ekranlar.iter().enumerate() {
            let s = e.olcek;
            let boyut = b(e.cerceve.w / s, e.cerceve.h / s);
            let ust = if cerceve { Some(0.0) } else { None };
            let r = match tur {
                PanoTuru::Mantar => cizim::mantar::mantar(boyut, s, ton, 7 + i as u64, ust, doku_iri),
                PanoTuru::Buzdolabi => cizim::mantar::buzdolabi(boyut, s, ton, ust),
            };
            resimler.push(r);
        }
        sistem::gunluk(&format!("Mantar üretildi: {} ekran, {:?}", resimler.len(), t0.elapsed()));
        *URETILEN.lock().unwrap() = Some((anahtar, resimler));
        unsafe {
            let _ = PostMessageW(HWND(ana_h as *mut _), super::WM_MANTAR_HAZIR, WPARAM(0), LPARAM(0));
        }
    });
}

/// Arka plan üretimi bitti: görünür olması gerekiyorsa pencereler kurulur.
pub(crate) fn hazir() {
    let Some((anahtar, resimler)) = URETILEN.lock().unwrap().take() else { return };
    let gorunur = uyg(|u| {
        u.mantar.uretiliyor = false;
        u.mantar.anahtar = anahtar;
        u.mantar.hazir_resimler = resimler.into_iter().map(Some).collect();
        u.mantar.gorunur
    })
    .unwrap_or(false);
    if ayar_anahtari() != uyg(|u| u.mantar.anahtar.clone()).unwrap_or_default() {
        // Üretim sürerken ayar değişti.
        uret();
        return;
    }
    if gorunur {
        kur();
    }
}

pub(crate) fn goster(animasyonlu: bool) {
    uyg(|u| {
        u.mantar.gorunur = true;
        u.mantar.animasyonlu = animasyonlu;
    });
    let hazir = uyg(|u| !u.mantar.hazir_resimler.is_empty() && u.mantar.anahtar == ayar_anahtari()).unwrap_or(false);
    if hazir {
        kur();
    } else {
        uret();
    }
}

pub(crate) fn gizle(animasyonlu: bool) {
    let _ = animasyonlu;
    uyg(|u| u.mantar.gorunur = false);
    kaldir_pencereler();
}

/// Ayar değişti: resimler yeniden üretilir.
pub(crate) fn yenile() {
    uyg(|u| u.mantar.hazir_resimler.clear());
    if uyg(|u| u.mantar.gorunur).unwrap_or(false) {
        uret();
    }
}

/// Gezgin yeniden başladı: masaüstü pencereleri değişti, mantar yeniden eklenir.
pub(crate) fn yeniden_kur() {
    let gorunur = uyg(|u| {
        // Eski pencereler Gezgin'le birlikte gitti; kapatmaya çalışmadan unut.
        for (_, c) in u.mantar.pencereler.drain(..) {
            drop(c);
        }
        u.mantar.kip = None;
        u.mantar.gorunur
    })
    .unwrap_or(false);
    if gorunur {
        kur();
    }
}

pub(crate) fn hepsini_kaldir() {
    kaldir_pencereler();
}

pub(crate) fn animasyon_suruyor() -> bool {
    uyg(|u| u.mantar.belirme.is_some()).unwrap_or(false)
}

/// Belirme animasyonu (katmanlı pencerede saydamlık).
pub(crate) fn kare(dt: f64) {
    let pencereler: Vec<HWND> = uyg(|u| {
        let Some(t) = u.mantar.belirme.as_mut() else { return Vec::new() };
        *t += dt;
        u.mantar.pencereler.iter().map(|(h, _)| *h).collect()
    })
    .unwrap_or_default();
    if pencereler.is_empty() {
        return;
    }
    let t = uyg(|u| u.mantar.belirme.unwrap_or(1.0)).unwrap_or(1.0);
    let u_ = (t / 0.55).min(1.0);
    let e = 1.0 - (1.0 - u_).powi(3);
    for h in pencereler {
        unsafe {
            let _ = SetLayeredWindowAttributes(h, COLORREF(0), (e * 255.0).round() as u8, LWA_ALPHA);
        }
    }
    if u_ >= 1.0 {
        uyg(|u| u.mantar.belirme = None);
    }
}

// MARK: - Masaüstü katmanını bulma

unsafe fn masaustu_katmani() -> Option<Kip> {
    let progman = FindWindowW(w!("Progman"), PCWSTR::null()).ok()?;
    // Progman'dan simgelerin arkasında bir WorkerW açmasını iste (duvar kağıdı motorlarının bilinen yöntemi).
    let mut sonuc = 0usize;
    let _ = SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(0x1), SMTO_NORMAL, 1000, Some(&mut sonuc));
    let _ = SendMessageTimeoutW(progman, 0x052C, WPARAM(0), LPARAM(0), SMTO_NORMAL, 1000, Some(&mut sonuc));
    let defview = FindWindowExW(progman, HWND::default(), w!("SHELLDLL_DefView"), PCWSTR::null()).ok();
    let workerw_cocuk = FindWindowExW(progman, HWND::default(), w!("WorkerW"), PCWSTR::null()).ok();
    if let (Some(defview), Some(workerw)) = (defview, workerw_cocuk) {
        return Some(Kip::Yeni { progman, defview, workerw });
    }
    // Eski yapı: SHELLDLL_DefView'u taşıyan üst pencereden sonraki WorkerW.
    unsafe extern "system" fn ara(h: HWND, lp: LPARAM) -> BOOL {
        if FindWindowExW(h, HWND::default(), w!("SHELLDLL_DefView"), PCWSTR::null()).is_ok() {
            if let Ok(w) = FindWindowExW(HWND::default(), h, w!("WorkerW"), PCWSTR::null()) {
                *(lp.0 as *mut HWND) = w;
                return BOOL(0);
            }
        }
        BOOL(1)
    }
    let mut workerw = HWND::default();
    let _ = EnumWindows(Some(ara), LPARAM(&mut workerw as *mut _ as isize));
    if !workerw.is_invalid() {
        return Some(Kip::Eski { workerw });
    }
    if let Some(defview) = defview {
        // WorkerW yok ama simgeler Progman'da: mantar Progman'a, simgelerin altına.
        return Some(Kip::Yeni { progman, defview, workerw: HWND::default() });
    }
    None
}

fn sinif_adi(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

/// Mantar pencerelerini kurar (resimler hazır olmalı).
fn kur() {
    kaldir_pencereler();
    let duvar = pano_oku(|p| p.depo.ayarlar.duvar_kagidi_yontemi).unwrap_or(false);
    let kip = if duvar { Some(Kip::DuvarKagidi) } else { unsafe { masaustu_katmani() } };
    let kip = kip.unwrap_or(Kip::DuvarKagidi);
    sistem::gunluk(&format!("Masaüstü katmanı: {kip:?}"));
    if kip == Kip::DuvarKagidi {
        duvar_kagidi_uygula();
        uyg(|u| u.mantar.kip = Some(kip));
        return;
    }
    let ekranlar = pano_oku(|p| p.ekranlar()).unwrap_or_default();
    let resimler: Vec<Option<Resim>> = uyg(|u| u.mantar.hazir_resimler.clone()).unwrap_or_default();
    let animasyonlu = uyg(|u| u.mantar.animasyonlu).unwrap_or(false);
    let mut pencereler = Vec::new();
    unsafe {
        let ebeveyn = match kip {
            Kip::Eski { workerw } => workerw,
            Kip::Yeni { progman, .. } => progman,
            Kip::DuvarKagidi => unreachable!(),
        };
        let katmanli = matches!(kip, Kip::Yeni { .. });
        for (e, r) in ekranlar.iter().zip(resimler.iter()) {
            let Some(r) = r else { continue };
            let Some(cizim) = mantar_cizimi(r) else { continue };
            // Ekran koordinatı → ebeveynin iç koordinatı.
            let mut nokta = POINT { x: e.cerceve.x.round() as i32, y: (-e.cerceve.max_y()).round() as i32 };
            let _ = ScreenToClient(ebeveyn, &mut nokta);
            let ex = if katmanli { WS_EX_LAYERED | WS_EX_NOACTIVATE } else { WS_EX_NOACTIVATE };
            let Ok(h) = CreateWindowExW(
                ex,
                w!("RaptiyeMantar"),
                w!("Raptiye Mantar"),
                WS_CHILD | WS_CLIPSIBLINGS,
                nokta.x,
                nokta.y,
                cizim.w,
                cizim.h,
                ebeveyn,
                HMENU::default(),
                super::ornek(),
                None,
            ) else {
                sistem::gunluk("Mantar penceresi açılamadı.");
                continue;
            };
            let kutu = Box::new(cizim);
            SetWindowLongPtrW(h, GWLP_USERDATA, &*kutu as *const MantarCizimi as isize);
            if katmanli {
                let _ = SetLayeredWindowAttributes(h, COLORREF(0), if animasyonlu { 0 } else { 255 }, LWA_ALPHA);
            }
            if let Kip::Yeni { defview, workerw, .. } = kip {
                // Simgelerin (DefView) hemen altına; duvar kağıdı (WorkerW) da onun altına.
                let _ = SetWindowPos(h, defview, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                if !workerw.is_invalid() {
                    let _ = SetWindowPos(workerw, h, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                }
            }
            let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
            let _ = UpdateWindow(h);
            pencereler.push((h, kutu));
        }
        sistem::gunluk(&format!(
            "Mantar pencereleri: {} (ebeveyn {})",
            pencereler.len(),
            sinif_adi(ebeveyn)
        ));
    }
    let katmanli = matches!(kip, Kip::Yeni { .. });
    uyg(|u| {
        u.mantar.pencereler = pencereler;
        u.mantar.kip = Some(kip);
        u.mantar.belirme = if katmanli && animasyonlu { Some(0.0) } else { None };
    });
    if katmanli && animasyonlu {
        super::animasyonu_baslat();
    }
}

fn kaldir_pencereler() {
    let (pencereler, kip) = uyg(|u| (std::mem::take(&mut u.mantar.pencereler), u.mantar.kip.take())).unwrap_or_default();
    if kip == Some(Kip::DuvarKagidi) {
        eski_duvar_kagidini_geri_yukle();
    }
    unsafe {
        for (h, c) in pencereler {
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            let _ = DestroyWindow(h);
            drop(c);
        }
        if let Some(Kip::Eski { workerw }) = kip {
            // WorkerW eski resmi tutmasın: duvar kağıdını yeniden çizdir.
            let _ = InvalidateRect(workerw, None, true);
            duvar_kagidini_tazele();
        }
    }
}

unsafe fn duvar_kagidini_tazele() {
    let mut yol = [0u16; 520];
    if SystemParametersInfoW(SPI_GETDESKWALLPAPER, yol.len() as u32, Some(yol.as_mut_ptr() as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_ok() {
        let _ = SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, Some(yol.as_mut_ptr() as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
    }
}

fn mantar_cizimi(r: &Resim) -> Option<MantarCizimi> {
    let (w, h) = (r.width() as i32, r.height() as i32);
    unsafe {
        let dc = CreateCompatibleDC(HDC::default());
        let bilgi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bitler: *mut core::ffi::c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &bilgi, DIB_RGB_COLORS, &mut bitler, None, 0).ok()?;
        let eski = SelectObject(dc, bmp);
        let hedef = std::slice::from_raw_parts_mut(bitler as *mut u8, (w * h * 4) as usize);
        for (d, s) in hedef.chunks_exact_mut(4).zip(r.data().chunks_exact(4)) {
            d[0] = s[2];
            d[1] = s[1];
            d[2] = s[0];
            d[3] = 255;
        }
        Some(MantarCizimi { w, h, dc, bmp, eski })
    }
}

pub(crate) unsafe extern "system" fn mantar_islem(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(h, &mut ps);
            let c = GetWindowLongPtrW(h, GWLP_USERDATA) as *const MantarCizimi;
            if !c.is_null() {
                let c = &*c;
                let _ = BitBlt(hdc, 0, 0, c.w, c.h, c.dc, 0, 0, SRCCOPY);
            }
            let _ = EndPaint(h, &ps);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        _ => DefWindowProcW(h, m, wp, lp),
    }
}

// MARK: - Duvar kağıdı yöntemi

fn eski_kayit_yolu() -> std::path::PathBuf {
    crate::model::veri_klasoru().join("eski-duvar-kagidi.json")
}

/// Mantarı her ekranın duvar kağıdı yapar; eskilerini kaydeder.
fn duvar_kagidi_uygula() {
    let resimler: Vec<Option<Resim>> = uyg(|u| u.mantar.hazir_resimler.clone()).unwrap_or_default();
    let ekranlar = pano_oku(|p| p.ekranlar()).unwrap_or_default();
    unsafe {
        let Ok(dw) = CoCreateInstance::<_, IDesktopWallpaper>(&DesktopWallpaper, None, CLSCTX_ALL) else {
            sistem::gunluk("IDesktopWallpaper açılamadı.");
            return;
        };
        let n = dw.GetMonitorDevicePathCount().unwrap_or(0);
        let mut eskiler: Vec<(String, String)> = Vec::new();
        let kayitli = eski_kayit_yolu().exists();
        for i in 0..n {
            let Ok(id) = dw.GetMonitorDevicePathAt(i) else { continue };
            let id_s = pwstr(id);
            let Ok(rect) = dw.GetMonitorRECT(PCWSTR(super::genis(&id_s).as_ptr())) else { continue };
            // Bu monitöre denk gelen ekranın resmi.
            let Some(j) = ekranlar.iter().position(|e| e.cerceve.x.round() as i32 == rect.left && (-e.cerceve.max_y()).round() as i32 == rect.top) else { continue };
            let Some(Some(r)) = resimler.get(j) else { continue };
            if !kayitli {
                if let Ok(eski) = dw.GetWallpaper(PCWSTR(super::genis(&id_s).as_ptr())) {
                    eskiler.push((id_s.clone(), pwstr(eski)));
                }
            }
            let yol = crate::model::veri_klasoru().join(format!("mantar-{j}.jpg"));
            let _ = std::fs::write(&yol, cizim::resim::jpeg_veri(r, 92));
            let g = super::genis(&yol.to_string_lossy());
            let _ = dw.SetWallpaper(PCWSTR(super::genis(&id_s).as_ptr()), PCWSTR(g.as_ptr()));
        }
        let _ = dw.SetPosition(DWPOS_FILL);
        if !kayitli && !eskiler.is_empty() {
            if let Ok(v) = serde_json::to_vec(&eskiler) {
                let _ = std::fs::write(eski_kayit_yolu(), v);
            }
        }
    }
}

/// Uygulama duvar kağıdı yöntemiyle açıkken kapandıysa (çökme dahil) eski duvar kağıdını geri koyar.
pub(crate) fn eski_duvar_kagidini_geri_yukle() {
    let yol = eski_kayit_yolu();
    let Ok(v) = std::fs::read(&yol) else { return };
    let Ok(eskiler) = serde_json::from_slice::<Vec<(String, String)>>(&v) else {
        let _ = std::fs::remove_file(&yol);
        return;
    };
    unsafe {
        if let Ok(dw) = CoCreateInstance::<_, IDesktopWallpaper>(&DesktopWallpaper, None, CLSCTX_ALL) {
            for (id, eski) in eskiler {
                let _ = dw.SetWallpaper(PCWSTR(super::genis(&id).as_ptr()), PCWSTR(super::genis(&eski).as_ptr()));
            }
        }
    }
    let _ = std::fs::remove_file(&yol);
}

unsafe fn pwstr(p: PWSTR) -> String {
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as *const _));
    s
}

#[allow(dead_code)]
fn _kullan(_: RECT) {}
