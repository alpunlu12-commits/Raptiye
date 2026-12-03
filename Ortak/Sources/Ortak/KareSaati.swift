import AppKit
import QuartzCore

/// Ekranın yenilenmesine bağlı animasyon saati (`CADisplayLink`).
/// Durdurulduğunda hiç işlemci kullanmaz.
@MainActor
public final class KareSaati: NSObject {
    private var baglanti: CADisplayLink?
    private var sonZaman: CFTimeInterval = 0

    /// Her karede geçen süreyle (saniye) çağrılır.
    public var tik: ((CFTimeInterval) -> Void)?

    public init(gorunum: NSView, enFazlaKare: Float = 60) {
        super.init()
        let baglanti = gorunum.displayLink(target: self, selector: #selector(adim(_:)))
        baglanti.preferredFrameRateRange = CAFrameRateRange(minimum: 30, maximum: enFazlaKare, preferred: enFazlaKare)
        baglanti.isPaused = true
        baglanti.add(to: .main, forMode: .common)
        self.baglanti = baglanti
    }

    public var calisiyor: Bool {
        get { !(baglanti?.isPaused ?? true) }
        set {
            guard newValue != calisiyor else { return }
            if newValue { sonZaman = 0 }
            baglanti?.isPaused = !newValue
        }
    }

    /// Bağlantı hedefini güçlü tuttuğu için iş bitince mutlaka çağrılmalı.
    public func birak() {
        baglanti?.invalidate()
        baglanti = nil
    }

    @objc private func adim(_ baglanti: CADisplayLink) {
        let simdi = baglanti.timestamp
        let gecen = sonZaman == 0 ? 1.0 / 60.0 : min(1.0 / 20.0, simdi - sonZaman)
        sonZaman = simdi
        tik?(gecen)
    }
}

/// Kritik sönümlü yay: bir değeri hedefe yumuşakça yaklaştırır.
public struct Yay {
    public var deger: CGFloat
    public var hiz: CGFloat = 0
    /// Ne kadar hızlı toparlandığı (yaklaşık 1/saniye).
    public var sertlik: CGFloat

    public init(_ deger: CGFloat, sertlik: CGFloat = 12) {
        self.deger = deger
        self.sertlik = sertlik
    }

    public mutating func adim(hedef: CGFloat, gecen: CGFloat) {
        let w = sertlik
        let fark = deger - hedef
        let ivme = -w * w * fark - 2 * w * hiz
        hiz += ivme * gecen
        deger += hiz * gecen
    }

    public func durdu(hedef: CGFloat, esik: CGFloat = 0.05) -> Bool {
        abs(deger - hedef) < esik && abs(hiz) < esik
    }
}
