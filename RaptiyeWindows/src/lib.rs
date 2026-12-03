//! Raptiye (Windows): masaüstünü mantar panoya çeviren uygulama. Mac sürümünün (Swift/AppKit) Rust karşılığı.
//! Çizim, model, fizik ve ses platformdan bağımsızdır (Mac'te önizleme ve testlerle denetlenir);
//! pencereler, tepsi simgesi ve sürükle-bırak `win` modülündedir.

pub mod cizim;
pub mod model;
pub mod ses;
pub mod takvim;
pub mod pano;
#[cfg(windows)]
pub mod win;
