# Raptiye 📌

Masaüstünü bir anda **mantar panoya** çeviren küçük bir uygulama. Notlarını, fotoğraflarını, dosyalarını ve
bağlantılarını masaüstüne raptiyeyle iğnelersin. **macOS** ve **Windows** için.

![Raptiye panosu](docs/onizleme.jpg)

## Neler yapabiliyor

- **Mantar pano:** açınca masaüstü mantar panoya dönüşür. Masaüstü simgeleri ve pencereler her zamanki gibi çalışır.
- **İğneleme:** dosya, fotoğraf, yazı ya da bağlantıyı masaüstüne sürükleyip bırakınca panoya iğnelenir. Fotoğraflar polaroid olur, şeffaf PNG'ler çıkartma gibi yapışır.
- **Malzeme kutusu:** sağ altta raptiye, üç boy not kağıdı, çizgili yaprak, polaroid, ip makarası ve kıskaç var.
- **Fizik ve ses:** kartlar raptiyeden sarkar, tutup bırakınca gerçekçi sallanır. Raptiyenin batma sesi koddan sentezlenir.
- **Raptiye sökme:** raptiyenin tam üstüne çift tıklayınca raptiye sökülür, kart düşer.
- **Boyutlandırma:** köşeden sürükleyerek. Mac'te ⌘ ile boyut, ⌥ ile en-boy oranı; Windows'ta Ctrl ve Alt.
- **İp:** raptiyeler arasına dedektif panosu gibi ip gerilir. Mac'te ⌥, Windows'ta Alt basılıyken raptiyeden sürüklenir.
- **Yapılacaklar:** notta "1. süt  2. ekmek" diye yazınca tıklanabilir yapılacaklar listesine döner.
- **Yaprak takvim:** eski usul bir takvim; her gece yaprağı kendiliğinden kopar. Hicrî tarih, resmî tatiller, güneş saatleri ve günün sözü yazar.
- **Buzdolabı modu:** pano buzdolabı kapısına döner; raptiyeler Kız Kulesi, Galata, nazar, şehir plakası gibi hatıra mıknatıslarına dönüşür.

Bütün görseller (mantar dokusu, raptiyeler, kartlar, mıknatıslar, takvim) koddan çizilir; hazır resim kullanılmaz.

## Klasörler

| Klasör | Ne var |
|---|---|
| `Raptiye/` | macOS uygulaması (Swift, AppKit; macOS 14+) |
| `Ortak/` | Mac uygulamasının kullandığı ortak Swift paketi (menü çubuğu, ayarlar, pencere katmanları) |
| `RaptiyeWindows/` | Windows uygulaması (Rust; Windows 10/11, tek exe) |

Windows sürümü, Mac sürümünün birebir karşılığı olarak Rust'ta yeniden yazıldı. Çizimler Core Graphics'i taklit eden
küçük bir katmanla (`RaptiyeWindows/src/cizim`) taşındı. Sesler Mac'tekiyle bayt bayt aynı; takvim verisi 2019–2076
arasındaki her gün için Mac'tekiyle aynı.

## Derleme

### macOS

Xcode 16 ve macOS 14 gerekir.

```bash
open Raptiye/Raptiye.xcodeproj
```

Proje [XcodeGen](https://github.com/yonaskolb/XcodeGen) ile üretilir. `project.yml` değişirse `Raptiye` klasöründe
`xcodegen generate` çalıştır.

### Windows

[Rust](https://rustup.rs) gerekir. Windows'ta:

```bash
cd RaptiyeWindows
cargo build --release
```

Mac'te ya da Linux'ta Windows için çapraz derleme ([cargo-xwin](https://github.com/rust-cross/cargo-xwin) ile):

```bash
cd RaptiyeWindows
rustup target add x86_64-pc-windows-msvc
cargo xwin build --release --target x86_64-pc-windows-msvc
```

Simge ve manifest `llvm-rc` (ya da Windows'ta `rc.exe`) ile exe'ye gömülür. C çalışma zamanı statik bağlanır, exe tek
başına çalışır. Çizim ve pano mantığı platformdan bağımsızdır; Mac'te denemek için:

```bash
cargo run --example pano_onizleme -- <çıktı klasörü>
```

## Durum

- **macOS:** kullanımda.
- **Windows:** ilk sürüm; henüz geniş çapta denenmedi. Sorun görürsen `%APPDATA%\Raptiye\gunluk.txt` dosyasıyla birlikte bir
  issue aç.

## Lisans

[MIT](LICENSE). Windows sürümüne gömülü fontlar SIL Open Font License ile dağıtılır, bkz.
[`RaptiyeWindows/fontlar/FONTLAR.md`](RaptiyeWindows/fontlar/FONTLAR.md).
