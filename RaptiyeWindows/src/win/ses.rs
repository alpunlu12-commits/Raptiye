//! Raptiye seslerini çalar: XAudio2 ile (aynı anda birden fazla ses, ses başına düzey); olmazsa PlaySound.

use std::collections::HashMap;
use std::time::Instant;

use windows::core::{s, w, Interface, HRESULT};
use windows::Win32::Media::Audio::XAudio2::{IXAudio2, IXAudio2MasteringVoice, IXAudio2SourceVoice, XAUDIO2_BUFFER, XAUDIO2_END_OF_STREAM};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::Media::Audio::{PlaySoundW, AudioCategory_GameEffects, SND_ASYNC, SND_MEMORY, SND_NODEFAULT, WAVEFORMATEX, WAVE_FORMAT_PCM};

use crate::ses::{self, SesTuru};

/// XAudio2'yi çalışma anında yükler (exe, XAudio2'nin olmadığı ya da farklı olduğu sistemlerde de açılsın).
unsafe fn xaudio2_ac() -> Option<IXAudio2> {
    type Surum29 = unsafe extern "system" fn(*mut *mut core::ffi::c_void, u32, u32, u32) -> HRESULT;
    type Surum28 = unsafe extern "system" fn(*mut *mut core::ffi::c_void, u32, u32) -> HRESULT;
    let mut ham: *mut core::ffi::c_void = std::ptr::null_mut();
    if let Ok(dll) = LoadLibraryW(w!("xaudio2_9.dll")) {
        if let Some(f) = GetProcAddress(dll, s!("XAudio2CreateWithVersionInfo")) {
            let f: Surum29 = std::mem::transmute(f);
            // XAUDIO2_USE_DEFAULT_PROCESSOR, NTDDI_WIN10_RS5
            if f(&mut ham, 0, 0, 0x0A00_0006).is_ok() && !ham.is_null() {
                return Some(IXAudio2::from_raw(ham));
            }
        }
    }
    if let Ok(dll) = LoadLibraryW(w!("xaudio2_8.dll")) {
        if let Some(f) = GetProcAddress(dll, s!("XAudio2Create")) {
            let f: Surum28 = std::mem::transmute(f);
            // XAudio2 2.8: XAUDIO2_DEFAULT_PROCESSOR = Processor1
            if f(&mut ham, 0, 1).is_ok() && !ham.is_null() {
                return Some(IXAudio2::from_raw(ham));
            }
        }
    }
    None
}

pub(crate) struct SesCalar {
    motor: Option<(IXAudio2, IXAudio2MasteringVoice)>,
    /// (tür, varyant) → 16 bit PCM örnekler (WAV başlığı olmadan) ve tam WAV (PlaySound için).
    sesler: HashMap<(SesTuru, usize), (Vec<u8>, Vec<u8>)>,
    calanlar: Vec<(IXAudio2SourceVoice, Instant, f64)>,
}

impl SesCalar {
    pub fn ac() -> Option<SesCalar> {
        let mut sesler = HashMap::new();
        for tur in SesTuru::HEPSI {
            for v in 0..ses::VARYANT_SAYISI {
                let wav = ses::wav(tur, v);
                let pcm = wav.get(44..).map(|x| x.to_vec()).unwrap_or_default();
                sesler.insert((tur, v), (pcm, wav));
            }
        }
        let motor = unsafe {
            match xaudio2_ac() {
                Some(xa) => {
                    let mut ana: Option<IXAudio2MasteringVoice> = None;
                    match xa.CreateMasteringVoice(&mut ana, 0, 0, 0, windows::core::PCWSTR::null(), None, AudioCategory_GameEffects) {
                        Ok(()) => ana.map(|a| (xa, a)),
                        Err(h) => {
                            super::sistem::gunluk(&format!("XAudio2 ses çıkışı açılamadı ({h:?}); PlaySound kullanılacak."));
                            None
                        }
                    }
                }
                None => {
                    super::sistem::gunluk("XAudio2 bulunamadı; PlaySound kullanılacak.");
                    None
                }
            }
        };
        Some(SesCalar { motor, sesler, calanlar: Vec::new() })
    }

    pub fn cal(&mut self, tur: SesTuru, varyant: usize, duzey: f32) {
        // Biten sesler bırakılır.
        let simdi = Instant::now();
        self.calanlar.retain(|(v, bas, sure)| {
            if simdi.duration_since(*bas).as_secs_f64() > sure + 0.3 {
                unsafe { v.DestroyVoice() };
                false
            } else {
                true
            }
        });
        let Some((pcm, wav)) = self.sesler.get(&(tur, varyant % ses::VARYANT_SAYISI)) else { return };
        let Some((xa, _)) = &self.motor else {
            // Yedek: PlaySound (ses düzeyi WAV'ın kendisinde değil; tek ses çalar).
            unsafe {
                let _ = PlaySoundW(windows::core::PCWSTR(wav.as_ptr() as *const u16), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
            }
            return;
        };
        let bicim = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: ses::ORNEKLEME as u32,
            nAvgBytesPerSec: ses::ORNEKLEME as u32 * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        unsafe {
            let mut kaynak: Option<IXAudio2SourceVoice> = None;
            if xa.CreateSourceVoice(&mut kaynak, &bicim, 0, 2.0, None, None, None).is_err() {
                return;
            }
            let Some(kaynak) = kaynak else { return };
            let tampon = XAUDIO2_BUFFER {
                Flags: XAUDIO2_END_OF_STREAM,
                AudioBytes: pcm.len() as u32,
                pAudioData: pcm.as_ptr(),
                ..Default::default()
            };
            if kaynak.SubmitSourceBuffer(&tampon, None).is_err() {
                kaynak.DestroyVoice();
                return;
            }
            let _ = kaynak.SetVolume(duzey, 0);
            let _ = kaynak.Start(0, 0);
            let sure = pcm.len() as f64 / 2.0 / ses::ORNEKLEME;
            self.calanlar.push((kaynak, simdi, sure));
        }
    }
}
