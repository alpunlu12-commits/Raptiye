//! Dışarıdan sürükle-bırak: Gezgin'den, masaüstünden, tarayıcıdan sürüklenen dosya, resim, bağlantı ve yazı.
//!
//! Pano penceresi normalde tıklamaları geçirir (masaüstü simgeleri kullanılabilsin diye). Dışarıdan bir sürükleme
//! başlayınca (sistem çapında fare kancasıyla anlaşılır) pano bütün ekranı bırakma alanı olarak kaplar ("yakalayıcı",
//! Mac'teki gibi); bırakılınca eski haline döner. Fare kancası ayrıca farenin kartların üstünde olup olmadığına göre
//! pencerelerin tıklama geçirgenliğini günceller.

use std::sync::Mutex;

use windows::core::{implement, w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, POINTL, WPARAM};
use windows::Win32::System::Com::{IDataObject, DVASPECT_CONTENT, FORMATETC, STGMEDIUM, TYMED_HGLOBAL, TYMED_ISTREAM};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{
    IDropTarget, IDropTarget_Impl, ReleaseStgMedium, CF_HDROP, CF_UNICODETEXT, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_NONE,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::{DragQueryFileW, FILEDESCRIPTORW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::pano::{DisVeri, V};

use super::{ana, pano, pano_oku, sistem, uyg};

// MARK: - Bırakma hedefi

#[implement(IDropTarget)]
pub(crate) struct BirakmaHedefi {
    _hwnd: HWND,
    kabul: std::cell::Cell<bool>,
}

impl BirakmaHedefi {
    pub fn new(hwnd: HWND) -> IDropTarget {
        BirakmaHedefi { _hwnd: hwnd, kabul: std::cell::Cell::new(false) }.into()
    }
}

static BIRAKILANLAR: Mutex<Vec<(Vec<DisVeri>, V)>> = Mutex::new(Vec::new());

fn bicim(cf: u16, tymed: u32, indeks: i32) -> FORMATETC {
    FORMATETC { cfFormat: cf, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: indeks, tymed }
}

fn kayitli_bicim(ad: PCWSTR) -> u16 {
    unsafe { windows::Win32::System::DataExchange::RegisterClipboardFormatW(ad) as u16 }
}

unsafe fn uygun_mu(v: &IDataObject) -> bool {
    let adaylar = [
        bicim(CF_HDROP.0, TYMED_HGLOBAL.0 as u32, -1),
        bicim(kayitli_bicim(w!("FileGroupDescriptorW")), TYMED_HGLOBAL.0 as u32, -1),
        bicim(kayitli_bicim(w!("UniformResourceLocatorW")), TYMED_HGLOBAL.0 as u32, -1),
        bicim(kayitli_bicim(w!("PNG")), TYMED_HGLOBAL.0 as u32, -1),
        bicim(CF_UNICODETEXT.0, TYMED_HGLOBAL.0 as u32, -1),
    ];
    adaylar.iter().any(|f| v.QueryGetData(f).is_ok())
}

unsafe fn hglobal_veri(v: &IDataObject, f: &FORMATETC) -> Option<Vec<u8>> {
    let mut st: STGMEDIUM = v.GetData(f).ok()?;
    let mut sonuc = None;
    if st.tymed == TYMED_HGLOBAL.0 as u32 {
        let g = st.u.hGlobal;
        let p = GlobalLock(g) as *const u8;
        if !p.is_null() {
            let n = GlobalSize(g);
            sonuc = Some(std::slice::from_raw_parts(p, n).to_vec());
            let _ = GlobalUnlock(g);
        }
    } else if st.tymed == TYMED_ISTREAM.0 as u32 {
        if let Some(akis) = st.u.pstm.as_ref() {
            let mut hepsi = Vec::new();
            let mut parca = vec![0u8; 64 * 1024];
            loop {
                let mut okunan = 0u32;
                let h = akis.Read(parca.as_mut_ptr() as *mut _, parca.len() as u32, Some(&mut okunan));
                if h.is_err() || okunan == 0 {
                    break;
                }
                hepsi.extend_from_slice(&parca[..okunan as usize]);
                if hepsi.len() > 200 * 1024 * 1024 {
                    break;
                }
            }
            sonuc = Some(hepsi);
        }
    }
    ReleaseStgMedium(&mut st);
    sonuc
}

fn utf16_metin(b: &[u8]) -> String {
    let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
    String::from_utf16_lossy(&u)
}

/// Bırakılan verinin içinden panonun anlayacakları (öncelik sırasıyla).
unsafe fn veriyi_oku(v: &IDataObject) -> Vec<DisVeri> {
    let mut sonuc = Vec::new();
    // 1. Dosyalar.
    if let Ok(mut st) = v.GetData(&bicim(CF_HDROP.0, TYMED_HGLOBAL.0 as u32, -1)) {
        let hdrop = HDROP(st.u.hGlobal.0);
        let n = DragQueryFileW(hdrop, 0xFFFF_FFFF, None);
        let mut yollar = Vec::new();
        for i in 0..n {
            let boy = DragQueryFileW(hdrop, i, None) as usize;
            let mut b = vec![0u16; boy + 1];
            DragQueryFileW(hdrop, i, Some(&mut b));
            yollar.push(std::path::PathBuf::from(String::from_utf16_lossy(&b[..boy])));
        }
        ReleaseStgMedium(&mut st);
        if !yollar.is_empty() {
            sonuc.push(DisVeri::Dosyalar(yollar));
            return sonuc;
        }
    }
    // 2. Sanal dosyalar (tarayıcıdan resim, e-posta eki): Raptiye'nin Gelen klasörüne yazılır.
    let fgd = kayitli_bicim(w!("FileGroupDescriptorW"));
    if let Some(b) = hglobal_veri(v, &bicim(fgd, TYMED_HGLOBAL.0 as u32, -1)) {
        if b.len() >= 4 {
            let n = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
            let boy = std::mem::size_of::<FILEDESCRIPTORW>();
            let gelen = pano_oku(|p| p.depo.gelen_klasoru.clone()).unwrap_or_default();
            let icerik = kayitli_bicim(w!("FileContents"));
            let mut yollar = Vec::new();
            for i in 0..n.min(12) {
                let bas = 4 + i * boy;
                if b.len() < bas + boy {
                    break;
                }
                let fd: FILEDESCRIPTORW = std::ptr::read_unaligned(b[bas..].as_ptr() as *const FILEDESCRIPTORW);
                let dizi = fd.cFileName;
                let ad_n = dizi.iter().position(|&c| c == 0).unwrap_or(dizi.len());
                let ad = String::from_utf16_lossy(&dizi[..ad_n]);
                let ad = ad.replace(['\\', '/', ':'], "_");
                let ad = if ad.trim().is_empty() { "dosya".to_string() } else { ad };
                let f = bicim(icerik, (TYMED_HGLOBAL.0 | TYMED_ISTREAM.0) as u32, i as i32);
                if let Some(veri) = hglobal_veri(v, &f) {
                    let klasor = gelen.join(uuid::Uuid::new_v4().to_string());
                    if std::fs::create_dir_all(&klasor).is_ok() {
                        let yol = klasor.join(&ad);
                        if std::fs::write(&yol, veri).is_ok() {
                            yollar.push(yol);
                        }
                    }
                }
            }
            if !yollar.is_empty() {
                sonuc.push(DisVeri::Dosyalar(yollar));
                return sonuc;
            }
        }
    }
    let adres = hglobal_veri(v, &bicim(kayitli_bicim(w!("UniformResourceLocatorW")), TYMED_HGLOBAL.0 as u32, -1)).map(|b| utf16_metin(&b));
    // 3. Resim verisi.
    if let Some(b) = hglobal_veri(v, &bicim(kayitli_bicim(w!("PNG")), TYMED_HGLOBAL.0 as u32, -1)) {
        sonuc.push(DisVeri::ResimVerisi { veri: b, adres: adres.clone() });
    }
    // 4. Bağlantı.
    if let Some(a) = adres {
        sonuc.push(DisVeri::Baglanti { adres: a.trim().to_string(), baslik: None });
    }
    // 5. Yazı.
    if let Some(b) = hglobal_veri(v, &bicim(CF_UNICODETEXT.0, TYMED_HGLOBAL.0 as u32, -1)) {
        sonuc.push(DisVeri::Yazi(utf16_metin(&b)));
    }
    sonuc
}

impl IDropTarget_Impl for BirakmaHedefi_Impl {
    fn DragEnter(&self, pdataobj: Option<&IDataObject>, _k: MODIFIERKEYS_FLAGS, _pt: &POINTL, pdweffect: *mut DROPEFFECT) -> windows::core::Result<()> {
        let acik = pano_oku(|p| p.acik).unwrap_or(false);
        let kabul = acik && pdataobj.map(|v| unsafe { uygun_mu(v) }).unwrap_or(false);
        self.kabul.set(kabul);
        unsafe {
            *pdweffect = if kabul { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
        }
        Ok(())
    }
    fn DragOver(&self, _k: MODIFIERKEYS_FLAGS, _pt: &POINTL, pdweffect: *mut DROPEFFECT) -> windows::core::Result<()> {
        unsafe {
            *pdweffect = if self.kabul.get() { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
        }
        Ok(())
    }
    fn DragLeave(&self) -> windows::core::Result<()> {
        self.kabul.set(false);
        Ok(())
    }
    fn Drop(&self, pdataobj: Option<&IDataObject>, _k: MODIFIERKEYS_FLAGS, pt: &POINTL, pdweffect: *mut DROPEFFECT) -> windows::core::Result<()> {
        let veriler = pdataobj.map(|v| unsafe { veriyi_oku(v) }).unwrap_or_default();
        let tamam = !veriler.is_empty();
        if tamam {
            BIRAKILANLAR.lock().unwrap().push((veriler, V::new(pt.x as f64, -(pt.y as f64))));
            unsafe {
                let _ = PostMessageW(ana(), super::WM_BIRAKILDI, WPARAM(0), LPARAM(0));
            }
        }
        unsafe {
            *pdweffect = if tamam { DROPEFFECT_COPY } else { DROPEFFECT_NONE };
        }
        Ok(())
    }
}

pub(crate) fn birakilanlari_isle() {
    let liste = std::mem::take(&mut *BIRAKILANLAR.lock().unwrap());
    for (veriler, p) in liste {
        let ozet: Vec<String> = veriler.iter().map(|v| format!("{v:?}").chars().take(80).collect()).collect();
        sistem::gunluk(&format!("Bırakıldı: {}", ozet.join(" | ")));
        pano(|pn| pn.iceri_al(veriler, p));
    }
    yakalayiciyi_kapat();
}

// MARK: - Fare kancası (kendi iş parçacığında)
//
// Sistem çapındaki fare kancası arayüz iş parçacığında olsaydı, arayüz bir an meşgulken (büyük fotoğraf açma gibi)
// bütün sistemin faresi takılır ve Windows kancayı sessizce kaldırırdı. Bu yüzden kanca ayrı bir iş parçacığında
// çalışır, panoya dokunmaz: arayüzün yayınladığı tıklanabilir alanlara bakar, kararlarını iletiyle gönderir.

pub(crate) struct KancaDurumu {
    pub harita: crate::pano::IsabetHaritasi,
    /// Pano pencereleri ve ekran dikdörtgenleri.
    pub pencereler: Vec<(isize, i32, i32, i32, i32)>,
    pub ana: isize,
    pub masaustune_ignele: bool,
}

static KANCA: Mutex<Option<KancaDurumu>> = Mutex::new(None);
static KANCA_IS_PARCACIGI: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Kanca kurulamadıysa pencereler tıklamayı hep alır (yalnızca tam saydam pikseller geçirir).
pub(crate) static KANCA_VAR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Arayüzün güncel durumunu kancaya bildirir (her işlemden sonra).
pub(crate) fn yayinla() {
    let harita = pano_oku(|p| p.isabet_haritasi()).unwrap_or_default();
    let masaustune = pano_oku(|p| p.depo.ayarlar.masaustune_ignele).unwrap_or(true);
    let pencereler = uyg(|u| u.pencereler.iter().map(|p| (p.hwnd.0 as isize, p.sol, p.ust, p.w, p.h)).collect()).unwrap_or_default();
    if let Ok(mut k) = KANCA.lock() {
        *k = Some(KancaDurumu { harita, pencereler, ana: ana().0 as isize, masaustune_ignele: masaustune });
    }
}

#[derive(Default, Clone, Copy)]
struct SuruklemeIzi {
    basili: bool,
    bas: POINT,
    masaustunden: bool,
    bizden: bool,
    kontrol_edildi: bool,
    yakalayici_acildi: bool,
}

thread_local! {
    static IZ: std::cell::Cell<SuruklemeIzi> = std::cell::Cell::new(SuruklemeIzi::default());
    static SON_IP: std::cell::Cell<(i32, i32)> = const { std::cell::Cell::new((i32::MIN, 0)) };
}

fn sinif(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

fn masaustu_mu(h: HWND) -> bool {
    let kok = unsafe { GetAncestor(h, GA_ROOT) };
    matches!(sinif(kok).as_str(), "Progman" | "WorkerW")
}

fn gonder(ana_h: isize, m: u32, wp: usize, lp: isize) {
    unsafe {
        let _ = PostMessageW(HWND(ana_h as *mut _), m, WPARAM(wp), LPARAM(lp));
    }
}

unsafe extern "system" fn fare_kancasi(kod: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if kod >= 0 {
        let ms = &*(lp.0 as *const MSLLHOOKSTRUCT);
        kanca_olayi(wp.0 as u32, ms.pt);
    }
    CallNextHookEx(HHOOK::default(), kod, wp, lp)
}

fn kanca_olayi(mesaj: u32, p: POINT) {
    // Arayüz yayın yaparken kilit kısa süre tutulur; alınamazsa bu olay atlanır (kanca asla beklemez).
    let Ok(kilit) = KANCA.try_lock() else { return };
    let Some(k) = kilit.as_ref() else { return };
    let v = V::new(p.x as f64, -(p.y as f64));
    let ana_h = k.ana;
    match mesaj {
        WM_MOUSEMOVE => {
            let al = k.harita.icerir(v);
            for &(h, sol, ust, w, hh) in &k.pencereler {
                let icinde = p.x >= sol && p.x < sol + w && p.y >= ust && p.y < ust + hh;
                let gecirgen = !(k.harita.acik && k.harita.tumu) && !(icinde && al);
                let simdiki = unsafe { GetWindowLongPtrW(HWND(h as *mut _), GWL_EXSTYLE) } & WS_EX_TRANSPARENT.0 as isize != 0;
                if simdiki != gecirgen {
                    gonder(ana_h, super::WM_GECIRGENLIK, h as usize, gecirgen as isize);
                }
            }
            if k.harita.elde_ip && SON_IP.with(|s| s.replace((p.x, p.y))) != (p.x, p.y) {
                gonder(ana_h, super::WM_FARE_GENEL, p.x as u32 as usize, p.y as isize);
            }
            let mut iz = IZ.with(|i| i.get());
            if iz.basili && !iz.kontrol_edildi && !iz.bizden {
                let esik = unsafe { GetSystemMetrics(SM_CXDRAG) }.max(4) * 2;
                if (p.x - iz.bas.x).abs() > esik || (p.y - iz.bas.y).abs() > esik {
                    iz.kontrol_edildi = true;
                    if k.harita.acik && (!iz.masaustunden || k.masaustune_ignele) && ole_surukleme_mi(iz.masaustunden) {
                        iz.yakalayici_acildi = true;
                        gonder(ana_h, super::WM_YAKALAYICI_AC, 0, 0);
                    }
                    IZ.with(|i| i.set(iz));
                }
            }
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
            let altindaki = unsafe { WindowFromPoint(p) };
            let kok = unsafe { GetAncestor(altindaki, GA_ROOT) };
            let bizden = k.pencereler.iter().any(|(h, ..)| *h == altindaki.0 as isize || *h == kok.0 as isize);
            if mesaj == WM_LBUTTONDOWN {
                IZ.with(|i| {
                    i.set(SuruklemeIzi {
                        basili: true,
                        bas: p,
                        masaustunden: masaustu_mu(altindaki),
                        bizden,
                        kontrol_edildi: false,
                        yakalayici_acildi: false,
                    })
                });
            }
            if k.harita.elde_ip && !k.harita.icerir(v) {
                gonder(ana_h, super::WM_IPI_BIRAK, 0, 0);
            }
        }
        WM_LBUTTONUP => {
            let iz = IZ.with(|i| i.get());
            IZ.with(|i| i.set(SuruklemeIzi::default()));
            if iz.yakalayici_acildi {
                gonder(ana_h, super::WM_SURUKLEME_BITTI, 0, 0);
            }
        }
        _ => {}
    }
}

/// Fare basılı sürüklenirken: gerçekten bir OLE sürüklemesi mi (seçim çerçevesi ya da pencere taşıma değil mi)?
fn ole_surukleme_mi(masaustunden: bool) -> bool {
    unsafe {
        let mut bilgi = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        if GetGUIThreadInfo(0, &mut bilgi).is_ok() {
            if bilgi.flags.0 & GUI_INMOVESIZE.0 != 0 {
                return false;
            }
            let yakalayan = sinif(bilgi.hwndCapture);
            // Masaüstünde seçim çerçevesi çiziliyor (simge sürüklenmiyor).
            if masaustunden && (yakalayan == "SysListView32" || yakalayan == "DirectUIHWND") {
                return false;
            }
        }
    }
    true
}

pub(crate) fn kancalari_kur() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || unsafe {
        let kanca = SetWindowsHookExW(WH_MOUSE_LL, Some(fare_kancasi), super::ornek(), 0);
        let tamam = kanca.is_ok();
        let _ = tx.send((tamam, kanca.as_ref().err().map(|e| format!("{e:?}"))));
        if !tamam {
            return;
        }
        KANCA_IS_PARCACIGI.store(windows::Win32::System::Threading::GetCurrentThreadId(), std::sync::atomic::Ordering::Relaxed);
        let mut m = MSG::default();
        while GetMessageW(&mut m, HWND::default(), 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        if let Ok(h) = kanca {
            let _ = UnhookWindowsHookEx(h);
        }
    });
    match rx.recv_timeout(std::time::Duration::from_secs(3)) {
        Ok((true, _)) => KANCA_VAR.store(true, std::sync::atomic::Ordering::Relaxed),
        Ok((false, hata)) => sistem::gunluk(&format!("Fare kancası kurulamadı: {hata:?}")),
        Err(_) => sistem::gunluk("Fare kancası iş parçacığı yanıt vermedi."),
    }
}

pub(crate) fn kancalari_kaldir() {
    let id = KANCA_IS_PARCACIGI.load(std::sync::atomic::Ordering::Relaxed);
    if id != 0 {
        unsafe {
            let _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0));
        }
    }
}

pub(crate) fn yakalayiciyi_ac() {
    pano(|p| {
        if p.acik {
            p.yakalayici = true;
            p.tumunu_kirlet();
        }
    });
    super::isle();
}

pub(crate) fn yakalayiciyi_kapat() {
    let acikti = pano(|p| {
        let a = p.yakalayici;
        if a {
            p.yakalayici = false;
            p.tumunu_kirlet();
        }
        a
    })
    .unwrap_or(false);
    if acikti {
        super::isle();
    }
}
