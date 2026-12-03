import AppKit
import Ortak

/// Sürüklenen şeyleri kabul eden görünüm. Fotoğraf, dosya, yazı ve bağlantı alır.
@MainActor
final class BirakmaGorunumu: NSView {
    var birakildi: ((NSPasteboard, CGPoint) -> Bool)?
    var uzerinde: ((Bool) -> Void)?
    /// Bırakılınca raptiyenin batacağı yeri gösteren yarı saydam raptiye.
    let hayalet = CALayer()
    var hayaletGoster = true

    static let turler: [NSPasteboard.PasteboardType] = {
        var t: [NSPasteboard.PasteboardType] = [
            .fileURL, .URL, .string, .tiff, .png,
            NSPasteboard.PasteboardType("public.jpeg"), NSPasteboard.PasteboardType("public.heic"),
            NSPasteboard.PasteboardType("public.url-name"), Malzeme.suruklemeTuru,
        ]
        t += NSFilePromiseReceiver.readableDraggedTypes.map { NSPasteboard.PasteboardType($0) }
        return t
    }()

    override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        hayalet.bounds = CGRect(origin: .zero, size: MantarCizici.raptiyeBoyutu)
        hayalet.isHidden = true
        hayalet.opacity = 0.85
        hayalet.transform = CATransform3DMakeScale(1.25, 1.25, 1)
        hayalet.actions = ["position": NSNull(), "hidden": NSNull(), "contents": NSNull()]
        hayalet.zPosition = 5
        layer?.addSublayer(hayalet)
        registerForDraggedTypes(Self.turler)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    func raptiyeyiKur(_ resim: CGImage, olcek: CGFloat) {
        hayalet.contents = resim
        hayalet.contentsScale = olcek
    }

    private func islem(_ s: NSDraggingInfo) -> NSDragOperation {
        let izinli = s.draggingSourceOperationMask
        for o in [NSDragOperation.copy, .link, .generic] where izinli.contains(o) { return o }
        return []
    }

    private func hayaletiTasi(_ s: NSDraggingInfo) {
        guard hayaletGoster else { return }
        hayalet.isHidden = false
        hayalet.position = convert(s.draggingLocation, from: nil)
    }

    override func draggingEntered(_ sender: NSDraggingInfo) -> NSDragOperation {
        uzerinde?(true)
        hayaletiTasi(sender)
        return islem(sender)
    }

    override func draggingUpdated(_ sender: NSDraggingInfo) -> NSDragOperation {
        hayaletiTasi(sender)
        return islem(sender)
    }

    override func draggingExited(_ sender: NSDraggingInfo?) {
        uzerinde?(false)
        hayalet.isHidden = true
    }

    override func draggingEnded(_ sender: NSDraggingInfo) {
        uzerinde?(false)
        hayalet.isHidden = true
    }

    override func prepareForDragOperation(_ sender: NSDraggingInfo) -> Bool { true }

    override func performDragOperation(_ sender: NSDraggingInfo) -> Bool {
        hayalet.isHidden = true
        guard let pencere = window else { return false }
        let nokta = pencere.convertPoint(toScreen: sender.draggingLocation)
        return birakildi?(sender.draggingPasteboard, nokta) ?? false
    }
}

/// Sürükleme sırasında bir ekranı kaplayan, görünmeyecek kadar saydam yakalayıcı.
/// Masaüstü ikonlarının üstünde, normal pencerelerin altındadır; uygulamalara bırakılanlar onlara gider.
@MainActor
final class YakalamaPenceresi: MasaustuPenceresi {
    let gorunum: BirakmaGorunumu

    /// Dışarıdan (Finder, tarayıcı) gelen sürüklemede kartların da üstünde; malzeme kutusundan gelende kartların altında,
    /// böylece kutudan bir kartın üstüne bırakılan ip ya da kıskaç o karta gider.
    static let disSeviye = PencereKatmani.ikonlarinUstu(sira: 7).seviye
    static let icSeviye = PencereKatmani.ikonlarinUstu(sira: 4).seviye

    init(ekran: NSScreen) {
        gorunum = BirakmaGorunumu(frame: NSRect(origin: .zero, size: ekran.frame.size))
        super.init(cerceve: ekran.frame, katman: .ikonlarinUstu(sira: 7))
        ignoresMouseEvents = false
        contentView = gorunum
        // Tamamen saydam pikseller sürüklemeyi yakalamaz; gözle görülmeyecek kadar hafif bir örtü.
        gorunum.layer?.backgroundColor = CGColor(gray: 0, alpha: 0.012)
    }
}

/// Sürüklerken sağ alt köşede beliren mantar cep: pencereler masaüstünü kapatsa da bırakılabilir.
@MainActor
final class CepPenceresi: MasaustuPenceresi {
    let gorunum: BirakmaGorunumu
    let icerik = CALayer()

    init(resim: CGImage, olcek: CGFloat) {
        let boyut = MantarCizici.cepBoyutu
        gorunum = BirakmaGorunumu(frame: NSRect(origin: .zero, size: boyut))
        super.init(cerceve: NSRect(origin: .zero, size: boyut), katman: .herSeyinUstu(sira: 3))
        ignoresMouseEvents = false
        contentView = gorunum
        gorunum.hayaletGoster = false
        icerik.frame = CGRect(origin: .zero, size: boyut)
        icerik.contents = resim
        icerik.contentsScale = olcek
        icerik.actions = ["transform": NSNull(), "contents": NSNull()]
        gorunum.layer?.addSublayer(icerik)
        gorunum.uzerinde = { [weak self] uzerinde in
            guard let self else { return }
            CATransaction.begin()
            CATransaction.setAnimationDuration(0.15)
            self.icerik.setAffineTransform(uzerinde ? CGAffineTransform(scaleX: 1.06, y: 1.06) : .identity)
            CATransaction.commit()
        }
    }
}

/// Bir şeyin sürüklenmeye başladığını fark eder (izin istemeden, sadece fare olaylarını izleyerek)
/// ve yakalayıcıları, gerekirse cebi gösterir. ⌥ ile boş masaüstüne çift tıklamayı da yakalar.
@MainActor
final class SurukleYakalayici {
    var birakildi: ((NSPasteboard, CGPoint, Bool) -> Bool)?
    var ciftTik: ((CGPoint) -> Void)?
    weak var ayarlar: RaptiyeAyarlari?
    var raptiyeResmi: (() -> (CGImage, CGFloat))?

    var etkin = false {
        didSet {
            guard etkin != oldValue else { return }
            if etkin { baslat() } else { durdur() }
        }
    }

    private var izleyiciler: [Any] = []
    private let surukPanosu = NSPasteboard(name: .drag)
    private var baslangicSayaci = 0
    private var surukleme = false
    private var masaustuKaynakli = false
    private var olaySayaci = 0
    private var yakalayicilar: [YakalamaPenceresi] = []
    private var yakalayicilarAcik = false
    private var cep: CepPenceresi?
    private var cepGorunur = false
    private var cepGizleme: DispatchWorkItem?
    private var bekci: Timer?

    private func baslat() {
        let bas = NSEvent.addGlobalMonitorForEvents(matching: .leftMouseDown) { [weak self] olay in
            MainActor.assumeIsolated { self?.basildi(olay) }
        }
        let surukle = NSEvent.addGlobalMonitorForEvents(matching: .leftMouseDragged) { [weak self] _ in
            MainActor.assumeIsolated { self?.suruklendi() }
        }
        let birak = NSEvent.addGlobalMonitorForEvents(matching: .leftMouseUp) { [weak self] _ in
            MainActor.assumeIsolated { self?.birakildiOlayi() }
        }
        izleyiciler = [bas, surukle, birak].compactMap { $0 }
    }

    private func durdur() {
        izleyiciler.forEach(NSEvent.removeMonitor)
        izleyiciler = []
        surukleme = false
        hepsiniGizle(hemen: true)
    }

    // MARK: - Olaylar

    private func basildi(_ olay: NSEvent) {
        // Yeni bir tıklama: süren bir sürükleme yok.
        if !surukleme { hepsiniGizle(hemen: true) }
        baslangicSayaci = surukPanosu.changeCount
        surukleme = false
        olaySayaci = 0
        if olay.clickCount == 2, olay.modifierFlags.contains(.option), ayarlar?.secenekliCiftTik == true {
            let p = NSEvent.mouseLocation
            if Self.masaustundeMi(p) { ciftTik?(p) }
        }
    }

    private func suruklendi() {
        if !surukleme {
            olaySayaci += 1
            guard olaySayaci % 2 == 0, surukPanosu.changeCount != baslangicSayaci else { return }
            surukleme = true
            masaustuKaynakli = Self.masaustundenMi(surukPanosu)
            // Masaüstündeki ikonlar her zamanki gibi taşınsın: onların sürüklenmesini yakalamayız.
            if ayarlar?.masaustuneIgnele == true, !masaustuKaynakli { yakalayicilariGoster() }
            bekciyiKur()
        }
        if yakalayicilarAcik {
            // ⌘ basılıyken bırakılan şey Finder'a gider (ör. dosyayı Masaüstü klasörüne taşımak için).
            let komut = NSEvent.modifierFlags.contains(.command)
            for y in yakalayicilar {
                if komut { if y.isVisible { y.orderOut(nil) } } else if !y.isVisible { y.orderFront(nil) }
            }
        }
        if ayarlar?.cep == true { cepiGuncelle(NSEvent.mouseLocation) }
    }

    private func birakildiOlayi() {
        guard surukleme else { return }
        surukleme = false
        bitince()
    }

    /// Bırakma işlenene kadar kısa bir süre bekleyip yakalayıcıları kaldırır.
    private func bitince() {
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { [weak self] in
            guard let self, !self.surukleme else { return }
            self.hepsiniGizle(hemen: false)
        }
    }

    /// Fare bırakıldığı halde olay kaçtıysa yakalayıcılar açık kalmasın (masaüstü tıklanamaz olurdu).
    /// Yakalayıcılar açıkken fareye bakar: düğme bırakılmış ve sürükleme bitmişse (olay kaçsa bile) hepsini kaldırır.
    /// Yakalayıcılar tıklamaları aldığı için açık kalırlarsa masaüstü tıklanamaz olurdu.
    private func bekciyiKur() {
        bekci?.invalidate()
        var bosKontrol = 0
        bekci = Timer.scheduledTimer(withTimeInterval: 0.3, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self else { return }
                guard NSEvent.pressedMouseButtons & 1 == 0 else {
                    bosKontrol = 0
                    return
                }
                bosKontrol += 1
                if self.surukleme {
                    self.surukleme = false
                    self.bitince()
                } else if bosKontrol >= 3 {
                    self.hepsiniGizle(hemen: false)
                }
            }
        }
    }

    // MARK: - Yakalayıcılar

    /// Malzeme kutusundan sürükleme başladı ya da bitti (kendi sürüklememizi genel izleyici görmez).
    func icSurukleme(basladi: Bool) {
        if basladi {
            yakalayicilariGoster(ic: true)
        } else {
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { [weak self] in
                guard let self, !self.surukleme else { return }
                self.yakalayicilar.forEach { $0.orderOut(nil) }
                self.yakalayicilarAcik = false
            }
        }
    }

    private func yakalayicilariGoster(ic: Bool = false) {
        let ekranlar = NSScreen.screens
        let ayni = yakalayicilar.count == ekranlar.count && zip(yakalayicilar, ekranlar).allSatisfy { $0.frame == $1.frame }
        if !ayni {
            yakalayicilar.forEach { $0.close() }
            yakalayicilar = ekranlar.map { ekran in
                let y = YakalamaPenceresi(ekran: ekran)
                y.gorunum.birakildi = { [weak self] pano, nokta in self?.birakildi?(pano, nokta, false) ?? false }
                if let (resim, olcek) = raptiyeResmi?() { y.gorunum.raptiyeyiKur(resim, olcek: olcek) }
                return y
            }
        }
        for y in yakalayicilar {
            y.level = ic ? YakalamaPenceresi.icSeviye : YakalamaPenceresi.disSeviye
            y.gorunum.hayaletGoster = !ic
            y.orderFront(nil)
        }
        yakalayicilarAcik = true
        bekciyiKur()
    }

    /// Pano türü değişince yakalayıcılar ve cep yeni raptiye/mıknatıs resmiyle yeniden kurulur.
    func yenile() {
        hepsiniGizle(hemen: true)
        yakalayicilar.forEach { $0.close() }
        yakalayicilar = []
        cep?.close()
        cep = nil
    }

    private func hepsiniGizle(hemen: Bool) {
        bekci?.invalidate()
        bekci = nil
        yakalayicilar.forEach { $0.orderOut(nil) }
        yakalayicilarAcik = false
        if cepGorunur { cepiGizle(hemen: hemen) }
    }

    // MARK: - Cep

    private func cepiGuncelle(_ m: CGPoint) {
        guard let ekran = NSScreen.screens.first(where: { $0.frame.contains(m) }) else { return }
        let bolge = CGRect(x: ekran.frame.maxX - 330, y: ekran.frame.minY, width: 330, height: 270)
        if bolge.contains(m) {
            cepiGoster(ekran)
        } else if cepGorunur, !(cep?.frame.contains(m) ?? false), cepGizleme == nil {
            let gorev = DispatchWorkItem { [weak self] in
                MainActor.assumeIsolated {
                    self?.cepGizleme = nil
                    self?.cepiGizle(hemen: false)
                }
            }
            cepGizleme = gorev
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.45, execute: gorev)
        }
    }

    private func cepiGoster(_ ekran: NSScreen) {
        cepGizleme?.cancel()
        cepGizleme = nil
        let olcek = ekran.backingScaleFactor
        if cep == nil {
            let yeni = CepPenceresi(resim: MantarCizici.cep(olcek: olcek, buzdolabi: ayarlar?.tur == .buzdolabi), olcek: olcek)
            yeni.gorunum.birakildi = { [weak self] pano, nokta in self?.birakildi?(pano, nokta, true) ?? false }
            cep = yeni
        }
        guard let cep else { return }
        let b = MantarCizici.cepBoyutu
        let hedef = NSRect(x: ekran.visibleFrame.maxX - b.width - 12, y: ekran.visibleFrame.minY + 12, width: b.width, height: b.height)
        if cepGorunur && cep.frame == hedef { return }
        cep.setFrame(hedef, display: false)
        cep.orderFront(nil)
        cepGorunur = true
        let kay = CABasicAnimation(keyPath: "transform.translation.x")
        kay.fromValue = b.width + 20
        kay.toValue = 0
        kay.duration = 0.24
        kay.timingFunction = CAMediaTimingFunction(controlPoints: 0.2, 0.9, 0.3, 1.1)
        cep.icerik.add(kay, forKey: "kay")
    }

    private func cepiGizle(hemen: Bool) {
        cepGizleme?.cancel()
        cepGizleme = nil
        guard let cep, cepGorunur else { return }
        cepGorunur = false
        guard !hemen else { cep.orderOut(nil); return }
        CATransaction.begin()
        CATransaction.setCompletionBlock { [weak self, weak cep] in
            guard let self, !self.cepGorunur else { return }
            cep?.orderOut(nil)
            cep?.icerik.removeAllAnimations()
        }
        let kay = CABasicAnimation(keyPath: "transform.translation.x")
        kay.fromValue = 0
        kay.toValue = MantarCizici.cepBoyutu.width + 20
        kay.duration = 0.2
        kay.timingFunction = CAMediaTimingFunction(name: .easeIn)
        kay.fillMode = .forwards
        kay.isRemovedOnCompletion = false
        cep.icerik.add(kay, forKey: "kay")
        CATransaction.commit()
    }

    // MARK: - Yardımcılar

    /// Sürüklenenlerin hepsi masaüstündeki dosyalar mı (ikonları yeniden dizmek)?
    static func masaustundenMi(_ pano: NSPasteboard) -> Bool {
        guard let urller = pano.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL],
              !urller.isEmpty else { return false }
        let masaustu = FileManager.default.urls(for: .desktopDirectory, in: .userDomainMask)[0]
            .resolvingSymlinksInPath().standardizedFileURL.path
        return urller.allSatisfy { $0.deletingLastPathComponent().resolvingSymlinksInPath().standardizedFileURL.path == masaustu }
    }

    /// Nokta boş masaüstünde mi (bir uygulama penceresinin, Dock'un ya da menü çubuğunun üstünde değil mi)?
    /// Pencere listesi ekran kaydı izni istemez: sadece katman ve çerçeve okunur.
    static func masaustundeMi(_ p: CGPoint) -> Bool {
        guard let liste = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] else {
            return false
        }
        let anaYukseklik = NSScreen.screens.first?.frame.maxY ?? 0
        let cg = CGPoint(x: p.x, y: anaYukseklik - p.y)
        let ozel: Set<Int> = [Int(CGWindowLevelForKey(.dockWindow)), Int(CGWindowLevelForKey(.mainMenuWindow)), Int(CGWindowLevelForKey(.statusWindow))]
        for bilgi in liste {
            guard let katman = bilgi[kCGWindowLayer as String] as? Int else { continue }
            // Normal pencereler (0–2), Dock ve menü çubuğu. Lapa'nın karı gibi her şeyin üstündeki saydam katmanlar sayılmaz.
            guard (0..<Int(NSWindow.Level.floating.rawValue)).contains(katman) || ozel.contains(katman) else { continue }
            guard let sozluk = bilgi[kCGWindowBounds as String] as? NSDictionary,
                  let cerceve = CGRect(dictionaryRepresentation: sozluk as CFDictionary) else { continue }
            if (bilgi[kCGWindowAlpha as String] as? CGFloat ?? 1) > 0.01, cerceve.contains(cg) { return false }
        }
        return true
    }

    #if DEBUG
    func testCepGoster() {
        guard let ekran = NSScreen.main ?? NSScreen.screens.first else { return }
        cepiGoster(ekran)
    }

    var testCep: CepPenceresi? { cep }
    #endif
}
