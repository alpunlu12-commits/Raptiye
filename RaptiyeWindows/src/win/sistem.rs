//! Sistemle ilgili küçük işler: günlük ve hata kaydı, tek örnek, dosya/adres açma, pano (kopyala-yapıştır),
//! fotoğraf seçme, soru penceresi, Windows açılınca başlatma, çizilmiş simge.

use std::io::Write as _;
use std::path::PathBuf;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HGLOBAL, HWND};
use windows::Win32::Graphics::Gdi::{CreateBitmap, CreateDIBSection, DeleteObject, GetDC, ReleaseDC, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, OFN_ALLOWMULTISELECT, OFN_EXPLORER, OFN_FILEMUSTEXIST, OPENFILENAMEW};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, MessageBoxW, HICON, ICONINFO, IDYES, MB_ICONQUESTION, MB_SETFOREGROUND, MB_YESNO, SW_SHOWNORMAL};

use super::{ana, genis};

fn gunluk_yolu() -> PathBuf {
    crate::model::veri_klasoru().join("gunluk.txt")
}

/// Günlüğe bir satır yazar (sorun bildirirken işe yarasın diye).
pub(crate) fn gunluk(satir: &str) {
    let _ = std::fs::create_dir_all(crate::model::veri_klasoru());
    let yol = gunluk_yolu();
    // Günlük çok büyümesin.
    if std::fs::metadata(&yol).map(|m| m.len() > 512 * 1024).unwrap_or(false) {
        let _ = std::fs::rename(&yol, crate::model::veri_klasoru().join("gunluk-eski.txt"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&yol) {
        let zaman = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let _ = writeln!(f, "[{zaman}] {satir}");
    }
}

pub(crate) fn hata_kancasi_kur() {
    std::panic::set_hook(Box::new(|bilgi| {
        let konum = bilgi.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let mesaj = bilgi
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| bilgi.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        gunluk(&format!("ÇÖKME: {mesaj} ({konum})"));
    }));
}

/// Tek örnek kilidi; başka bir Raptiye açıksa false.
pub(crate) fn tek_ornek() -> bool {
    unsafe {
        let _h: HANDLE = CreateMutexW(None, true, w!("Local\\RaptiyeTekOrnek")).unwrap_or_default();
        GetLastError() != ERROR_ALREADY_EXISTS
    }
}

/// Windows sürümü (günlük için).
pub(crate) fn windows_surumu() -> String {
    let oku = |ad: PCWSTR| -> String {
        let mut tampon = [0u16; 128];
        let mut boy = (tampon.len() * 2) as u32;
        unsafe {
            let _ = RegGetValueW(
                windows::Win32::System::Registry::HKEY_LOCAL_MACHINE,
                w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
                ad,
                RRF_RT_REG_SZ,
                None,
                Some(tampon.as_mut_ptr() as *mut _),
                Some(&mut boy),
            );
        }
        let n = tampon.iter().position(|&c| c == 0).unwrap_or(0);
        String::from_utf16_lossy(&tampon[..n])
    };
    format!("Windows {} {} (derleme {})", oku(w!("ProductName")), oku(w!("DisplayVersion")), oku(w!("CurrentBuild")))
}

/// Dosyayı ya da adresi varsayılan uygulamayla açar.
pub(crate) fn ac(hedef: &str) {
    let h = genis(hedef);
    unsafe {
        ShellExecuteW(HWND::default(), w!("open"), PCWSTR(h.as_ptr()), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
    }
}

pub(crate) fn klasorde_goster(yol: &str) {
    let arg = genis(&format!("/select,\"{yol}\""));
    unsafe {
        ShellExecuteW(HWND::default(), w!("open"), w!("explorer.exe"), PCWSTR(arg.as_ptr()), PCWSTR::null(), SW_SHOWNORMAL);
    }
}

pub(crate) fn panoya_kopyala(metin: &str) {
    let g = genis(metin);
    unsafe {
        if OpenClipboard(ana()).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(h) = GlobalAlloc(GMEM_MOVEABLE, g.len() * 2) {
            let p = GlobalLock(h) as *mut u16;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(g.as_ptr(), p, g.len());
                let _ = GlobalUnlock(h);
                let _ = SetClipboardData(CF_UNICODETEXT.0 as u32, HANDLE(h.0));
            }
        }
        let _ = CloseClipboard();
    }
}

pub(crate) fn panodan_yazi() -> String {
    unsafe {
        if OpenClipboard(ana()).is_err() {
            return String::new();
        }
        let mut s = String::new();
        if let Ok(h) = GetClipboardData(CF_UNICODETEXT.0 as u32) {
            let g = HGLOBAL(h.0);
            let p = GlobalLock(g) as *const u16;
            if !p.is_null() {
                let mut n = 0;
                while *p.add(n) != 0 {
                    n += 1;
                }
                s = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
                let _ = GlobalUnlock(g);
            }
        }
        let _ = CloseClipboard();
        s
    }
}

/// Polaroid için fotoğraf seçtirir (birden çok).
pub(crate) fn fotograf_sec() -> Vec<PathBuf> {
    let mut tampon = vec![0u16; 32 * 1024];
    let suzgec: Vec<u16> = "Resimler\0*.jpg;*.jpeg;*.png;*.gif;*.webp;*.bmp;*.heic;*.tif;*.tiff\0Bütün dosyalar\0*.*\0\0"
        .encode_utf16()
        .collect();
    let baslik = genis("Polaroide konacak fotoğrafı seç");
    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: ana(),
        lpstrFilter: PCWSTR(suzgec.as_ptr()),
        lpstrFile: windows::core::PWSTR(tampon.as_mut_ptr()),
        nMaxFile: tampon.len() as u32,
        lpstrTitle: PCWSTR(baslik.as_ptr()),
        Flags: OFN_ALLOWMULTISELECT | OFN_EXPLORER | OFN_FILEMUSTEXIST,
        ..Default::default()
    };
    unsafe {
        if !GetOpenFileNameW(&mut ofn).as_bool() {
            return Vec::new();
        }
    }
    // "klasör\0dosya1\0dosya2\0\0" ya da tek tam yol.
    let parcalar: Vec<String> = tampon
        .split(|&c| c == 0)
        .take_while(|p| !p.is_empty())
        .map(String::from_utf16_lossy)
        .collect();
    match parcalar.len() {
        0 => Vec::new(),
        1 => vec![PathBuf::from(&parcalar[0])],
        _ => parcalar[1..].iter().map(|d| PathBuf::from(&parcalar[0]).join(d)).collect(),
    }
}

/// Evet/hayır sorusu. (Düğme adları Windows'un kendi Evet/Hayır'ıdır; soru metni ne olacağını söyler.)
pub(crate) fn sor(baslik: &str, mesaj: &str, evet: &str, _hayir: &str) -> bool {
    let m = genis(&format!("{mesaj}\n\n“Evet”: {evet}"));
    let b = genis(baslik);
    unsafe { MessageBoxW(ana(), PCWSTR(m.as_ptr()), PCWSTR(b.as_ptr()), MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND) == IDYES }
}

const CALISTIR: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

pub(crate) fn baslangicta_mi() -> bool {
    unsafe {
        let mut boy = 0u32;
        RegGetValueW(HKEY_CURRENT_USER, CALISTIR, w!("Raptiye"), RRF_RT_REG_SZ, None, None, Some(&mut boy)).is_ok()
    }
}

pub(crate) fn baslangicta(evet: bool) {
    unsafe {
        if evet {
            let exe = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
            let deger = genis(&format!("\"{exe}\""));
            let _ = RegSetKeyValueW(
                HKEY_CURRENT_USER,
                CALISTIR,
                w!("Raptiye"),
                REG_SZ.0,
                Some(deger.as_ptr() as *const _),
                (deger.len() * 2) as u32,
            );
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, CALISTIR, w!("Raptiye"));
        }
    }
}

/// Kaynaktaki simge yüklenemezse: raptiye ikonu koddan çizilir.
pub(crate) fn cizilmis_simge(boy: i32) -> HICON {
    let boy = boy.max(16);
    let mut c = crate::cizim::Baglam::new(crate::cizim::b(boy as f32, boy as f32), 1.0);
    crate::cizim::mantar::ikon(&mut c, crate::cizim::d(0.0, 0.0, boy as f32, boy as f32));
    let r = c.resim();
    unsafe {
        let bilgi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: boy,
                biHeight: -boy,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let dc = GetDC(None);
        let mut bitler: *mut core::ffi::c_void = std::ptr::null_mut();
        let Ok(renk) = CreateDIBSection(dc, &bilgi, DIB_RGB_COLORS, &mut bitler, None, 0) else {
            ReleaseDC(None, dc);
            return HICON::default();
        };
        ReleaseDC(None, dc);
        let hedef = std::slice::from_raw_parts_mut(bitler as *mut u8, (boy * boy * 4) as usize);
        for (d, s) in hedef.chunks_exact_mut(4).zip(r.data().chunks_exact(4)) {
            d[0] = s[2];
            d[1] = s[1];
            d[2] = s[0];
            d[3] = s[3];
        }
        let maske = CreateBitmap(boy, boy, 1, 1, None);
        let bilgi = ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: maske, hbmColor: renk };
        let simge = CreateIconIndirect(&bilgi).unwrap_or_default();
        let _ = DeleteObject(renk);
        let _ = DeleteObject(maske);
        simge
    }
}
