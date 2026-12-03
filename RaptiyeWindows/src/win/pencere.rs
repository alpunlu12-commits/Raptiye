//! Her ekran için bir saydam pano penceresi: kartlar, ipler ve raf bunun üstüne çizilir (piksel başına saydamlık,
//! UpdateLayeredWindowIndirect). Pencereler bütün uygulama pencerelerinin altında, masaüstü simgelerinin üstünde durur.
//! Fare kartın üstünde değilken pencere tıklamaları geçirir (WS_EX_TRANSPARENT), böylece masaüstü simgeleri
//! her zamanki gibi kullanılır.

use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Ole::{RegisterDragDrop, RevokeDragDrop};
use windows::Win32::System::SystemServices::{MK_CONTROL, MK_LBUTTON, MK_SHIFT};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::cizim::Dikdortgen;
use crate::pano::{Ekran, Imlec, Tus, Tuslar, V};

use super::{ana, isle, pano, pano_oku, uyg, ALTTA_TUT};

pub(crate) struct PanoPenceresi {
    pub hwnd: HWND,
    pub ekran: Ekran,
    pub sol: i32,
    pub ust: i32,
    pub w: i32,
    pub h: i32,
    dc: HDC,
    bmp: HBITMAP,
    eski: HGDIOBJ,
    bitler: *mut u8,
    pub gecirgen: bool,
    ilk_cizim: bool,
}

impl Drop for PanoPenceresi {
    fn drop(&mut self) {
        unsafe {
            let _ = RevokeDragDrop(self.hwnd);
            let _ = DestroyWindow(self.hwnd);
            SelectObject(self.dc, self.eski);
            let _ = DeleteObject(self.bmp);
            let _ = DeleteDC(self.dc);
        }
    }
}

thread_local! {
    static IMLEC: std::cell::Cell<Imlec> = const { std::cell::Cell::new(Imlec::Ok) };
    static SON_NOKTA: std::cell::Cell<(f64, f64)> = const { std::cell::Cell::new((0.0, 0.0)) };
    static YUKSEK_VEKIL: std::cell::Cell<u16> = const { std::cell::Cell::new(0) };
}

fn yeni_pencere(e: Ekran) -> Option<PanoPenceresi> {
    let (sol, ust) = (e.cerceve.x.round() as i32, (-e.cerceve.max_y()).round() as i32);
    let (w, h) = (e.cerceve.w.round() as i32, e.cerceve.h.round() as i32);
    unsafe {
        let hwnd = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
            w!("RaptiyePano"),
            w!("Raptiye Pano"),
            WS_POPUP,
            sol,
            ust,
            w,
            h,
            HWND::default(),
            HMENU::default(),
            super::ornek(),
            None,
        )
        .ok()?;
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
        let hedef = super::surukle::BirakmaHedefi::new(hwnd);
        if let Err(h) = RegisterDragDrop(hwnd, &hedef) {
            super::sistem::gunluk(&format!("RegisterDragDrop: {h:?}"));
        }
        Some(PanoPenceresi {
            hwnd,
            ekran: e,
            sol,
            ust,
            w,
            h,
            dc,
            bmp,
            eski,
            bitler: bitler as *mut u8,
            gecirgen: true,
            ilk_cizim: true,
        })
    }
}

/// Ekranlara göre pencereleri (yeniden) kurar.
pub(crate) fn pencereleri_kur() {
    let ekranlar = uyg(|u| u.ekranlar.borrow().clone()).unwrap_or_default();
    let eskiler = uyg(|u| std::mem::take(&mut u.pencereler)).unwrap_or_default();
    drop(eskiler);
    let yeniler: Vec<PanoPenceresi> = ekranlar.into_iter().filter_map(yeni_pencere).collect();
    uyg(|u| u.pencereler = yeniler);
    pano(|p| p.tumunu_kirlet());
}

pub(crate) fn goster(evet: bool) {
    let hwndler: Vec<HWND> = uyg(|u| u.pencereler.iter().map(|p| p.hwnd).collect()).unwrap_or_default();
    unsafe {
        for h in hwndler {
            if evet {
                let _ = ShowWindow(h, SW_SHOWNOACTIVATE);
                let _ = SetWindowPos(h, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE);
            } else {
                let _ = ShowWindow(h, SW_HIDE);
            }
        }
    }
    pano(|p| p.tumunu_kirlet());
}

/// Kirli alanları pencerelere çizer.
pub(crate) fn kirlileri_ciz() {
    let Some(kirli) = pano(|p| p.kirli_al()) else { return };
    uyg(|u| {
        for p in u.pencereler.iter_mut() {
            let tam = kirli.is_none() || p.ilk_cizim;
            let alanlar: Vec<(i32, i32, i32, i32)> = if tam {
                vec![(0, 0, p.w, p.h)]
            } else {
                let mut birlesik: Option<Dikdortgen> = None;
                for a in kirli.as_ref().unwrap() {
                    if let Some(k) = a.kesisim(&p.ekran.cerceve) {
                        birlesik = Some(match birlesik {
                            Some(b) => b.birlesim(&k),
                            None => k,
                        });
                    }
                }
                match birlesik {
                    Some(b) => {
                        // Pano (y yukarı) → pencere pikseli.
                        let x0 = ((b.x - p.ekran.cerceve.x).floor() as i32 - 2).max(0);
                        let y0 = ((p.ekran.cerceve.max_y() - b.max_y()).floor() as i32 - 2).max(0);
                        let x1 = ((b.max_x() - p.ekran.cerceve.x).ceil() as i32 + 2).min(p.w);
                        let y1 = ((p.ekran.cerceve.max_y() - b.y).ceil() as i32 + 2).min(p.h);
                        if x1 > x0 && y1 > y0 {
                            vec![(x0, y0, x1 - x0, y1 - y0)]
                        } else {
                            vec![]
                        }
                    }
                    None => vec![],
                }
            };
            for (x, y, w, h) in alanlar {
                p.parca_ciz(x, y, w, h);
            }
            p.ilk_cizim = false;
        }
    });
}

impl PanoPenceresi {
    fn parca_ciz(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let Some(parca) = tiny_skia::IntRect::from_xywh(x, y, w as u32, h as u32) else { return };
        let Some(pm) = pano_oku(|pn| pn.ciz(self.ekran.cerceve, parca)) else { return };
        // RGBA (önceden çarpılmış) → BGRA.
        unsafe {
            let satir = (self.w * 4) as usize;
            let kaynak = pm.data();
            for yy in 0..h as usize {
                let hedef = self.bitler.add((y as usize + yy) * satir + x as usize * 4);
                let k = &kaynak[yy * w as usize * 4..(yy + 1) * w as usize * 4];
                let hd = std::slice::from_raw_parts_mut(hedef, w as usize * 4);
                for (d, s) in hd.chunks_exact_mut(4).zip(k.chunks_exact(4)) {
                    d[0] = s[2];
                    d[1] = s[1];
                    d[2] = s[0];
                    d[3] = s[3];
                }
            }
            let boyut = SIZE { cx: self.w, cy: self.h };
            let kaynak_nokta = POINT { x: 0, y: 0 };
            let karisim = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let kirli = RECT { left: x, top: y, right: x + w, bottom: y + h };
            let tam = x == 0 && y == 0 && w == self.w && h == self.h;
            let bilgi = UPDATELAYEREDWINDOWINFO {
                cbSize: std::mem::size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
                hdcDst: HDC::default(),
                pptDst: std::ptr::null(),
                psize: &boyut,
                hdcSrc: self.dc,
                pptSrc: &kaynak_nokta,
                crKey: COLORREF(0),
                pblend: &karisim,
                dwFlags: ULW_ALPHA,
                prcDirty: if tam { std::ptr::null() } else { &kirli },
            };
            let _ = UpdateLayeredWindowIndirect(self.hwnd, &bilgi);
        }
    }

    pub(crate) fn gecirgen_yap(&mut self, evet: bool) {
        if self.gecirgen == evet {
            return;
        }
        self.gecirgen = evet;
        unsafe {
            let mut s = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            if evet {
                s |= WS_EX_TRANSPARENT.0 as isize;
            } else {
                s &= !(WS_EX_TRANSPARENT.0 as isize);
            }
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, s);
        }
    }
}

/// Fare panonun tıklanabilir bir yerindeyse altındaki pencere tıklamaları alır, değilse geçirir.
pub(crate) fn gecirgenligi_guncelle(nokta: Option<POINT>) {
    let p = nokta.unwrap_or_else(|| {
        let mut p = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut p);
        }
        p
    });
    let v = V::new(p.x as f64, -(p.y as f64));
    let (isabet, yakalayici, duzenleme) =
        pano_oku(|pn| (pn.isabet(v), pn.yakalayici && pn.acik, pn.duzenleniyor() && pn.acik)).unwrap_or((false, false, false));
    // Kanca yoksa pencereler tıklamaları hep alır (yalnızca tam saydam pikseller geçirir).
    let kanca = super::surukle::KANCA_VAR.load(std::sync::atomic::Ordering::Relaxed);
    uyg(|u| {
        for pen in u.pencereler.iter_mut() {
            let icinde = p.x >= pen.sol && p.x < pen.sol + pen.w && p.y >= pen.ust && p.y < pen.ust + pen.h;
            let al = !kanca || yakalayici || duzenleme || (icinde && isabet);
            pen.gecirgen_yap(!al);
        }
    });
}

/// Not yazılırken klavye: pencere öne gelir ve odak alır; bitince eski haline döner.
pub(crate) fn klavye(al: bool) {
    unsafe {
        if al {
            // Düzenlenen kartın ekranındaki pencere.
            let alan = pano_oku(|p| p.duzenleme_alani()).flatten();
            let hedef = uyg(|u| {
                let merkez = alan.map(|a| a.merkez());
                u.pencereler
                    .iter()
                    .find(|p| merkez.map(|m| p.ekran.cerceve.icerir(m)).unwrap_or(false))
                    .or(u.pencereler.first())
                    .map(|p| p.hwnd)
            })
            .flatten();
            let Some(h) = hedef else { return };
            let onceki = GetForegroundWindow();
            uyg(|u| u.klavye = Some((h, onceki)));
            ALTTA_TUT.with(|a| a.set(false));
            let s = GetWindowLongPtrW(h, GWL_EXSTYLE) & !(WS_EX_NOACTIVATE.0 as isize) & !(WS_EX_TRANSPARENT.0 as isize);
            SetWindowLongPtrW(h, GWL_EXSTYLE, s);
            let _ = SetWindowPos(h, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
            let _ = SetForegroundWindow(h);
            let _ = SetFocus(h);
        } else {
            let Some((h, onceki)) = uyg(|u| u.klavye.take()).flatten() else { return };
            ALTTA_TUT.with(|a| a.set(true));
            let s = GetWindowLongPtrW(h, GWL_EXSTYLE) | WS_EX_NOACTIVATE.0 as isize;
            SetWindowLongPtrW(h, GWL_EXSTYLE, s);
            let _ = SetWindowPos(h, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            if GetForegroundWindow() == h && IsWindow(onceki).as_bool() && onceki != h {
                let _ = SetForegroundWindow(onceki);
            }
        }
    }
}

fn pencere_noktasi(h: HWND, lp: LPARAM) -> V {
    let x = (lp.0 & 0xFFFF) as u16 as i16 as i32;
    let y = ((lp.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
    let mut p = POINT { x, y };
    unsafe {
        let _ = ClientToScreen(h, &mut p);
    }
    SON_NOKTA.with(|s| s.set((p.x as f64, -(p.y as f64))));
    V::new(p.x as f64, -(p.y as f64))
}

fn tuslar(wp: WPARAM) -> Tuslar {
    let alt = unsafe { GetAsyncKeyState(VK_MENU.0 as i32) } as u16 & 0x8000 != 0;
    Tuslar { ctrl: wp.0 & MK_CONTROL.0 as usize != 0, shift: wp.0 & MK_SHIFT.0 as usize != 0, alt }
}

fn basili(vk: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(vk.0 as i32) < 0 }
}

pub(crate) unsafe extern "system" fn pano_islem(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_MOUSEACTIVATE => {
            if ALTTA_TUT.with(|a| a.get()) {
                LRESULT(MA_NOACTIVATE as isize)
            } else {
                LRESULT(MA_ACTIVATE as isize)
            }
        }
        WM_WINDOWPOSCHANGING => {
            // Kartlar her zaman pencerelerin altında (not yazılırken hariç).
            if ALTTA_TUT.with(|a| a.get()) {
                let wp_ = &mut *(lp.0 as *mut WINDOWPOS);
                if wp_.flags.0 & SWP_NOZORDER.0 == 0 {
                    wp_.hwndInsertAfter = HWND_BOTTOM;
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let p = pencere_noktasi(h, lp);
            let tik = if m == WM_LBUTTONDBLCLK { 2 } else { 1 };
            SetCapture(h);
            pano(|pn| pn.fare_bas(p, tik, tuslar(wp)));
            isle();
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let p = pencere_noktasi(h, lp);
            if wp.0 & MK_LBUTTON.0 as usize != 0 && GetCapture() == h {
                pano(|pn| pn.fare_surukle(p));
                super::animasyonu_baslat();
            } else {
                if let Some(i) = pano(|pn| pn.fare_gezin(p, tuslar(wp))) {
                    IMLEC.with(|c| c.set(i));
                }
            }
            isle();
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let p = pencere_noktasi(h, lp);
            if GetCapture() == h {
                let _ = ReleaseCapture();
            }
            pano(|pn| pn.fare_birak(p));
            isle();
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            // Fare beklenmedik biçimde kaçtıysa (Alt+Tab gibi) son noktada bırakılır.
            if HWND(lp.0 as *mut _) != h {
                let (x, y) = SON_NOKTA.with(|s| s.get());
                if pano(|pn| pn.isabet(V::new(x, y))).unwrap_or(false) {
                    pano(|pn| pn.fare_birak(V::new(x, y)));
                    let _ = PostMessageW(ana(), super::WM_ISLE, WPARAM(0), LPARAM(0));
                }
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            let p = pencere_noktasi(h, lp);
            pano(|pn| pn.sag_tik(p));
            isle();
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let ad = match IMLEC.with(|c| c.get()) {
                Imlec::Ok => IDC_ARROW,
                Imlec::El => IDC_HAND,
                Imlec::Yazi => IDC_IBEAM,
                Imlec::Kose(k) => {
                    if k == 1 || k == 2 {
                        IDC_SIZENWSE
                    } else {
                        IDC_SIZENESW
                    }
                }
            };
            if let Ok(i) = LoadCursorW(None, ad) {
                SetCursor(i);
            }
            LRESULT(1)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let ctrl = basili(VK_CONTROL) && !basili(VK_MENU);
            let shift = basili(VK_SHIFT);
            let vk = VIRTUAL_KEY(wp.0 as u16);
            let tus = match vk {
                VK_BACK => Some(Tus::Geri),
                VK_DELETE => Some(Tus::Sil),
                VK_LEFT => Some(Tus::Sol { secerek: shift }),
                VK_RIGHT => Some(Tus::Sag { secerek: shift }),
                VK_UP => Some(Tus::Yukari { secerek: shift }),
                VK_DOWN => Some(Tus::Asagi { secerek: shift }),
                VK_HOME => Some(Tus::Bas { secerek: shift }),
                VK_END => Some(Tus::Son { secerek: shift }),
                VK_RETURN => Some(if ctrl { Tus::CtrlEnter } else { Tus::Enter }),
                VK_ESCAPE => Some(Tus::Esc),
                _ if ctrl && vk.0 == b'A' as u16 => Some(Tus::TumunuSec),
                _ if ctrl && vk.0 == b'C' as u16 => Some(Tus::Kopyala),
                _ if ctrl && vk.0 == b'X' as u16 => Some(Tus::Kes),
                _ if ctrl && vk.0 == b'V' as u16 => Some(Tus::Yapistir(super::sistem::panodan_yazi())),
                _ => None,
            };
            if let Some(t) = tus {
                pano(|pn| pn.tus(t));
                isle();
                return LRESULT(0);
            }
            DefWindowProcW(h, m, wp, lp)
        }
        WM_CHAR => {
            let c = wp.0 as u16;
            let ch = if (0xD800..0xDC00).contains(&c) {
                YUKSEK_VEKIL.with(|y| y.set(c));
                None
            } else if (0xDC00..0xE000).contains(&c) {
                let y = YUKSEK_VEKIL.with(|y| y.replace(0));
                char::decode_utf16([y, c]).next().and_then(|r| r.ok())
            } else {
                char::from_u32(c as u32)
            };
            if let Some(ch) = ch {
                if !ch.is_control() {
                    pano(|pn| pn.tus(Tus::Karakter(ch)));
                    isle();
                }
            }
            LRESULT(0)
        }
        WM_ACTIVATE => {
            // Başka bir yere tıklanınca not düzenlemesi biter.
            if (wp.0 & 0xFFFF) as u32 == WA_INACTIVE {
                pano(|pn| pn.duzenlemeyi_bitir());
                let _ = PostMessageW(ana(), super::WM_ISLE, WPARAM(0), LPARAM(0));
            }
            DefWindowProcW(h, m, wp, lp)
        }
        WM_NCHITTEST => LRESULT(HTCLIENT as isize),
        WM_ERASEBKGND => LRESULT(1),
        _ => DefWindowProcW(h, m, wp, lp),
    }
}
