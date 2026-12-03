//! Windows katmanı: tepsi simgesi, her ekran için saydam pano penceresi (kartlar), masaüstü katmanında mantar,
//! sürükle-bırak, ses, klavye. Pano mantığı (`crate::pano`) platformdan bağımsızdır; burası onun isteklerini yürütür.
//!
//! Durum tek iş parçacığındadır (arayüz). Pencere işleyicileri yeniden girişe karşı `try_borrow` kullanır:
//! Win32 çağrıları (SetWindowPos, menüler...) işleyiciyi iç içe çağırabilir.

mod mantar;
mod ortam;
mod pencere;
mod ses;
mod sistem;
mod surukle;
mod tepsi;

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Ole::OleInitialize;
use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::model::{veri_klasoru, PanoDeposu};
use crate::pano::{Istek, Pano};

pub(crate) const WM_KARE: u32 = WM_APP + 1;
pub(crate) const WM_TEPSI: u32 = WM_APP + 2;
pub(crate) const WM_GOSTER: u32 = WM_APP + 3;
pub(crate) const WM_MANTAR_HAZIR: u32 = WM_APP + 4;
pub(crate) const WM_BIRAKILDI: u32 = WM_APP + 5;
pub(crate) const WM_SURUKLEME_KONTROL: u32 = WM_APP + 6;
pub(crate) const WM_SURUKLEME_BITTI: u32 = WM_APP + 7;
pub(crate) const WM_IPI_BIRAK: u32 = WM_APP + 8;
pub(crate) const WM_ISLE: u32 = WM_APP + 9;
pub(crate) const WM_GECIRGENLIK: u32 = WM_APP + 10;
pub(crate) const WM_FARE_GENEL: u32 = WM_APP + 11;
pub(crate) const WM_YAKALAYICI_AC: u32 = WM_APP + 12;

pub(crate) const ZAMAN_DAKIKA: usize = 1;
pub(crate) const ZAMAN_KAYIT: usize = 2;
pub(crate) const ZAMAN_YAKALAYICI: usize = 3;
pub(crate) const ZAMAN_GIZLE: usize = 4;
pub(crate) const ZAMAN_EKRAN: usize = 5;

thread_local! {
    static PANO: RefCell<Option<Pano>> = const { RefCell::new(None) };
    static UYG: RefCell<Option<Uygulama>> = const { RefCell::new(None) };
    /// Pano pencereleri en altta tutulsun mu (not yazılırken hayır).
    pub(crate) static ALTTA_TUT: Cell<bool> = const { Cell::new(true) };
    static ISLENIYOR: Cell<bool> = const { Cell::new(false) };
}

pub(crate) static ANA_PENCERE: AtomicIsize = AtomicIsize::new(0);

/// Panoyu (yeniden girişe karşı güvenli) kullanır; meşgulse `None`.
pub(crate) fn pano<R>(f: impl FnOnce(&mut Pano) -> R) -> Option<R> {
    PANO.with(|p| match p.try_borrow_mut() {
        Ok(mut g) => g.as_mut().map(f),
        Err(_) => None,
    })
}

/// Panoyu yalnızca okur.
pub(crate) fn pano_oku<R>(f: impl FnOnce(&Pano) -> R) -> Option<R> {
    PANO.with(|p| match p.try_borrow() {
        Ok(g) => g.as_ref().map(f),
        Err(_) => None,
    })
}

pub(crate) fn uyg<R>(f: impl FnOnce(&mut Uygulama) -> R) -> Option<R> {
    UYG.with(|u| match u.try_borrow_mut() {
        Ok(mut g) => g.as_mut().map(f),
        Err(_) => None,
    })
}

pub(crate) fn ana() -> HWND {
    HWND(ANA_PENCERE.load(Ordering::Relaxed) as *mut _)
}

pub(crate) fn ornek() -> HINSTANCE {
    unsafe { GetModuleHandleW(None).map(|m| HINSTANCE(m.0)).unwrap_or_default() }
}

pub(crate) fn genis(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Platformun durumu.
pub(crate) struct Uygulama {
    pub pencereler: Vec<pencere::PanoPenceresi>,
    pub mantar: mantar::MantarKatmani,
    pub ses: Option<ses::SesCalar>,
    pub ekranlar: std::rc::Rc<RefCell<Vec<crate::pano::Ekran>>>,
    pub son_kare: Instant,
    pub saat: Arc<Saat>,
    /// Not yazılırken klavyeyi alan pencere ve ondan önce öndeki pencere.
    pub klavye: Option<(HWND, HWND)>,
}

/// Animasyon saati: ekran tazelenmesine (DwmFlush) bağlı, ana pencereye kare iletisi gönderir.
pub(crate) struct Saat {
    calis: Mutex<bool>,
    uyar: Condvar,
    bekliyor: AtomicBool,
}

impl Saat {
    fn baslat() -> Arc<Saat> {
        let s = Arc::new(Saat { calis: Mutex::new(false), uyar: Condvar::new(), bekliyor: AtomicBool::new(false) });
        let s2 = s.clone();
        std::thread::spawn(move || loop {
            {
                let mut c = s2.calis.lock().unwrap();
                while !*c {
                    c = s2.uyar.wait(c).unwrap();
                }
            }
            if unsafe { DwmFlush() }.is_err() {
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
            if !s2.bekliyor.swap(true, Ordering::AcqRel) {
                unsafe {
                    let _ = PostMessageW(ana(), WM_KARE, WPARAM(0), LPARAM(0));
                }
            }
        });
        s
    }
    pub fn calistir(&self, evet: bool) {
        let mut c = self.calis.lock().unwrap();
        if *c != evet {
            *c = evet;
            self.uyar.notify_all();
        }
    }
}

pub fn calistir() {
    sistem::hata_kancasi_kur();
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    // Tek örnek: ikinci açılış, açık olana "panoyu göster" der ve çıkar.
    if !sistem::tek_ornek() {
        unsafe {
            if let Ok(h) = FindWindowW(w!("RaptiyeAnaPencere"), PCWSTR::null()) {
                let _ = PostMessageW(h, WM_GOSTER, WPARAM(0), LPARAM(0));
            }
        }
        return;
    }
    unsafe {
        let _ = OleInitialize(None);
    }
    sistem::gunluk(&format!("Raptiye açılıyor. {}", sistem::windows_surumu()));
    mantar::eski_duvar_kagidini_geri_yukle();
    sinif_kaydet();
    let ana_h = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("RaptiyeAnaPencere"),
            w!("Raptiye"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            HWND::default(),
            HMENU::default(),
            ornek(),
            None,
        )
    }
    .expect("ana pencere");
    ANA_PENCERE.store(ana_h.0 as isize, Ordering::Relaxed);

    let ekranlar = std::rc::Rc::new(RefCell::new(ortam::ekranlari_oku()));
    sistem::gunluk(&format!("Ekranlar: {:?}", ekranlar.borrow()));
    let depo = PanoDeposu::ac(veri_klasoru());
    let acilista = depo.ayarlar.acilista_goster;
    let pano_ = Pano::new(depo, Box::new(ortam::WinOrtam { ekranlar: ekranlar.clone() }));
    PANO.with(|p| *p.borrow_mut() = Some(pano_));
    UYG.with(|u| {
        *u.borrow_mut() = Some(Uygulama {
            pencereler: Vec::new(),
            mantar: mantar::MantarKatmani::default(),
            ses: ses::SesCalar::ac(),
            ekranlar,
            son_kare: Instant::now(),
            saat: Saat::baslat(),
            klavye: None,
        })
    });
    pencere::pencereleri_kur();
    tepsi::ekle();
    surukle::kancalari_kur();
    unsafe {
        SetTimer(ana_h, ZAMAN_DAKIKA, 60_000, None);
        SetTimer(ana_h, ZAMAN_KAYIT, 1_000, None);
    }
    if acilista {
        pano(|p| p.goster(true));
        isle();
    }
    unsafe {
        let mut m = MSG::default();
        while GetMessageW(&mut m, HWND::default(), 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    kapanis();
}

/// Çıkarken: pano kaydedilir, mantar ve duvar kağıdı eski haline döner, tepsi simgesi kalkar.
pub(crate) fn kapanis() {
    pano(|p| p.depo.kaydet());
    mantar::hepsini_kaldir();
    tepsi::kaldir();
    surukle::kancalari_kaldir();
}

fn sinif_kaydet() {
    unsafe {
        let imlec = LoadCursorW(HINSTANCE::default(), IDC_ARROW).unwrap_or_default();
        let ana = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(ana_islem),
            hInstance: ornek(),
            hCursor: imlec,
            lpszClassName: w!("RaptiyeAnaPencere"),
            ..Default::default()
        };
        RegisterClassExW(&ana);
        let pano_sinifi = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(pencere::pano_islem),
            hInstance: ornek(),
            hCursor: imlec,
            lpszClassName: w!("RaptiyePano"),
            ..Default::default()
        };
        RegisterClassExW(&pano_sinifi);
        let mantar_sinifi = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(mantar::mantar_islem),
            hInstance: ornek(),
            hCursor: imlec,
            lpszClassName: w!("RaptiyeMantar"),
            ..Default::default()
        };
        RegisterClassExW(&mantar_sinifi);
    }
}

/// Panonun istekleri yürütülür, kirli alanlar çizilir, animasyon gerekiyorsa saat çalıştırılır.
/// İç içe çağrılırsa (menü açıkken gelen iletiler) yalnızca çizer.
pub(crate) fn isle() {
    if ISLENIYOR.with(|i| i.replace(true)) {
        pencere::kirlileri_ciz();
        return;
    }
    for _ in 0..20 {
        let istekler = pano(|p| std::mem::take(&mut p.istekler)).unwrap_or_default();
        if istekler.is_empty() {
            break;
        }
        for i in istekler {
            istek_yurut(i);
        }
    }
    pencere::kirlileri_ciz();
    pencere::gecirgenligi_guncelle(None);
    surukle::yayinla();
    if pano_oku(|p| p.canli_mi()).unwrap_or(false) {
        uyg(|u| {
            if !*u.saat.calis.lock().unwrap() {
                u.son_kare = Instant::now();
            }
            u.saat.calistir(true)
        });
    }
    ISLENIYOR.with(|i| i.set(false));
}

fn istek_yurut(i: Istek) {
    match i {
        Istek::Ses { tur, varyant, duzey } => {
            uyg(|u| {
                if let Some(s) = &mut u.ses {
                    s.cal(tur, varyant, duzey);
                }
            });
        }
        Istek::Ac(hedef) => sistem::ac(&hedef),
        Istek::KlasordeGoster(yol) => sistem::klasorde_goster(&yol),
        Istek::Kopyala(m) => sistem::panoya_kopyala(&m),
        Istek::Menu { ogeler, nokta } => {
            let secim = tepsi::menu_goster(&ogeler, Some(nokta));
            pano(|p| p.menu_secildi(secim));
        }
        Istek::FotografSec { nokta } => {
            let yollar = sistem::fotograf_sec();
            if !yollar.is_empty() {
                pano(|p| p.fotograflar_secildi(nokta, yollar));
            }
        }
        Istek::Sor { baslik, mesaj, evet, hayir, komut } => {
            let cevap = sistem::sor(&baslik, &mesaj, &evet, &hayir);
            pano(|p| p.soru_cevaplandi(komut, cevap));
        }
        Istek::KlavyeAl(al) => pencere::klavye(al),
        Istek::TakvimAc => sistem::ac("outlookcal:"),
        Istek::ArkaPlanGoster { animasyonlu } => {
            unsafe {
                let _ = KillTimer(ana(), ZAMAN_GIZLE);
            }
            pencere::goster(true);
            mantar::goster(animasyonlu);
        }
        Istek::ArkaPlanGizle { animasyonlu } => {
            mantar::gizle(animasyonlu);
            unsafe {
                SetTimer(ana(), ZAMAN_GIZLE, if animasyonlu { 700 } else { 300 }, None);
            }
        }
        Istek::ArkaPlanYenile => mantar::yenile(),
        Istek::PanoyuAc => {}
    }
}

fn kare() {
    let dt = uyg(|u| {
        u.saat.bekliyor.store(false, Ordering::Release);
        let simdi = Instant::now();
        let dt = simdi.duration_since(u.son_kare).as_secs_f64();
        u.son_kare = simdi;
        dt
    })
    .unwrap_or(1.0 / 60.0);
    let devam = pano(|p| p.tik(dt.min(0.1))).unwrap_or(true);
    mantar::kare(dt);
    let mantar_suruyor = mantar::animasyon_suruyor();
    isle();
    if !devam && !mantar_suruyor {
        uyg(|u| u.saat.calistir(false));
    }
}

pub(crate) fn animasyonu_baslat() {
    uyg(|u| {
        if !*u.saat.calis.lock().unwrap() {
            u.son_kare = Instant::now();
        }
        u.saat.calistir(true)
    });
}

/// Ekranlar değişti: pencereler, mantar ve kartlar yeni düzene göre kurulur.
pub(crate) fn ekranlar_degisti() {
    let yeni = ortam::ekranlari_oku();
    sistem::gunluk(&format!("Ekranlar değişti: {yeni:?}"));
    uyg(|u| *u.ekranlar.borrow_mut() = yeni);
    pencere::pencereleri_kur();
    pano(|p| p.ekranlar_degisti());
    if pano_oku(|p| p.acik).unwrap_or(false) {
        pencere::goster(true);
        mantar::yenile();
    }
    isle();
}

unsafe extern "system" fn ana_islem(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    static GOREV_CUBUGU: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    let gorev_cubugu = *GOREV_CUBUGU.get_or_init(|| RegisterWindowMessageW(w!("TaskbarCreated")));
    match m {
        WM_KARE => {
            kare();
            LRESULT(0)
        }
        WM_TEPSI => {
            let olay = (lp.0 & 0xFFFF) as u32;
            if olay == WM_LBUTTONUP || olay == WM_RBUTTONUP || olay == WM_CONTEXTMENU {
                tepsi::tepsi_menusu();
                isle();
            }
            LRESULT(0)
        }
        WM_GOSTER => {
            pano(|p| p.goster(true));
            isle();
            LRESULT(0)
        }
        WM_MANTAR_HAZIR => {
            mantar::hazir();
            isle();
            LRESULT(0)
        }
        WM_BIRAKILDI => {
            surukle::birakilanlari_isle();
            isle();
            LRESULT(0)
        }
        WM_YAKALAYICI_AC | WM_SURUKLEME_KONTROL => {
            surukle::yakalayiciyi_ac();
            LRESULT(0)
        }
        WM_GECIRGENLIK => {
            // Kanca bir değişiklik sezdi: karar panonun güncel durumuna göre burada verilir.
            pencere::gecirgenligi_guncelle(None);
            LRESULT(0)
        }
        WM_FARE_GENEL => {
            let v = crate::pano::V::new(wp.0 as u32 as i32 as f64, -(lp.0 as i32 as f64));
            pano(|p| p.fare_her_yerde(v));
            isle();
            LRESULT(0)
        }
        WM_SURUKLEME_BITTI => {
            SetTimer(h, ZAMAN_YAKALAYICI, 450, None);
            LRESULT(0)
        }
        WM_IPI_BIRAK => {
            pano(|p| p.ipi_birak());
            isle();
            LRESULT(0)
        }
        WM_ISLE => {
            isle();
            LRESULT(0)
        }
        WM_TIMER => {
            match wp.0 {
                ZAMAN_DAKIKA => {
                    pano(|p| p.dakika());
                    isle();
                }
                ZAMAN_KAYIT => {
                    pano(|p| {
                        if p.depo.kirli {
                            p.depo.kaydet();
                        }
                    });
                }
                ZAMAN_YAKALAYICI => {
                    let _ = KillTimer(h, ZAMAN_YAKALAYICI);
                    surukle::yakalayiciyi_kapat();
                    isle();
                }
                ZAMAN_GIZLE => {
                    let _ = KillTimer(h, ZAMAN_GIZLE);
                    if !pano_oku(|p| p.acik).unwrap_or(true) {
                        pencere::goster(false);
                    }
                }
                ZAMAN_EKRAN => {
                    let _ = KillTimer(h, ZAMAN_EKRAN);
                    ekranlar_degisti();
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_DISPLAYCHANGE | WM_DPICHANGED => {
            SetTimer(h, ZAMAN_EKRAN, 600, None);
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            if wp.0 as u32 == SPI_SETWORKAREA.0 {
                SetTimer(h, ZAMAN_EKRAN, 600, None);
            }
            LRESULT(0)
        }
        WM_TIMECHANGE => {
            pano(|p| p.dakika());
            isle();
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            // Uyanınca takvim yaprağı kopsun.
            pano(|p| p.dakika());
            isle();
            LRESULT(1)
        }
        WM_ENDSESSION => {
            if wp.0 != 0 {
                kapanis();
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ if m == gorev_cubugu && gorev_cubugu != 0 => {
            // Gezgin yeniden başladı: tepsi simgesi ve masaüstü katmanı yeniden kurulur.
            sistem::gunluk("Gezgin yeniden başladı.");
            tepsi::ekle();
            mantar::yeniden_kur();
            LRESULT(0)
        }
        _ => DefWindowProcW(h, m, wp, lp),
    }
}

/// Uygulamadan çıkış (tepsi menüsünden).
pub(crate) fn cik() {
    pano(|p| {
        p.duzenlemeyi_bitir();
        p.depo.kaydet();
    });
    unsafe {
        let _ = DestroyWindow(ana());
    }
}
