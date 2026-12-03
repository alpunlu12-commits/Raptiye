import AppKit
import Ortak

/// Masaüstünün arka planını kaplayan mantar levha: Canlı Duvar'ın videosunun üstünde,
/// masaüstü ikonlarının altında. Tıklamaları geçirir, Finder her zamanki gibi çalışır.
@MainActor
final class MantarPenceresi: MasaustuPenceresi {
    let gorunum: MantarGorunumu

    init(ekran: NSScreen) {
        gorunum = MantarGorunumu(frame: NSRect(origin: .zero, size: ekran.frame.size))
        super.init(cerceve: ekran.frame, katman: .duvarKagidi)
        level = NSWindow.Level(rawValue: level.rawValue + 1)
        contentView = gorunum
    }
}

@MainActor
final class MantarGorunumu: NSView {
    /// Mantar (çerçevesiyle birlikte tek resim); açılıp kapanırken maske bunun üstüne konur.
    let kap = CALayer()

    override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        layer?.addSublayer(kap)
        kap.actions = ["contents": NSNull(), "bounds": NSNull(), "position": NSNull(), "hidden": NSNull(), "mask": NSNull()]
        kap.contentsGravity = .resize
        yerlesim()
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override var isFlipped: Bool { false }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        yerlesim()
    }

    private func yerlesim() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        kap.frame = bounds
        CATransaction.commit()
    }

    func icerik(_ resim: CGImage, olcek: CGFloat) {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        kap.contents = resim
        kap.contentsScale = olcek
        CATransaction.commit()
    }

    private func daire(_ m: CGPoint, _ r: CGFloat) -> CGPath {
        CGPath(ellipseIn: CGRect(x: m.x - r, y: m.y - r, width: 2 * r, height: 2 * r), transform: nil)
    }

    private func enUzak(_ m: CGPoint) -> CGFloat {
        [CGPoint.zero, CGPoint(x: bounds.maxX, y: 0), CGPoint(x: 0, y: bounds.maxY), CGPoint(x: bounds.maxX, y: bounds.maxY)]
            .map { hypot($0.x - m.x, $0.y - m.y) }.max() ?? 0
    }

    /// Mantar, `nokta`dan dışarı doğru büyüyen bir daireyle yayılır; pano yerine otururken hafifçe küçülür.
    func ac(nokta: CGPoint, sure: CFTimeInterval, bitince: @escaping () -> Void) {
        kap.removeAllAnimations()
        let maske = CAShapeLayer()
        maske.frame = kap.bounds
        let bas = daire(nokta, 1)
        let son = daire(nokta, enUzak(nokta) + 4)
        maske.path = son
        kap.mask = maske
        CATransaction.begin()
        CATransaction.setCompletionBlock { [weak self] in
            if self?.kap.mask === maske { self?.kap.mask = nil }
            bitince()
        }
        let yayil = CABasicAnimation(keyPath: "path")
        yayil.fromValue = bas
        yayil.toValue = son
        yayil.duration = sure
        yayil.timingFunction = CAMediaTimingFunction(controlPoints: 0.55, 0, 0.25, 1)
        maske.add(yayil, forKey: "yayil")
        let otur = CABasicAnimation(keyPath: "transform.scale")
        otur.fromValue = 1.03
        otur.toValue = 1
        otur.duration = sure * 1.15
        otur.timingFunction = CAMediaTimingFunction(name: .easeOut)
        kap.add(otur, forKey: "otur")
        CATransaction.commit()
    }

    /// Mantar, `nokta`ya doğru küçülen bir daireyle kaybolur.
    func kapat(nokta: CGPoint, sure: CFTimeInterval, bitince: @escaping () -> Void) {
        kap.removeAllAnimations()
        let maske = CAShapeLayer()
        maske.frame = kap.bounds
        let bas = daire(nokta, enUzak(nokta) + 4)
        let son = daire(nokta, 0.5)
        maske.path = son
        kap.mask = maske
        CATransaction.begin()
        CATransaction.setCompletionBlock(bitince)
        let kucul = CABasicAnimation(keyPath: "path")
        kucul.fromValue = bas
        kucul.toValue = son
        kucul.duration = sure
        kucul.timingFunction = CAMediaTimingFunction(controlPoints: 0.5, 0, 0.75, 1)
        maske.add(kucul, forKey: "kucul")
        CATransaction.commit()
    }

    func maskesiz() {
        kap.removeAllAnimations()
        kap.mask = nil
    }
}

/// Her ekran için bir mantar penceresi. Doku ekran boyunda bir kez üretilir (arka planda) ve saklanır.
@MainActor
final class MantarArkaPlan {
    private let ayarlar: RaptiyeAyarlari
    private var yonetici: EkranYoneticisi<MantarPenceresi>?
    /// Ekran boyu + ölçek + ton + çerçeve → resim. Sadece bağlı ekranlarınki tutulur.
    private var dokular: [String: CGImage] = [:]
    private(set) var acik = false
    /// Her göster/gizle çağrısında artar; eski tamamlanmalar yok sayılır.
    private var nesil = 0

    init(ayarlar: RaptiyeAyarlari) {
        self.ayarlar = ayarlar
    }

    private func kur() -> EkranYoneticisi<MantarPenceresi> {
        if let yonetici { return yonetici }
        let yeni = EkranYoneticisi<MantarPenceresi>(
            olustur: { ekran in MantarPenceresi(ekran: ekran) },
            guncelle: { pencere, ekran in pencere.setFrame(ekran.frame, display: false) }
        )
        // Ekran takılıp çıkarılınca ya da çözünürlük değişince doku yeniden hazırlanır.
        yeni.esitlendi = { [weak self] in
            guard let self, self.acik, let yonetici = self.yonetici else { return }
            let pencereler = Array(yonetici.pencereler.values)
            self.hazirla(pencereler) { [weak self] in
                guard let self, self.acik else { return }
                for p in pencereler {
                    p.gorunum.maskesiz()
                    p.orderFront(nil)
                }
            }
        }
        yonetici = yeni
        return yeni
    }

    func goster(animasyonlu: Bool, nokta: CGPoint?, bitince: @escaping () -> Void) {
        nesil += 1
        let benim = nesil
        acik = true
        let yonetici = kur()
        if yonetici.calisiyor { yonetici.esitle() } else { yonetici.baslat() }
        let pencereler = Array(yonetici.pencereler.values)
        guard !pencereler.isEmpty else { bitince(); return }
        hazirla(pencereler) { [weak self] in
            guard let self, self.nesil == benim, self.acik else { return }
            var kalan = pencereler.count
            for p in pencereler {
                p.gorunum.maskesiz()
                p.orderFront(nil)
                if animasyonlu {
                    let n = nokta ?? CGPoint(x: p.frame.midX, y: p.frame.midY)
                    let yerel = CGPoint(x: min(max(n.x, p.frame.minX), p.frame.maxX) - p.frame.minX,
                                        y: min(max(n.y, p.frame.minY), p.frame.maxY) - p.frame.minY)
                    p.gorunum.ac(nokta: yerel, sure: 0.9) {
                        kalan -= 1
                        if kalan == 0 { bitince() }
                    }
                }
            }
            if !animasyonlu { bitince() }
        }
    }

    func gizle(animasyonlu: Bool, nokta: CGPoint?) {
        nesil += 1
        let benim = nesil
        acik = false
        guard let yonetici else { return }
        for p in yonetici.pencereler.values where p.isVisible {
            guard animasyonlu else { p.orderOut(nil); continue }
            let n = nokta ?? CGPoint(x: p.frame.midX, y: p.frame.midY)
            let yerel = CGPoint(x: min(max(n.x, p.frame.minX), p.frame.maxX) - p.frame.minX,
                                y: min(max(n.y, p.frame.minY), p.frame.maxY) - p.frame.minY)
            p.gorunum.kapat(nokta: yerel, sure: 0.55) { [weak self, weak p] in
                guard let self, self.nesil == benim else { return }
                p?.orderOut(nil)
            }
        }
    }

    /// Mantar rengi ya da çerçeve ayarı değişince dokular yeniden üretilir.
    func yenidenCiz() {
        dokular.removeAll()
        guard acik, let yonetici else { return }
        hazirla(Array(yonetici.pencereler.values)) {}
    }

    /// Pencerelerin dokusunu hazırlar; saklanmış olan hemen, olmayan arka planda üretilir.
    private func hazirla(_ pencereler: [MantarPenceresi], bitince: @escaping () -> Void) {
        var kalan = pencereler.count
        guard kalan > 0 else { bitince(); return }
        let ton = ayarlar.ton.no
        let cerceveli = ayarlar.cerceve
        let buzdolabi = ayarlar.tur == .buzdolabi
        let iri = ayarlar.doku == .iri
        var anahtarlar = Set<String>()
        defer {
            // Çıkarılan ekranların ya da eski ayarların dokuları bellekte kalmasın.
            if let yonetici, pencereler.count == yonetici.pencereler.count {
                dokular = dokular.filter { anahtarlar.contains($0.key) }
            }
        }
        for p in pencereler {
            let ekran = yonetici?.ekran(icin: p) ?? p.screen
            let boyut = p.frame.size
            let olcek = ekran?.backingScaleFactor ?? 2
            let ust = ekran?.menuCubuguYuksekligi ?? 0
            let anahtar = "\(buzdolabi ? "b" : (iri ? "i" : "m"))\(Int(boyut.width))x\(Int(boyut.height))@\(olcek)#\(ton)" + (cerceveli ? "u\(Int(ust))" : "")
            anahtarlar.insert(anahtar)
            if let doku = dokular[anahtar] {
                p.gorunum.icerik(doku, olcek: olcek)
                kalan -= 1
                if kalan == 0 { bitince() }
                continue
            }
            DispatchQueue.global(qos: .userInitiated).async { [weak self] in
                // Ara resimler (gürültü katmanları) hemen bırakılsın.
                let yeni = autoreleasepool {
                    buzdolabi
                        ? MantarCizici.buzdolabi(boyut: boyut, olcek: olcek, ton: ton, kenarUst: cerceveli ? ust : nil)
                        : MantarCizici.mantar(boyut: boyut, olcek: olcek, ton: ton, cerceveUst: cerceveli ? ust : nil, iri: iri)
                }
                DispatchQueue.main.async {
                    MainActor.assumeIsolated {
                        guard let self else { return }
                        self.dokular[anahtar] = yeni
                        p.gorunum.icerik(yeni, olcek: olcek)
                        kalan -= 1
                        if kalan == 0 { bitince() }
                    }
                }
            }
        }
    }
}
