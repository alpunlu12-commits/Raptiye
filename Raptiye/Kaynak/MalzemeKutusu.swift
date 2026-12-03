import AppKit
import Ortak

/// Rafın görünümü: sadece raf ve üstündekiler tıklanır, çevresindeki boşluk tıklamaları geçirir.
@MainActor
final class MalzemeGorunumu: NSView {
    let raf = CALayer()
    let ipucuZemin = CALayer()
    let ipucu = CATextLayer()
    var rafAlani = CGRect.zero

    var basildi: ((NSEvent) -> Void)?
    var suruklendi: ((NSEvent) -> Void)?
    var birakildi: ((NSEvent) -> Void)?

    override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        for k in [raf, ipucuZemin, ipucu] { k.actions = ["contents": NSNull(), "bounds": NSNull(), "position": NSNull(), "string": NSNull()] }
        layer?.addSublayer(raf)
        ipucuZemin.backgroundColor = CGColor(gray: 0.1, alpha: 0.82)
        ipucuZemin.cornerRadius = 9
        ipucuZemin.opacity = 0
        layer?.addSublayer(ipucuZemin)
        ipucu.fontSize = 12.5
        ipucu.font = NSFont.systemFont(ofSize: 12.5, weight: .medium)
        ipucu.foregroundColor = CGColor(gray: 1, alpha: 1)
        ipucu.alignmentMode = .center
        ipucu.truncationMode = .end
        ipucuZemin.addSublayer(ipucu)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override var isFlipped: Bool { false }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    override func hitTest(_ point: NSPoint) -> NSView? {
        rafAlani.contains(convert(point, from: superview)) ? self : nil
    }

    override func mouseDown(with event: NSEvent) { basildi?(event) }
    override func mouseDragged(with event: NSEvent) { suruklendi?(event) }
    override func mouseUp(with event: NSEvent) { birakildi?(event) }
}

/// Panonun sağ altındaki malzeme rafı: raptiye kutusu, üç boy not kağıdı, polaroid, ip makarası, kıskaçlar.
/// Sürüklenenler panoya ya da bir kartın üstüne bırakılır; tıklanınca yakına konur.
@MainActor
final class MalzemeKutusu: NSObject, NSDraggingSource {
    private let panel: KartPaneli
    private let gorunum: MalzemeGorunumu
    private unowned let pano: PanoDenetleyici
    private var resim: CGImage?
    private var rafBoyutu = CGSize(width: 520, height: 104)
    private var bolgeler: [(Malzeme, CGRect)] = []
    private var olcek: CGFloat = 2
    private var basilan: (malzeme: Malzeme, nokta: CGPoint)?
    private var surukleniyor = false
    private var ipucuGorevi: DispatchWorkItem?
    private var ekranGozlemcisi: NSObjectProtocol?
    private let ipucuPayi: CGFloat = 40
    private(set) var ekran: NSScreen?

    init(pano: PanoDenetleyici) {
        self.pano = pano
        // Kartların paneli gibi: sadece rafın çizili yerleri tıklanır, şeffaf boşluklar tıklamayı alttakine geçirir.
        // (ignoresMouseEvents = false yapılsaydı pencerenin tamamı, şeffaf yerleri de, tıklamaları yutardı.)
        panel = KartPaneli()
        panel.level = PencereKatmani.ikonlarinUstu(sira: 3).seviye
        gorunum = MalzemeGorunumu(frame: NSRect(x: 0, y: 0, width: 520, height: 144))
        super.init()
        panel.contentView = gorunum
        gorunum.basildi = { [weak self] in self?.basildi($0) }
        gorunum.suruklendi = { [weak self] in self?.suruklendi($0) }
        gorunum.birakildi = { [weak self] _ in self?.birakildi() }
        yenidenCiz()
        ekranGozlemcisi = NotificationCenter.default.addObserver(
            forName: NSApplication.didChangeScreenParametersNotification, object: nil, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated {
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { self?.yerlestir() }
            }
        }
    }

    func yenidenCiz() {
        olcek = NSScreen.screens.map(\.backingScaleFactor).max() ?? 2
        let r = MantarCizici.malzemeRafi(olcek: olcek, buzdolabi: pano.ayarlar.tur == .buzdolabi)
        resim = r.resim
        rafBoyutu = r.boyut
        bolgeler = r.bolgeler
        let tum = CGSize(width: r.boyut.width, height: r.boyut.height + ipucuPayi)
        panel.setContentSize(tum)
        gorunum.frame = CGRect(origin: .zero, size: tum)
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        gorunum.raf.frame = CGRect(origin: .zero, size: r.boyut)
        gorunum.raf.contents = r.resim
        gorunum.raf.contentsScale = olcek
        CATransaction.commit()
        gorunum.rafAlani = CGRect(x: 0, y: 0, width: r.boyut.width, height: r.boyut.height)
        yerlestir()
    }

    /// Ana ekranın sağ alt köşesi (Dock görünürse üstünde).
    func yerlestir() {
        guard let e = NSScreen.main ?? NSScreen.screens.first else { return }
        ekran = e
        let v = e.visibleFrame
        panel.setFrameOrigin(CGPoint(x: v.maxX - rafBoyutu.width - 10, y: v.minY + 6))
    }

    func goster(animasyonlu: Bool) {
        yerlestir()
        panel.orderFront(nil)
        guard animasyonlu else { return }
        let kay = CABasicAnimation(keyPath: "transform.translation.y")
        kay.fromValue = -rafBoyutu.height - 20
        kay.toValue = 0
        kay.duration = 0.35
        kay.timingFunction = CAMediaTimingFunction(controlPoints: 0.2, 0.9, 0.3, 1)
        gorunum.raf.add(kay, forKey: "gel")
    }

    func gizle() {
        panel.orderOut(nil)
    }

    /// Rafın üstünde kısa bir ipucu gösterir.
    func ipucuGoster(_ yazi: String) {
        ipucuGorevi?.cancel()
        let font = NSFont.systemFont(ofSize: 12.5, weight: .medium)
        let genislik = min(rafBoyutu.width - 20, ceil((yazi as NSString).size(withAttributes: [.font: font]).width) + 28)
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        gorunum.ipucuZemin.frame = CGRect(x: rafBoyutu.width - genislik - 8, y: rafBoyutu.height + 6, width: genislik, height: 26)
        gorunum.ipucu.frame = gorunum.ipucuZemin.bounds.insetBy(dx: 10, dy: 5)
        gorunum.ipucu.string = yazi
        gorunum.ipucu.contentsScale = olcek
        CATransaction.commit()
        gorunum.ipucuZemin.opacity = 1
        let gorev = DispatchWorkItem { [weak self] in
            MainActor.assumeIsolated { self?.gorunum.ipucuZemin.opacity = 0 }
        }
        ipucuGorevi = gorev
        DispatchQueue.main.asyncAfter(deadline: .now() + 2.4, execute: gorev)
    }

    // MARK: - Fare

    private func malzeme(_ p: CGPoint) -> Malzeme? {
        bolgeler.first { $0.1.insetBy(dx: -4, dy: -4).contains(p) }?.0
    }

    private func basildi(_ olay: NSEvent) {
        let p = gorunum.convert(olay.locationInWindow, from: nil)
        guard let m = malzeme(p) else { basilan = nil; return }
        basilan = (m, p)
        surukleniyor = false
    }

    private func suruklendi(_ olay: NSEvent) {
        guard let basilan, !surukleniyor else { return }
        let p = gorunum.convert(olay.locationInWindow, from: nil)
        guard hypot(p.x - basilan.nokta.x, p.y - basilan.nokta.y) > 4 else { return }
        surukleniyor = true
        let oge = NSPasteboardItem()
        oge.setString(basilan.malzeme.rawValue, forType: Malzeme.suruklemeTuru)
        let surukleme = NSDraggingItem(pasteboardWriter: oge)
        let alan = bolgeler.first { $0.0 == basilan.malzeme }?.1 ?? CGRect(x: p.x - 20, y: p.y - 20, width: 40, height: 40)
        surukleme.setDraggingFrame(alan, contents: onizleme(alan))
        let oturum = gorunum.beginDraggingSession(with: [surukleme], event: olay, source: self)
        oturum.animatesToStartingPositionsOnCancelOrFail = true
    }

    private func birakildi() {
        defer { basilan = nil }
        guard let basilan, !surukleniyor else { return }
        pano.malzemeTiklandi(basilan.malzeme)
    }

    /// Sürüklenen malzemenin resmi: rafın o kısmı.
    private func onizleme(_ alan: CGRect) -> NSImage? {
        guard let resim else { return nil }
        let kirp = CGRect(x: alan.minX * olcek, y: (rafBoyutu.height - alan.maxY) * olcek, width: alan.width * olcek, height: alan.height * olcek)
        guard let parca = resim.cropping(to: kirp) else { return nil }
        return NSImage(cgImage: parca, size: alan.size)
    }

    // MARK: - NSDraggingSource

    func draggingSession(_ session: NSDraggingSession, sourceOperationMaskFor context: NSDraggingContext) -> NSDragOperation {
        context == .withinApplication ? .copy : []
    }

    func draggingSession(_ session: NSDraggingSession, willBeginAt screenPoint: NSPoint) {
        pano.yakalayici.icSurukleme(basladi: true)
    }

    func draggingSession(_ session: NSDraggingSession, endedAt screenPoint: NSPoint, operation: NSDragOperation) {
        surukleniyor = false
        pano.yakalayici.icSurukleme(basladi: false)
    }

    #if DEBUG
    var testPencere: Int { panel.windowNumber }
    #endif
}
