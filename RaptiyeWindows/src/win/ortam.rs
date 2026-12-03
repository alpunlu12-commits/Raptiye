//! Panonun dünyayı sorduğu yer: ekranlar (monitörler, DPI), fare, bugünün tarihi, dosya önizlemeleri.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use windows::Win32::Foundation::{BOOL, LPARAM, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    DeleteObject, EnumDisplayMonitors, GetDC, GetDIBits, GetMonitorInfoW, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC, HMONITOR, MONITORINFO,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_RESIZETOFIT};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, MONITORINFOF_PRIMARY};

use crate::cizim::{d, Resim};
use crate::pano::{Ekran, Ortam, V};

pub(crate) struct WinOrtam {
    pub ekranlar: Rc<RefCell<Vec<Ekran>>>,
}

impl Ortam for WinOrtam {
    fn ekranlar(&self) -> Vec<Ekran> {
        self.ekranlar.borrow().clone()
    }
    fn fare(&self) -> V {
        let mut p = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut p);
        }
        V::new(p.x as f64, -(p.y as f64))
    }
    fn bugun(&self) -> chrono::NaiveDate {
        chrono::Local::now().date_naive()
    }
    fn dosya_onizlemesi(&self, yol: &Path) -> Option<Resim> {
        onizleme(yol, 256)
    }
}

/// Ekran (pano uzayı: y = −ekran y) çerçevesi.
fn pano_dikdortgeni(r: &RECT) -> crate::cizim::Dikdortgen {
    d(r.left as f32, -(r.bottom as f32), (r.right - r.left) as f32, (r.bottom - r.top) as f32)
}

pub(crate) fn ekranlari_oku() -> Vec<Ekran> {
    unsafe extern "system" fn topla(h: HMONITOR, _dc: HDC, _r: *mut RECT, lp: LPARAM) -> BOOL {
        let liste = &mut *(lp.0 as *mut Vec<Ekran>);
        let mut bilgi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(h, &mut bilgi).as_bool() {
            let (mut dx, mut dy) = (96u32, 96u32);
            let _ = GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            liste.push(Ekran {
                cerceve: pano_dikdortgeni(&bilgi.rcMonitor),
                gorunur: pano_dikdortgeni(&bilgi.rcWork),
                olcek: (dx as f32 / 96.0).max(0.5),
                ana: bilgi.dwFlags & MONITORINFOF_PRIMARY != 0,
            });
        }
        BOOL(1)
    }
    let mut liste: Vec<Ekran> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(HDC::default(), None, Some(topla), LPARAM(&mut liste as *mut _ as isize));
    }
    if liste.is_empty() {
        liste.push(Ekran { cerceve: d(0.0, -1080.0, 1920.0, 1080.0), gorunur: d(0.0, -1040.0, 1920.0, 1040.0), olcek: 1.0, ana: true });
    }
    liste
}

/// Gezgin'in küçük resmi (fotoğraf, belge önizlemesi) ya da simgesi.
pub(crate) fn onizleme(yol: &Path, boy: i32) -> Option<Resim> {
    unsafe {
        let g = super::genis(&yol.to_string_lossy());
        let fabrika: IShellItemImageFactory = SHCreateItemFromParsingName(windows::core::PCWSTR(g.as_ptr()), None).ok()?;
        let bmp = fabrika.GetImage(SIZE { cx: boy, cy: boy }, SIIGBF_RESIZETOFIT | SIIGBF_BIGGERSIZEOK).ok()?;
        let r = bitmapten(bmp);
        let _ = DeleteObject(bmp);
        r
    }
}

/// 32 bit HBITMAP → resim (alfa yoksa opak sayılır).
pub(crate) unsafe fn bitmapten(bmp: HBITMAP) -> Option<Resim> {
    let mut b = BITMAP::default();
    if GetObjectW(bmp, std::mem::size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as *mut _)) == 0 {
        return None;
    }
    let (w, h) = (b.bmWidth, b.bmHeight.abs());
    if w <= 0 || h <= 0 {
        return None;
    }
    let mut bilgi = BITMAPINFO {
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
    let mut veri = vec![0u8; (w * h * 4) as usize];
    let dc = GetDC(None);
    let n = GetDIBits(dc, bmp, 0, h as u32, Some(veri.as_mut_ptr() as *mut _), &mut bilgi, DIB_RGB_COLORS);
    ReleaseDC(None, dc);
    if n == 0 {
        return None;
    }
    let alfa_var = veri.chunks_exact(4).any(|p| p[3] != 0);
    let mut rgba = Vec::with_capacity(veri.len());
    for p in veri.chunks_exact(4) {
        let a = if alfa_var { p[3] } else { 255 };
        // Gezgin'in verdiği bitmap önceden çarpılmış BGRA.
        rgba.extend_from_slice(&[p[2].min(a), p[1].min(a), p[0].min(a), a]);
    }
    tiny_skia::Pixmap::from_vec(rgba, tiny_skia::IntSize::from_wh(w as u32, h as u32)?)
}
