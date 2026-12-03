import AppKit
import Ortak

/// Süreye bağlı geçiş: bir değeri belli sürede, seçilen eğriyle hedefe götürür. Adımlar art arda eklenebilir.
struct Gecis {
    enum Egri { case hizlanan, yavaslayan, yumusak }

    private(set) var deger: CGFloat
    private var adimlar: [(hedef: CGFloat, sure: CGFloat, egri: Egri)] = []
    private var bas: CGFloat = 0
    private var gecen: CGFloat = 0

    init(_ deger: CGFloat) { self.deger = deger }

    var suruyor: Bool { !adimlar.isEmpty }
    private var sonHedef: CGFloat { adimlar.last?.hedef ?? deger }

    mutating func ayarla(_ d: CGFloat) {
        deger = d
        adimlar.removeAll()
        gecen = 0
    }

    /// Süren geçişi bırakıp yenisini başlatır.
    mutating func git(_ hedef: CGFloat, sure: CGFloat, egri: Egri) {
        adimlar.removeAll()
        sonra(hedef, sure: sure, egri: egri)
    }

    /// Süren geçişin ardına ekler.
    mutating func sonra(_ hedef: CGFloat, sure: CGFloat, egri: Egri) {
        if adimlar.isEmpty {
            bas = deger
            gecen = 0
        }
        adimlar.append((hedef, sure, egri))
    }

    mutating func bekle(_ sure: CGFloat) { sonra(sonHedef, sure: sure, egri: .yumusak) }

    mutating func ilerle(_ dt: CGFloat) {
        var kalan = dt
        while let a = adimlar.first {
            let adim = max(0, min(kalan, a.sure - gecen))
            gecen += adim
            kalan -= adim
            let t = a.sure > 0 ? min(1, gecen / a.sure) : 1
            let e: CGFloat
            switch a.egri {
            case .hizlanan: e = t * t * t
            case .yavaslayan: e = 1 - pow(1 - t, 3)
            case .yumusak: e = t * t * (3 - 2 * t)
            }
            deger = bas + (a.hedef - bas) * e
            guard t >= 1 else { break }
            adimlar.removeFirst()
            bas = deger
            gecen = 0
            if kalan <= 0 { break }
        }
    }
}

/// Kartın penceresi: kenarlıksız, odak çalmaz; sadece not yazılırken klavye alır.
@MainActor
final class KartPaneli: NSPanel {
    var duzenleniyor = false

    init() {
        super.init(contentRect: NSRect(x: 0, y: 0, width: 100, height: 100), styleMask: [.borderless, .nonactivatingPanel],
                   backing: .buffered, defer: false)
        isOpaque = false
        backgroundColor = .clear
        hasShadow = false
        level = Kart.seviye
        collectionBehavior = [.canJoinAllSpaces, .stationary, .ignoresCycle]
        isReleasedWhenClosed = false
        hidesOnDeactivate = false
        becomesKeyOnlyIfNeeded = true
        isMovable = false
        animationBehavior = .none
        canHide = false
    }

    override var canBecomeKey: Bool { duzenleniyor }
    override var canBecomeMain: Bool { false }
    override func constrainFrameRect(_ frameRect: NSRect, to screen: NSScreen?) -> NSRect { frameRect }
}

/// Kartı, gölgesini, raptiyeyi ve raptiyenin gölgesini çizer. Raptiye `cizimMerkezi`ndedir; kart ondan sarkar ve onun etrafında döner.
@MainActor
final class KartGorunumu: NSView {
    let kap = CALayer()
    let golge = CALayer()
    let kart = CALayer()
    let raptiyeGolgesi = CALayer()
    let raptiye = CALayer()
    /// ⌘/⌥ basılıyken kartın köşelerinde beliren boyut tutamaçları (kartla birlikte döner).
    private let tutamac = CAShapeLayer()

    private(set) var kartBoyutu = CGSize(width: 10, height: 10)
    private(set) var raptiyeNoktasi = CGPoint.zero
    private(set) var icerikKutusu = CGRect(x: 0, y: 0, width: 10, height: 10)
    private(set) var seffaf = false
    private(set) var raptiyeli = true
    private var buzdolabi = false
    /// Raptiyenin (ya da mıknatısın) başının yarıçapı: çift tık ve ip halkası için.
    private(set) var raptiyeYaricapi: CGFloat = 9

    var cizimMerkezi = CGPoint.zero
    var aci: CGFloat = 0
    var kartOlcek: CGFloat = 1
    /// Boyutlandırırken geçici en/boy çarpanı.
    var onizleme = CGSize(width: 1, height: 1)
    /// 0: panoya yaslanmış, 1: havada.
    var kalkma: CGFloat = 0
    /// Raptiyenin yüksekliği: 0 panoda, 1 elde, daha büyükse yukarıdan geliyor.
    var raptiyeZ: CGFloat = 0
    /// Raptiye batarken kısa bir sıkışma (0...1).
    var vurus: CGFloat = 0
    var raptiyeTaban: CGFloat = 1

    var basildi: ((NSEvent) -> Void)?
    var suruklendi: ((NSEvent) -> Void)?
    var birakildi: ((NSEvent) -> Void)?
    var sagTik: ((NSEvent) -> Void)?
    var gezindi: ((CGPoint) -> Void)?
    var cikti: (() -> Void)?
    /// Malzeme kutusundan bir şey kartın üstüne bırakıldı (raptiye, ip, kıskaç, not...).
    var malzemeGeldi: ((Malzeme, CGPoint) -> Bool)?

    private var izleme: NSTrackingArea?

    override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
        layer?.addSublayer(kap)
        let sessiz: [String: CAAction] = [
            "position": NSNull(), "bounds": NSNull(), "transform": NSNull(), "contents": NSNull(), "opacity": NSNull(),
            "shadowRadius": NSNull(), "shadowOpacity": NSNull(), "shadowOffset": NSNull(), "shadowPath": NSNull(),
            "anchorPoint": NSNull(), "hidden": NSNull(), "path": NSNull(),
        ]
        for k in [kap, golge, kart, raptiyeGolgesi, raptiye, tutamac] { k.actions = sessiz }
        for k in [golge, kart, raptiyeGolgesi, raptiye] { kap.addSublayer(k) }
        kap.frame = bounds
        golge.shadowColor = CGColor(gray: 0, alpha: 1)
        golge.shadowOffset = .zero
        kart.shadowColor = CGColor(gray: 0, alpha: 1)
        for k in [raptiye, raptiyeGolgesi] { k.bounds = CGRect(origin: .zero, size: MantarCizici.raptiyeBoyutu) }
        kart.minificationFilter = .trilinear
        tutamac.fillColor = nil
        tutamac.strokeColor = CGColor(gray: 0.15, alpha: 0.55)
        tutamac.lineWidth = 1.2
        tutamac.lineDashPattern = [5, 4]
        tutamac.isHidden = true
        kart.addSublayer(tutamac)
        registerForDraggedTypes([Malzeme.suruklemeTuru])
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override var isFlipped: Bool { false }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    override func setFrameSize(_ newSize: NSSize) {
        super.setFrameSize(newSize)
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        kap.frame = bounds
        CATransaction.commit()
    }

    func kur(_ k: MantarCizici.Kart, raptiyeResmi: CGImage, golgeResmi: CGImage, raptiyeBoyu: CGSize, raptiyeYaricapi: CGFloat,
             olcek: CGFloat, buzdolabi: Bool) {
        kartBoyutu = k.boyut
        self.raptiyeYaricapi = raptiyeYaricapi
        raptiyeNoktasi = k.raptiye
        icerikKutusu = k.icerikKutusu
        seffaf = k.seffaf
        raptiyeli = k.raptiyeli
        self.buzdolabi = buzdolabi
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        for katman in [kart, golge] {
            katman.bounds = CGRect(origin: .zero, size: k.boyut)
            katman.anchorPoint = CGPoint(x: k.raptiye.x / k.boyut.width, y: k.raptiye.y / k.boyut.height)
        }
        kart.contents = k.resim
        kart.contentsScale = olcek
        golge.shadowPath = CGPath(rect: k.icerikKutusu, transform: nil)
        raptiye.contents = raptiyeResmi
        raptiye.contentsScale = olcek
        raptiyeGolgesi.contents = golgeResmi
        raptiyeGolgesi.contentsScale = olcek
        raptiye.bounds = CGRect(origin: .zero, size: raptiyeBoyu)
        raptiyeGolgesi.bounds = raptiye.bounds
        tutamac.frame = kart.bounds
        let yol = CGMutablePath()
        let ic = k.icerikKutusu.insetBy(dx: -3, dy: -3)
        yol.addRect(ic)
        for p in [CGPoint(x: ic.minX, y: ic.minY), CGPoint(x: ic.maxX, y: ic.minY), CGPoint(x: ic.minX, y: ic.maxY), CGPoint(x: ic.maxX, y: ic.maxY)] {
            yol.addEllipse(in: CGRect(x: p.x - 4, y: p.y - 4, width: 8, height: 8))
        }
        tutamac.path = yol
        CATransaction.commit()
        uygula()
    }

    func uygula() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        let t = CATransform3DScale(CATransform3DMakeRotation(aci, 0, 0, 1), kartOlcek * onizleme.width, kartOlcek * onizleme.height, 1)
        kart.position = cizimMerkezi
        kart.transform = t
        if seffaf {
            // Çıkartma, nesne: gölge resmin şeklinden.
            golge.isHidden = true
            kart.shadowOpacity = Float(0.4 - kalkma * 0.06)
            kart.shadowRadius = 2 + kalkma * 8
            kart.shadowOffset = CGSize(width: 1 + kalkma * 6, height: -(2 + kalkma * 11))
        } else {
            golge.isHidden = false
            kart.shadowOpacity = 0
            golge.transform = t
            golge.position = CGPoint(x: cizimMerkezi.x + 1.5 + kalkma * 8, y: cizimMerkezi.y - 2.5 - kalkma * 13)
            golge.shadowRadius = 2.5 + kalkma * 9
            golge.shadowOpacity = Float(0.36 + kalkma * 0.06)
        }
        raptiye.isHidden = !raptiyeli
        raptiyeGolgesi.isHidden = !raptiyeli
        if raptiyeli {
            let z = raptiyeZ
            let gorunurluk = min(1, max(0, 2.4 - z))
            let s = raptiyeTaban * (1 + 0.14 * z) * (1 - 0.06 * vurus)
            raptiye.position = CGPoint(x: cizimMerkezi.x, y: cizimMerkezi.y + z * 1.5)
            raptiye.transform = CATransform3DMakeScale(s, s, 1)
            raptiye.opacity = Float(gorunurluk)
            // Raptiye kalktıkça gölgesi başından uzaklaşır, büyür ve soluklaşır.
            let taban: CGPoint = buzdolabi ? CGPoint(x: 1.5, y: -3.5) : CGPoint(x: 3.5, y: -4.5)
            let uzak: CGPoint = buzdolabi ? CGPoint(x: 6, y: -10) : CGPoint(x: 9, y: -13)
            let u = min(z, 1.8)
            raptiyeGolgesi.position = CGPoint(x: cizimMerkezi.x + (taban.x + (uzak.x - taban.x) * u) * raptiyeTaban,
                                              y: cizimMerkezi.y + (taban.y + (uzak.y - taban.y) * u) * raptiyeTaban)
            let gs = raptiyeTaban * (1 + 0.28 * u)
            raptiyeGolgesi.transform = CATransform3DMakeScale(gs, gs, 1)
            raptiyeGolgesi.opacity = Float(gorunurluk * (0.95 - 0.3 * min(u, 1.2)))
        }
        CATransaction.commit()
    }

    /// Kart üzerindeki bir noktanın (kart koordinatı) görünümdeki yeri; dönme ve ölçek hesaba katılır.
    func gorunumde(_ q: CGPoint) -> CGPoint {
        let v = CGPoint(x: (q.x - raptiyeNoktasi.x) * kartOlcek * onizleme.width, y: (q.y - raptiyeNoktasi.y) * kartOlcek * onizleme.height)
        let c = cos(aci), s = sin(aci)
        return CGPoint(x: cizimMerkezi.x + v.x * c - v.y * s, y: cizimMerkezi.y + v.x * s + v.y * c)
    }

    /// Görünümdeki bir noktanın kart üzerindeki yeri (gorunumde'nin tersi).
    func kartNoktasi(_ p: CGPoint) -> CGPoint {
        let v = CGPoint(x: p.x - cizimMerkezi.x, y: p.y - cizimMerkezi.y)
        let c = cos(-aci), s = sin(-aci)
        return CGPoint(x: (v.x * c - v.y * s) / (kartOlcek * onizleme.width) + raptiyeNoktasi.x,
                       y: (v.x * s + v.y * c) / (kartOlcek * onizleme.height) + raptiyeNoktasi.y)
    }

    /// Nokta raptiyenin başının üstünde mi?
    func raptiyedeMi(_ p: CGPoint) -> Bool {
        raptiyeli && hypot(p.x - cizimMerkezi.x, p.y - cizimMerkezi.y) <= (raptiyeYaricapi + 4) * raptiyeTaban
    }

    /// Nokta kartın (ya da raptiyenin) üstünde mi? Döndürülmüş kart hesaba katılır.
    func icerde(_ p: CGPoint) -> Bool {
        let v = CGPoint(x: p.x - cizimMerkezi.x, y: p.y - cizimMerkezi.y)
        if raptiyeli, hypot(v.x, v.y) < (raptiyeYaricapi + 3) * raptiyeTaban { return true }
        let c = cos(-aci), s = sin(-aci)
        let yerel = CGPoint(x: (v.x * c - v.y * s) / (kartOlcek * onizleme.width) + raptiyeNoktasi.x,
                            y: (v.x * s + v.y * c) / (kartOlcek * onizleme.height) + raptiyeNoktasi.y)
        return icerikKutusu.insetBy(dx: -2, dy: -2).contains(yerel)
    }

    /// Noktaya yakın köşe (0: sol alt, 1: sağ alt, 2: sol üst, 3: sağ üst).
    func koseBul(_ p: CGPoint) -> Int? {
        let ic = icerikKutusu
        let koseler = [CGPoint(x: ic.minX, y: ic.minY), CGPoint(x: ic.maxX, y: ic.minY), CGPoint(x: ic.minX, y: ic.maxY), CGPoint(x: ic.maxX, y: ic.maxY)]
            .map(gorunumde)
        return koseler.firstIndex { hypot($0.x - p.x, $0.y - p.y) < 18 }
    }

    /// Kart düz dururken (açı 0, ölçek 1) kart üzerindeki bir dikdörtgenin görünümdeki yeri.
    func kartta(_ r: CGRect) -> CGRect {
        r.offsetBy(dx: cizimMerkezi.x - raptiyeNoktasi.x, dy: cizimMerkezi.y - raptiyeNoktasi.y)
    }

    func tutamaclar(goster: Bool) {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        tutamac.isHidden = !goster
        CATransaction.commit()
    }

    override func hitTest(_ point: NSPoint) -> NSView? {
        let p = convert(point, from: superview)
        if subviews.contains(where: { $0.frame.contains(p) }) { return super.hitTest(point) }
        return icerde(p) ? self : nil
    }

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        if let izleme { removeTrackingArea(izleme) }
        let yeni = NSTrackingArea(rect: .zero, options: [.mouseMoved, .mouseEnteredAndExited, .activeAlways, .inVisibleRect], owner: self, userInfo: nil)
        addTrackingArea(yeni)
        izleme = yeni
    }

    override func mouseDown(with event: NSEvent) {
        if event.modifierFlags.contains(.control) { sagTik?(event) } else { basildi?(event) }
    }
    override func rightMouseDown(with event: NSEvent) { sagTik?(event) }
    override func mouseDragged(with event: NSEvent) { suruklendi?(event) }
    override func mouseUp(with event: NSEvent) { birakildi?(event) }
    override func mouseMoved(with event: NSEvent) { gezindi?(convert(event.locationInWindow, from: nil)) }
    override func mouseExited(with event: NSEvent) { cikti?() }

    // MARK: - Malzeme bırakma

    private func malzemeIslemi(_ s: NSDraggingInfo) -> NSDragOperation {
        let p = convert(s.draggingLocation, from: nil)
        let uygun = s.draggingPasteboard.string(forType: Malzeme.suruklemeTuru) != nil && icerde(p)
        tutamaclar(goster: uygun)
        return uygun ? .copy : []
    }

    override func draggingEntered(_ sender: NSDraggingInfo) -> NSDragOperation { malzemeIslemi(sender) }
    override func draggingUpdated(_ sender: NSDraggingInfo) -> NSDragOperation { malzemeIslemi(sender) }
    override func draggingExited(_ sender: NSDraggingInfo?) { tutamaclar(goster: false) }

    override func performDragOperation(_ sender: NSDraggingInfo) -> Bool {
        tutamaclar(goster: false)
        guard let m = sender.draggingPasteboard.string(forType: Malzeme.suruklemeTuru).flatMap(Malzeme.init(rawValue:)),
              let pencere = window else { return false }
        return malzemeGeldi?(m, pencere.convertPoint(toScreen: sender.draggingLocation)) ?? false
    }
}

/// Düzenlenen yazı: notun kendisi ya da fotoğrafın altındaki yazı (polaroid başlığı, yaka kartındaki isim).
private enum DuzenlemeTuru { case not, baslik }

/// Panodaki tek bir kart: penceresi, fiziği (raptiyeden sarkma, sallanma, raptiyenin batması), boyutlandırma ve not düzenleme.
@MainActor
final class Kart: NSObject, NSTextViewDelegate {
    static let seviye = PencereKatmani.ikonlarinUstu(sira: 5).seviye
    /// Yer çekimi (nokta/sn²). Ekrandaki not, gerçek bir yapışkan not boyunda (1 nokta ≈ 0,4 mm) kabul edilir.
    private static let yerCekimi: CGFloat = 25_000

    private(set) var oge: PanoOgesi
    let panel = KartPaneli()
    let gorunum = KartGorunumu(frame: NSRect(x: 0, y: 0, width: 100, height: 100))
    private unowned let pano: PanoDenetleyici
    private var saat: KareSaati?

    private enum Hal { case duruyor, tutuluyor, oturuyor }
    private var hal: Hal = .duruyor

    // Raptiyenin (tutma noktasının) yeri: sürüklerken fareyi yumuşakça izler.
    private var pivot = CGPoint.zero
    private var pivotHiz = CGVector.zero
    private var pivotHedef: CGPoint?
    // Sarkaç
    private var aci: CGFloat = 0
    private var aciHiz: CGFloat = 0
    private var sarkacBoyu: CGFloat = 150
    // Süreye bağlı geçişler
    private var kalkma = Gecis(0)
    private var raptiyeZ = Gecis(0)
    private var vurus = Gecis(0)
    private var sesBekliyor: CGFloat?
    private var bekleyenSes: RaptiyeSesleri.Tur = .batma

    private var basili = false
    private var fareBaslangic = CGPoint.zero
    private var raptiyeBaslangic = CGPoint.zero
    private var pencereBoyu: CGFloat = 100
    private var gorunurlukNesli = 0

    private struct Boyutlandirma {
        let yerel0: CGPoint
        let oranli: Bool
        let olcek0: Double
        let taban0: CGSize
        var sx: CGFloat = 1
        var sy: CGFloat = 1
    }
    private var boyutlandirma: Boyutlandirma?
    private var sonCizim: CFTimeInterval = 0
    /// ⌥ ile raptiyeden ip çekiliyor.
    private var ipCekiyor = false
    /// Basılan yer bir yapılacaklar kutucuğu mu (sürüklenmeden bırakılırsa işaretlenir)?
    private var kutucukAdayi: Int?
    private var kutucuklar: [(satir: Int, alan: CGRect)] = []
    private var duzenlemeTuru: DuzenlemeTuru = .not
    /// Yaprak takvimde gösterilen gün.
    private var takvimGunu: Date?

    private(set) var metinGorunumu: NSTextView?
    private var anahtarGozlemcisi: NSObjectProtocol?

    var duzenleniyor: Bool { metinGorunumu != nil }
    var raptiyeKonumu: CGPoint { oge.raptiye }

    /// Raptiyenin şu anki (canlandırılan) yeri ve dibinin yarıçapı: ipler buraya dolanır.
    var raptiyeYeri: (nokta: CGPoint, yaricap: CGFloat) {
        (CGPoint(x: pivot.x, y: pivot.y + raptiyeZ.deger * 1.5),
         (gorunum.raptiyeYaricapi + 1.5) * gorunum.raptiyeTaban * (1 + 0.14 * raptiyeZ.deger))
    }

    /// Kartın düz dururkenki dikdörtgeni (genel koordinatta); boş yer ararken kullanılır.
    var kutu: CGRect {
        let ic = gorunum.icerikKutusu
        return CGRect(x: oge.x + ic.minX - gorunum.raptiyeNoktasi.x, y: oge.y + ic.minY - gorunum.raptiyeNoktasi.y,
                      width: ic.width, height: ic.height)
    }

    init(oge: PanoOgesi, pano: PanoDenetleyici) {
        self.oge = oge
        self.pano = pano
        super.init()
        panel.contentView = gorunum
        gorunum.basildi = { [weak self] in self?.fareBasildi($0) }
        gorunum.suruklendi = { [weak self] _ in self?.fareSuruklendi() }
        gorunum.birakildi = { [weak self] _ in self?.fareBirakildi() }
        gorunum.gezindi = { [weak self] in self?.fareGezindi($0) }
        gorunum.cikti = { [weak self] in
            guard let self, self.boyutlandirma == nil else { return }
            self.gorunum.tutamaclar(goster: false)
        }
        gorunum.sagTik = { [weak self] olay in
            guard let self else { return }
            self.pano.sagTikMenusu(self, olay: olay)
        }
        gorunum.malzemeGeldi = { [weak self] malzeme, nokta in
            guard let self else { return false }
            return self.pano.malzemeKarta(self, malzeme, nokta: nokta)
        }
        aci = dinlenmeAcisi
        icerigiYenile()
    }

    // MARK: - İçerik ve yer

    private var salinir: Bool { oge.tur != .raptiye && oge.tutucu != .yok }
    private var dinlenmeAcisi: CGFloat { oge.tutucu == .ip ? 0 : CGFloat(oge.aci) }
    private var tutturmaSesi: RaptiyeSesleri.Tur {
        if !gorunum.raptiyeli { return .yapisma }
        return pano.ayarlar.tur == .buzdolabi ? .miknatis : .batma
    }

    func degistir(_ islem: (inout PanoOgesi) -> Void) {
        islem(&oge)
        pano.kaydet(oge)
    }

    func icerigiYenile() {
        let olcek = NSScreen.screens.map(\.backingScaleFactor).max() ?? 2
        let k = pano.kartResmi(oge, metinsiz: duzenleniyor, canliMetin: duzenlemeTuru == .not ? metinGorunumu?.string : nil, ekranOlcek: olcek)
        let koseler = [CGPoint.zero, CGPoint(x: k.boyut.width, y: 0), CGPoint(x: 0, y: k.boyut.height), CGPoint(x: k.boyut.width, y: k.boyut.height)]
        let r = koseler.map { hypot($0.x - k.raptiye.x, $0.y - k.raptiye.y) }.max() ?? 100
        pencereBoyu = ceil(2 * (r * 1.04 + 34))
        gorunum.raptiyeTaban = pano.raptiyeTabani(oge)
        let tutucu = pano.tutucuResmi(oge, olcek: olcek)
        // Büyük mıknatıslar (plaka, Kız Kulesi) pencereden taşmasın: raptiye kalkınca biraz da büyür.
        pencereBoyu = max(pencereBoyu, ceil(hypot(tutucu.boyut.width, tutucu.boyut.height) * gorunum.raptiyeTaban * 1.25 + 24))
        gorunum.kur(k, raptiyeResmi: tutucu.resim, golgeResmi: tutucu.golge, raptiyeBoyu: tutucu.boyut, raptiyeYaricapi: tutucu.yaricap,
                    olcek: olcek, buzdolabi: pano.ayarlar.tur == .buzdolabi)
        kutucuklar = k.kutucuklar
        if oge.tur == .takvim { takvimGunu = pano.takvimTarihi }
        // Sarkacın eşdeğer boyu: kartı raptiyesinin etrafında dönen bir levha sayarak (I / m·d).
        let ic = k.icerikKutusu
        let d = max(14, hypot(ic.midX - k.raptiye.x, ic.midY - k.raptiye.y))
        sarkacBoyu = ((ic.width * ic.width + ic.height * ic.height) / 12 + d * d) / d
        yerlestir()
    }

    func yerlestir() {
        pivot = oge.raptiye
        pivotHedef = nil
        pivotHiz = .zero
        let b = pencereBoyu
        panel.setFrame(NSRect(x: pivot.x - b / 2, y: pivot.y - b / 2, width: b, height: b), display: false)
        gorunum.cizimMerkezi = CGPoint(x: b / 2, y: b / 2)
        gorunumuGuncelle()
        pano.raptiyeOynadi(self)
    }

    /// Kartı hemen başka yere koyar (ekran değişince, testlerde).
    func tasi(_ p: CGPoint) {
        oge.raptiye = p
        yerlestir()
    }

    private func gorunumuGuncelle() {
        gorunum.aci = aci
        gorunum.kartOlcek = (1 + 0.03 * kalkma.deger) * (1 - 0.012 * vurus.deger)
        gorunum.kalkma = kalkma.deger
        gorunum.raptiyeZ = raptiyeZ.deger
        gorunum.vurus = vurus.deger
        gorunum.uygula()
    }

    // MARK: - Fizik

    private func saatiCalistir() {
        if saat == nil {
            let yeni = KareSaati(gorunum: gorunum, enFazlaKare: 120)
            yeni.tik = { [weak self] gecen in self?.tik(CGFloat(gecen)) }
            saat = yeni
        }
        saat?.calisiyor = true
    }

    /// Sönüm oranı: tutulurken kart raptiyeden serbestçe sarkar; raptiye batınca sürtünme kartı hemen durdurur.
    /// İple asılı kart ise hep serbest sallanır.
    private var sonum: CGFloat {
        switch oge.tutucu {
        case .ip: return 0.05
        case .kiskac: return hal == .tutuluyor ? 0.25 : 0.45
        default: return hal == .tutuluyor ? 0.42 : 0.8
        }
    }

    /// Hava direnci (1/sn): kağıt yüksek, kesik nesne düşük.
    private var havaDirenci: CGFloat { oge.tur == .foto && oge.stil == .nesne ? 1 : 2 }

    private func tik(_ gecenSure: CGFloat) {
        // Bu karede raptiye oynuyorsa sonunda ona bağlı ipler de güncellenir.
        let oynadi = pivotHedef != nil || raptiyeZ.suruyor
        let dt = min(gecenSure, 1.0 / 30)
        let adimSayisi = 8
        let h = dt / CGFloat(adimSayisi)
        let g = Self.yerCekimi
        let w0 = sqrt(g / sarkacBoyu)
        for _ in 0..<adimSayisi {
            // 1. Raptiye fareyi yumuşakça izler (fare olaylarının titreşimi süzülür, ivme düzgün çıkar).
            var ivme = CGVector.zero
            if let hedef = pivotHedef {
                let w: CGFloat = 40
                var ax = -w * w * (pivot.x - hedef.x) - 2 * w * pivotHiz.dx
                var ay = -w * w * (pivot.y - hedef.y) - 2 * w * pivotHiz.dy
                let buyukluk = hypot(ax, ay), sinir = g * 3
                if buyukluk > sinir {
                    ax *= sinir / buyukluk
                    ay *= sinir / buyukluk
                }
                pivotHiz.dx += ax * h
                pivotHiz.dy += ay * h
                pivot.x += pivotHiz.dx * h
                pivot.y += pivotHiz.dy * h
                ivme = CGVector(dx: ax, dy: ay)
            }
            // 2. Kart, hareket eden bir raptiyeden sarkan sarkaçtır: yer çekimi, raptiyenin ivmesi, hava direnci, sürtünme.
            guard salinir else { continue }
            let fark = aci - dinlenmeAcisi
            let etkinG = max(g * 0.3, g + ivme.dy)
            var a = -(etkinG / sarkacBoyu) * sin(fark) - (ivme.dx / sarkacBoyu) * cos(fark)
            a -= (havaDirenci / sarkacBoyu) * (pivotHiz.dx * cos(fark) + pivotHiz.dy * sin(fark))
            a -= (2 * sonum * w0 + havaDirenci) * aciHiz
            aciHiz += a * h
            aci += aciHiz * h
            // Kart raptiyenin üstüne savrulamaz.
            let sinirAci: CGFloat = oge.tutucu == .ip ? 1.3 : 1.0
            if abs(aci - dinlenmeAcisi) > sinirAci {
                aci = dinlenmeAcisi + (aci > dinlenmeAcisi ? sinirAci : -sinirAci)
                aciHiz *= -0.3
            }
        }
        if let hedef = pivotHedef {
            if hal != .tutuluyor, hypot(pivot.x - hedef.x, pivot.y - hedef.y) < 0.3, hypot(pivotHiz.dx, pivotHiz.dy) < 4 {
                pivot = hedef
                pivotHiz = .zero
                pivotHedef = nil
            }
            panel.setFrameOrigin(CGPoint(x: pivot.x - pencereBoyu / 2, y: pivot.y - pencereBoyu / 2))
        }
        kalkma.ilerle(dt)
        raptiyeZ.ilerle(dt)
        vurus.ilerle(dt)
        if let kalan = sesBekliyor {
            if kalan - dt <= 0 {
                sesBekliyor = nil
                pano.sesCal(bekleyenSes)
            } else {
                sesBekliyor = kalan - dt
            }
        }
        gorunumuGuncelle()
        if oynadi { pano.raptiyeOynadi(self) }
        // 3. Her şey durunca saat de durur (boşta işlemci kullanılmaz).
        let durdu = !salinir || (abs(aci - dinlenmeAcisi) < 0.0015 && abs(aciHiz) < 0.01)
        if hal != .tutuluyor, pivotHedef == nil, !kalkma.suruyor, !raptiyeZ.suruyor, !vurus.suruyor, sesBekliyor == nil, durdu {
            if salinir {
                aci = dinlenmeAcisi
                aciHiz = 0
            }
            hal = .duruyor
            gorunumuGuncelle()
            saat?.calisiyor = false
        }
    }

    /// Kart panodan alınır: raptiye çıkar (ya da çıkartma kalkar), kart elde raptiyesinden sarkar.
    private func eleAl() {
        hal = .tutuluyor
        pivot = oge.raptiye
        pivotHiz = .zero
        pivotHedef = pivot
        if gorunum.raptiyeli { raptiyeZ.git(1, sure: 0.09, egri: .yavaslayan) }
        kalkma.git(1, sure: 0.12, egri: .yavaslayan)
        vurus.ayarla(0)
        if oge.tur != .raptiye { pano.sesCal(.kalkma) }
        saatiCalistir()
    }

    /// Kart bırakılır: raptiye hızlanarak batar, kart panoya yaslanır, raptiye oturunca ses gelir.
    private func cak() {
        hal = .oturuyor
        let hedef = pano.ekrandaTut(pivotHedef ?? pivot)
        pivotHedef = hedef
        oge.raptiye = hedef
        pano.kaydet(oge)
        let basma: CGFloat = 0.1
        if gorunum.raptiyeli { raptiyeZ.git(0, sure: basma, egri: .hizlanan) }
        kalkma.git(0, sure: basma + 0.03, egri: .hizlanan)
        vurus.ayarla(0)
        vurus.bekle(basma)
        vurus.sonra(1, sure: 0.03, egri: .yavaslayan)
        vurus.sonra(0, sure: 0.09, egri: .yumusak)
        sesBekliyor = basma
        bekleyenSes = tutturmaSesi
        saatiCalistir()
    }

    // MARK: - Fare

    private func fareBasildi(_ olay: NSEvent) {
        if duzenleniyor { return }
        // Elde ip varsa (malzeme kutusundan ya da menüden): bu kartın raptiyesine bağlanır.
        if pano.ipEldeMi {
            pano.ipiBagla(self)
            return
        }
        let p = gorunum.convert(olay.locationInWindow, from: nil)
        if olay.clickCount >= 2 {
            basili = false
            if gorunum.raptiyedeMi(p) {
                // Raptiyenin tam üstüne çift tık: raptiye sökülür.
                pano.kaldir(self, animasyonlu: true)
            } else if basliktaMi(p) {
                duzenlemeyeBasla()
            } else {
                pano.ciftTiklandi(self)
            }
            return
        }
        pano.onaGetir(self)
        let tuslar = olay.modifierFlags.intersection([.command, .option])
        // ⌥ basılıyken raptiyeden tutup çekince ip gelir; başka bir raptiyede bırakınca bağlanır.
        if tuslar == .option, gorunum.raptiyedeMi(p) {
            ipCekiyor = true
            pano.ipCekmeyeBasla(self)
            return
        }
        if !tuslar.isEmpty, gorunum.koseBul(p) != nil {
            boyutlandirmayaBasla(oranli: tuslar.contains(.option))
            return
        }
        kutucukAdayi = kutucukBul(p)
        basili = true
        fareBaslangic = NSEvent.mouseLocation
        raptiyeBaslangic = oge.raptiye
    }

    private func fareSuruklendi() {
        if ipCekiyor {
            pano.ipCekiliyor(NSEvent.mouseLocation)
            return
        }
        if boyutlandirma != nil {
            boyutlandir()
            return
        }
        guard basili, !duzenleniyor else { return }
        let m = NSEvent.mouseLocation
        if hal != .tutuluyor {
            guard hypot(m.x - fareBaslangic.x, m.y - fareBaslangic.y) > 3 else { return }
            kutucukAdayi = nil
            eleAl()
        }
        pivotHedef = CGPoint(x: raptiyeBaslangic.x + m.x - fareBaslangic.x, y: raptiyeBaslangic.y + m.y - fareBaslangic.y)
    }

    private func fareBirakildi() {
        if ipCekiyor {
            ipCekiyor = false
            pano.ipCekmeyiBitir(NSEvent.mouseLocation)
            return
        }
        if boyutlandirma != nil {
            boyutlandirmayiBitir()
            return
        }
        guard basili else { return }
        basili = false
        if hal != .tutuluyor {
            if let satir = kutucukAdayi { kutucuguDegistir(satir) }
            kutucukAdayi = nil
            return
        }
        cak()
    }

    private func fareGezindi(_ p: CGPoint) {
        guard !duzenleniyor, boyutlandirma == nil, hal != .tutuluyor else { return }
        let tuslar = NSEvent.modifierFlags.intersection([.command, .option])
        let ustunde = gorunum.icerde(p)
        gorunum.tutamaclar(goster: ustunde && !tuslar.isEmpty)
        if ustunde, !tuslar.isEmpty, let kose = gorunum.koseBul(p) {
            Self.boyutImleci(kose).set()
        }
    }

    private static func boyutImleci(_ kose: Int) -> NSCursor {
        if #available(macOS 15.0, *) {
            let konumlar: [NSCursor.FrameResizePosition] = [.bottomLeft, .bottomRight, .topLeft, .topRight]
            return NSCursor.frameResize(position: konumlar[kose], directions: .all)
        }
        return .crosshair
    }

    // MARK: - Yapılacaklar listesi

    private func kutucukBul(_ p: CGPoint) -> Int? {
        guard oge.liste != nil, !kutucuklar.isEmpty else { return nil }
        let q = gorunum.kartNoktasi(p)
        return kutucuklar.first { $0.alan.contains(q) }?.satir
    }

    private func kutucuguDegistir(_ satir: Int) {
        guard var liste = oge.liste, satir < liste.count, liste[satir] >= 0 else { return }
        liste[satir] = liste[satir] == 1 ? 0 : 1
        oge.liste = liste
        pano.kaydet(oge)
        icerigiYenile()
        pano.sesCal(.isaret)
    }

    /// "1. süt, 2. ekmek" gibi numaralı satırlar (en az iki madde) yapılacaklar listesine çevrilir; numaralar kalkar.
    /// Numaralı satırlardan önceki satırlar başlık olarak kalır.
    static func numaraliListe(_ metin: String) -> (metin: String, liste: [Int])? {
        guard let desen = try? NSRegularExpression(pattern: #"^\s*(\d{1,2})\s*(?:[.\-):]\s*|\s+)(.*\S)\s*$"#) else { return nil }
        var satirlar: [String] = [], liste: [Int] = []
        var beklenen = 1
        for satir in metin.components(separatedBy: "\n") {
            let ns = satir as NSString
            if let m = desen.firstMatch(in: satir, range: NSRange(location: 0, length: ns.length)),
               Int(ns.substring(with: m.range(at: 1))) == beklenen {
                satirlar.append(ns.substring(with: m.range(at: 2)))
                liste.append(0)
                beklenen += 1
            } else if satir.trimmingCharacters(in: .whitespaces).isEmpty {
                continue
            } else if beklenen == 1 {
                satirlar.append(satir)
                liste.append(-1)
            } else {
                return nil
            }
        }
        return beklenen >= 3 ? (satirlar.joined(separator: "\n"), liste) : nil
    }

    // MARK: - Boyutlandırma (⌘ köşeden: büyüt/küçült, ⌥ köşeden: en-boy oranı)

    private var oranDegisebilir: Bool {
        oge.tur == .not || (oge.tur == .foto && (oge.stil ?? .polaroid).oranDegisir)
    }

    private func dondur(_ v: CGPoint, _ a: CGFloat) -> CGPoint {
        CGPoint(x: v.x * cos(a) - v.y * sin(a), y: v.x * sin(a) + v.y * cos(a))
    }

    private func boyutlandirmayaBasla(oranli: Bool) {
        let m = NSEvent.mouseLocation
        boyutlandirma = Boyutlandirma(yerel0: dondur(CGPoint(x: m.x - pivot.x, y: m.y - pivot.y), -aci), oranli: oranli && oranDegisebilir,
                                      olcek0: oge.olcek, taban0: pano.tabanBoyutu(oge))
        saat?.calisiyor = false
        gorunum.tutamaclar(goster: true)
    }

    private func boyutlandir() {
        guard var b = boyutlandirma else { return }
        let m = NSEvent.mouseLocation
        let v = dondur(CGPoint(x: m.x - pivot.x, y: m.y - pivot.y), -aci)
        let olcek = CGFloat(b.olcek0)
        if b.oranli {
            b.sx = min(max(abs(v.x) / max(abs(b.yerel0.x), 12), 70 / (b.taban0.width * olcek)), 1100 / (b.taban0.width * olcek))
            b.sy = min(max(abs(v.y) / max(abs(b.yerel0.y), 12), 70 / (b.taban0.height * olcek)), 1100 / (b.taban0.height * olcek))
        } else {
            let k = hypot(v.x, v.y) / max(hypot(b.yerel0.x, b.yerel0.y), 12)
            b.sx = min(max(k, 0.3 / olcek), 4 / olcek)
            b.sy = b.sx
        }
        boyutlandirma = b
        // Resim esnetilmez: kart her seferinde yeni boyunda, aslından yeniden çizilir (saniyede en çok ~40 kez).
        let simdi = CACurrentMediaTime()
        guard simdi - sonCizim > 1.0 / 40 else { return }
        sonCizim = simdi
        boyutuUygula(b)
    }

    private func boyutuUygula(_ b: Boyutlandirma) {
        if b.oranli {
            oge.en = Double(b.taban0.width * b.sx)
            oge.boy = Double(b.taban0.height * b.sy)
        } else {
            oge.olcek = min(max(b.olcek0 * Double(b.sx), 0.3), 4)
        }
        icerigiYenile()
        gorunum.tutamaclar(goster: true)
    }

    private func boyutlandirmayiBitir() {
        guard let b = boyutlandirma else { return }
        boyutlandirma = nil
        boyutuUygula(b)
        gorunum.tutamaclar(goster: false)
        pano.kaydet(oge)
    }

    // MARK: - Tutturma ve boyut

    func tutucuyuDegistir(_ tutucu: PanoOgesi.Tutucu) {
        guard oge.tur != .raptiye, oge.tutucu != tutucu else { return }
        oge.tutucu = tutucu
        pano.kaydet(oge)
        icerigiYenile()
        aci = dinlenmeAcisi + (tutucu == .ip ? 0.28 : 0.04)
        aciHiz = 0
        hal = .oturuyor
        vurus.ayarla(0)
        vurus.sonra(1, sure: 0.03, egri: .yavaslayan)
        vurus.sonra(0, sure: 0.09, egri: .yumusak)
        pano.sesCal(tutturmaSesi)
        saatiCalistir()
    }

    func boyutuAyarla(_ olcek: Double) {
        oge.olcek = olcek
        pano.kaydet(oge)
        icerigiYenile()
    }

    // MARK: - Yaprak takvim

    /// Gün değiştiyse takvimin yaprağı koparılır (pano açıksa yırtılarak düşer) ve altından yeni gün çıkar.
    func takvimiYenile(animasyonlu: Bool) {
        guard oge.tur == .takvim else { return }
        let takvim = Calendar.current
        guard let eski = takvimGunu, takvim.startOfDay(for: eski) != takvim.startOfDay(for: pano.takvimTarihi) else { return }
        if animasyonlu, panel.isVisible, !duzenleniyor {
            yapragiKopar(eski)
        } else {
            icerigiYenile()
        }
    }

    /// Eski günün yaprağı üst şeritten yırtılır; önce bir an kalkar, sonra yer çekimi ve hava direnciyle dönerek düşer.
    private func yapragiKopar(_ eski: Date) {
        let olcek = NSScreen.screens.map(\.backingScaleFactor).max() ?? 2
        let s = CGFloat(oge.olcek)
        let eskiSayfa = MantarCizici.takvimSayfasi(TakvimGunu(eski, sehir: pano.ayarlar.takvimSehri), olcek: olcek * s)
        icerigiYenile()
        // Yaprak düşerken pencerenin dışına taşmasın: pencere aşağı doğru uzar, bitince eski haline döner.
        let ek: CGFloat = 560
        var cerceve = panel.frame
        cerceve.origin.y -= ek
        cerceve.size.height += ek
        panel.setFrame(cerceve, display: false)
        gorunum.cizimMerkezi.y += ek
        gorunumuGuncelle()

        let alan = MantarCizici.takvimSayfaAlani
        let r = CGRect(x: alan.minX * s, y: alan.minY * s, width: alan.width * s, height: alan.height * s)
        let yaprak = CALayer()
        yaprak.contents = eskiSayfa
        yaprak.contentsScale = olcek
        yaprak.bounds = CGRect(origin: .zero, size: r.size)
        yaprak.anchorPoint = CGPoint(x: 0.5, y: 1)
        yaprak.position = CGPoint(x: r.midX, y: r.maxY)
        yaprak.shadowColor = CGColor(gray: 0, alpha: 1)
        yaprak.shadowOpacity = 0.3
        yaprak.shadowRadius = 5
        yaprak.shadowOffset = CGSize(width: 2, height: -5)
        gorunum.kart.addSublayer(yaprak)
        pano.sesCal(.yirtilma)

        let yon: Double = oge.id.uuid.5 % 2 == 0 ? 1 : -1
        let sure = 1.0, kopma = 0.2
        var konumlar: [NSValue] = [], acilar: [NSNumber] = [], olcekler: [NSNumber] = [], zamanlar: [NSNumber] = []
        for i in 0...40 {
            let t = sure * Double(i) / 40
            var x = 0.0, y = 0.0, a = 0.0, b = 1.0
            if t < kopma {
                // Kopma: yaprak bir köşeden çekilir, hafifçe döner ve öne kalkar.
                let u = t / kopma
                a = yon * 0.1 * u * u
                b = 1 + 0.035 * u
                x = yon * 3 * u
            } else {
                let te = t - kopma, g = 7000.0, k = 4.0
                y = -(g / k) * (te - (1 - exp(-k * te)) / k)
                x = yon * (3 + 55 * te) + sin(te * 9) * 6
                a = yon * (0.1 + 1.5 * te) + 0.09 * sin(te * 12)
                b = 1.035
            }
            konumlar.append(NSValue(point: CGPoint(x: Double(r.midX) + x, y: Double(r.maxY) + y)))
            acilar.append(NSNumber(value: a))
            olcekler.append(NSNumber(value: b))
            zamanlar.append(NSNumber(value: t / sure))
        }
        CATransaction.begin()
        CATransaction.setCompletionBlock { [weak self] in
            yaprak.removeFromSuperlayer()
            self?.yerlestir()
        }
        let konum = CAKeyframeAnimation(keyPath: "position")
        konum.values = konumlar
        konum.keyTimes = zamanlar
        let don = CAKeyframeAnimation(keyPath: "transform.rotation.z")
        don.values = acilar
        don.keyTimes = zamanlar
        let buyu = CAKeyframeAnimation(keyPath: "transform.scale")
        buyu.values = olcekler
        buyu.keyTimes = zamanlar
        let sol = CAKeyframeAnimation(keyPath: "opacity")
        sol.values = [1, 1, 0]
        sol.keyTimes = [0, 0.62, 1]
        let grup = CAAnimationGroup()
        grup.animations = [konum, don, buyu, sol]
        grup.duration = sure
        grup.fillMode = .forwards
        grup.isRemovedOnCompletion = false
        yaprak.add(grup, forKey: "kop")
        CATransaction.commit()
    }

    // MARK: - Belirme, kaybolma, sökülme

    /// Kart panoya yerleştirilir: havadan iner, raptiye yukarıdan gelip batar (çıkartma bastırılır).
    func belir(gecikme: Double, animasyonlu: Bool, sesli: Bool = false) {
        gorunurlukNesli += 1
        gorunum.kap.removeAllAnimations()
        yerlestir()
        guard animasyonlu else {
            aci = dinlenmeAcisi
            aciHiz = 0
            kalkma.ayarla(0)
            raptiyeZ.ayarla(0)
            vurus.ayarla(0)
            hal = .duruyor
            gorunum.kap.opacity = 1
            gorunumuGuncelle()
            panel.orderFront(nil)
            return
        }
        let sapma: CGFloat = oge.tutucu == .ip ? 0.32 : (oge.tutucu == .kiskac ? 0.12 : 0.05)
        aci = dinlenmeAcisi + (oge.id.uuid.1 % 2 == 0 ? sapma : -sapma)
        aciHiz = 0
        kalkma.ayarla(1)
        raptiyeZ.ayarla(gorunum.raptiyeli ? 2.4 : 0)
        vurus.ayarla(0)
        hal = .oturuyor
        gorunum.kap.opacity = 0
        gorunumuGuncelle()
        panel.orderFront(nil)
        let nesil = gorunurlukNesli
        DispatchQueue.main.asyncAfter(deadline: .now() + gecikme) { [weak self] in
            guard let self, self.gorunurlukNesli == nesil else { return }
            let gor = CABasicAnimation(keyPath: "opacity")
            gor.fromValue = 0
            gor.toValue = 1
            gor.duration = 0.1
            self.gorunum.kap.opacity = 1
            self.gorunum.kap.add(gor, forKey: "belir")
            let inis: CGFloat = 0.2
            if self.gorunum.raptiyeli { self.raptiyeZ.git(0, sure: inis, egri: .hizlanan) }
            self.kalkma.bekle(inis - 0.11)
            self.kalkma.sonra(0, sure: 0.12, egri: .hizlanan)
            self.vurus.bekle(inis)
            self.vurus.sonra(1, sure: 0.03, egri: .yavaslayan)
            self.vurus.sonra(0, sure: 0.09, egri: .yumusak)
            if sesli {
                self.sesBekliyor = inis
                self.bekleyenSes = self.tutturmaSesi
            }
            self.saatiCalistir()
        }
    }

    /// Pano kapanırken: kart hafifçe solup kaybolur.
    func kaybol(animasyonlu: Bool) {
        if duzenleniyor { duzenlemeyiBitir() }
        gorunurlukNesli += 1
        saat?.calisiyor = false
        basili = false
        hal = .duruyor
        guard animasyonlu else { panel.orderOut(nil); return }
        let nesil = gorunurlukNesli
        CATransaction.begin()
        CATransaction.setCompletionBlock { [weak self] in
            guard let self, self.gorunurlukNesli == nesil else { return }
            self.panel.orderOut(nil)
        }
        let sol = CABasicAnimation(keyPath: "opacity")
        sol.fromValue = 1
        sol.toValue = 0
        sol.duration = 0.22
        sol.fillMode = .forwards
        sol.isRemovedOnCompletion = false
        gorunum.kap.add(sol, forKey: "kaybol")
        CATransaction.commit()
    }

    /// Raptiye çekilip atılır; kart, yer çekimi ve hava direnciyle dönerek düşer.
    func sok(bitince: @escaping () -> Void) {
        if duzenleniyor { metniKaldir() }
        saat?.calisiyor = false
        gorunurlukNesli += 1
        // Kart düşerken pencerenin dışına taşmasın: pencere aşağı doğru uzar.
        let ek: CGFloat = 760
        var cerceve = panel.frame
        cerceve.origin.y -= ek
        cerceve.size.height += ek
        panel.setFrame(cerceve, display: false)
        gorunum.cizimMerkezi.y += ek
        gorunumuGuncelle()

        let g = gorunum
        let raptiyeli = g.raptiyeli
        CATransaction.begin()
        CATransaction.setCompletionBlock(bitince)
        if raptiyeli {
            for katman in [g.raptiye, g.raptiyeGolgesi] {
                let yukari = CABasicAnimation(keyPath: "position")
                yukari.fromValue = NSValue(point: katman.position)
                yukari.toValue = NSValue(point: CGPoint(x: katman.position.x + 16, y: katman.position.y + 26))
                let buyu = CABasicAnimation(keyPath: "transform.scale")
                buyu.fromValue = g.raptiyeTaban
                buyu.toValue = g.raptiyeTaban * 1.7
                let son = CABasicAnimation(keyPath: "opacity")
                son.fromValue = katman.opacity
                son.toValue = 0
                let grup = CAAnimationGroup()
                grup.animations = [yukari, buyu, son]
                grup.duration = 0.2
                grup.timingFunction = CAMediaTimingFunction(name: .easeOut)
                grup.fillMode = .forwards
                grup.isRemovedOnCompletion = false
                katman.add(grup, forKey: "sok")
            }
        }
        // Düşüş: v' = -g - k·v (hava direnciyle), hafif yalpalayarak dönme.
        let sure = 0.62, bekleme = raptiyeli ? 0.07 : 0.0
        let gDus = 9000.0, k = 4.5
        let donus = (aciHiz != 0 ? (aciHiz > 0 ? 1.0 : -1.0) : (oge.id.uuid.2 % 2 == 0 ? 1.0 : -1.0)) * Double.random(in: 1.6...2.8)
        for katman in [g.kart, g.golge] {
            let p0 = katman.position
            var konumlar: [NSValue] = [], acilar: [NSNumber] = [], zamanlar: [NSNumber] = []
            for i in 0...30 {
                let t = sure * Double(i) / 30
                let te = max(0, t - bekleme)
                let y = -(gDus / k) * (te - (1 - exp(-k * te)) / k)
                let x = sin(te * 7) * 7 * te
                konumlar.append(NSValue(point: CGPoint(x: p0.x + x, y: p0.y + y)))
                acilar.append(NSNumber(value: Double(aci) + donus * te + 0.07 * sin(te * 11)))
                zamanlar.append(NSNumber(value: t / sure))
            }
            let konum = CAKeyframeAnimation(keyPath: "position")
            konum.values = konumlar
            konum.keyTimes = zamanlar
            let don = CAKeyframeAnimation(keyPath: "transform.rotation.z")
            don.values = acilar
            don.keyTimes = zamanlar
            let sol = CAKeyframeAnimation(keyPath: "opacity")
            sol.values = [1, 1, 0]
            sol.keyTimes = [0, 0.55, 1]
            let grup = CAAnimationGroup()
            grup.animations = [konum, don, sol]
            grup.duration = sure
            grup.fillMode = .forwards
            grup.isRemovedOnCompletion = false
            katman.add(grup, forKey: "dus")
        }
        CATransaction.commit()
    }

    func kapat() {
        if let anahtarGozlemcisi { NotificationCenter.default.removeObserver(anahtarGozlemcisi) }
        anahtarGozlemcisi = nil
        saat?.birak()
        saat = nil
        panel.orderOut(nil)
        panel.close()
    }

    // MARK: - Not ve başlık düzenleme

    private var baslikDuzenlenir: Bool {
        oge.tur == .foto && [PanoOgesi.Stil.polaroid, .yakaKarti].contains(oge.stil ?? .polaroid)
    }

    /// Polaroidin başlığının ya da yaka kartının isim alanının kart üzerindeki yeri.
    private var baslikAlani: CGRect? {
        guard baslikDuzenlenir else { return nil }
        let s = CGFloat(oge.olcek)
        let ic = gorunum.icerikKutusu
        let r = oge.stil == .yakaKarti ? MantarCizici.yakaKartiIsimAlani : MantarCizici.polaroidBaslikAlani(ic: pano.tabanBoyutu(oge))
        return CGRect(x: ic.minX + r.minX * s, y: ic.minY + r.minY * s, width: r.width * s, height: r.height * s)
    }

    private func basliktaMi(_ p: CGPoint) -> Bool {
        guard let r = baslikAlani else { return false }
        return r.insetBy(dx: -4, dy: -4).contains(gorunum.kartNoktasi(p))
    }

    private struct YaziDuzeni {
        let alan: CGRect
        let font: NSFont
        let satir: CGFloat?
        let hizalama: NSTextAlignment
        /// Notta kağıdın (yazıyla uzamış) boyu.
        let kagit: CGSize?
    }

    /// Düzenleyicinin yeri ve yazı ölçüsü: kartın çizimiyle aynı alan, kartın büyütmesi kadar.
    private func yaziDuzeni(_ metin: String) -> YaziDuzeni {
        let s = CGFloat(oge.olcek)
        let ic = gorunum.icerikKutusu
        func yerine(_ r: CGRect) -> CGRect {
            gorunum.kartta(CGRect(x: ic.minX + r.minX * s, y: ic.minY + r.minY * s, width: r.width * s, height: r.height * s))
        }
        switch duzenlemeTuru {
        case .not:
            let d = MantarCizici.notDuzeni(metin, liste: nil, boyut: pano.tabanBoyutu(oge), cizgili: oge.cizgili)
            return YaziDuzeni(alan: yerine(d.alan), font: MantarCizici.font(MantarCizici.notFontu, d.font.pointSize * s),
                              satir: d.satir.map { $0 * s }, hizalama: .left, kagit: d.boyut)
        case .baslik:
            let yaka = oge.stil == .yakaKarti
            let font = yaka ? (NSFont(name: "HelveticaNeue-Bold", size: 13 * s) ?? .boldSystemFont(ofSize: 13 * s))
                : MantarCizici.font(MantarCizici.notFontu, 15 * s)
            let r = yaka ? MantarCizici.yakaKartiIsimAlani : MantarCizici.polaroidBaslikAlani(ic: pano.tabanBoyutu(oge))
            let a = yerine(r)
            let satirBoyu = ceil(font.ascender - font.descender + font.leading) + 2
            return YaziDuzeni(alan: CGRect(x: a.minX, y: a.midY - satirBoyu / 2, width: a.width, height: satirBoyu),
                              font: font, satir: nil, hizalama: .center, kagit: nil)
        }
    }

    /// Notu ya da fotoğrafın altındaki yazıyı düzenlemeye başlar.
    func duzenlemeyeBasla() {
        guard metinGorunumu == nil else { return }
        if oge.tur == .not {
            duzenlemeTuru = .not
        } else if baslikDuzenlenir {
            duzenlemeTuru = .baslik
        } else {
            return
        }
        pano.onaGetir(self)
        panel.duzenleniyor = true
        // Yazarken pencerelerin altında kalmasın.
        panel.level = .floating

        let metin = NSTextView(frame: yaziDuzeni(oge.metin).alan)
        metin.drawsBackground = false
        metin.isRichText = false
        metin.importsGraphics = false
        metin.allowsUndo = true
        metin.isVerticallyResizable = false
        metin.isHorizontallyResizable = false
        metin.textContainerInset = .zero
        metin.textContainer?.lineFragmentPadding = 0
        metin.textContainer?.widthTracksTextView = true
        metin.insertionPointColor = NSColor(cgColor: MantarCizici.renk(MantarCizici.murekkep)) ?? .black
        metin.delegate = self
        metin.string = oge.metin
        metin.wantsLayer = true
        metin.layer?.zPosition = 10
        gorunum.addSubview(metin)
        metinGorunumu = metin
        // Kart yazısız çizilir; yazıyı düzenleyici gösterir.
        icerigiYenile()
        metin.frame = yaziDuzeni(metin.string).alan
        yaziStiliniGuncelle(metin)

        NSApp.activate(ignoringOtherApps: true)
        panel.makeKeyAndOrderFront(nil)
        panel.makeFirstResponder(metin)
        if duzenlemeTuru == .baslik {
            metin.selectAll(nil)
        } else {
            metin.setSelectedRange(NSRange(location: (metin.string as NSString).length, length: 0))
        }
        anahtarGozlemcisi = NotificationCenter.default.addObserver(
            forName: NSWindow.didResignKeyNotification, object: panel, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.duzenlemeyiBitir() }
        }
        // Yazarken kart düz durur.
        hal = .oturuyor
        saatiCalistir()
    }

    private func yaziStiliniGuncelle(_ metin: NSTextView) {
        let duzen = yaziDuzeni(metin.string)
        let ozellik = MantarCizici.yaziOzellikleri(font: duzen.font, renk: duzenlemeTuru == .baslik && oge.stil == .yakaKarti ? 0x222222 : MantarCizici.murekkep,
                                                   hizalama: duzen.hizalama, satir: duzen.satir)
        metin.typingAttributes = ozellik
        if let depo = metin.textStorage {
            depo.beginEditing()
            depo.setAttributes(ozellik, range: NSRange(location: 0, length: depo.length))
            depo.endEditing()
        }
    }

    func textDidChange(_ notification: Notification) {
        guard let metin = metinGorunumu else { return }
        if duzenlemeTuru == .baslik, metin.string.count > 60 { metin.string = String(metin.string.prefix(60)) }
        // Yazı sığmıyorsa kağıt aşağı doğru uzar: kart yeni boyda çizilir, düzenleyici de ona göre yerleşir.
        if duzenlemeTuru == .not, let kagit = yaziDuzeni(metin.string).kagit,
           abs(kagit.height * CGFloat(oge.olcek) - gorunum.icerikKutusu.height) > 0.5 {
            icerigiYenile()
        }
        metin.frame = yaziDuzeni(metin.string).alan
        yaziStiliniGuncelle(metin)
    }

    func textView(_ textView: NSTextView, doCommandBy commandSelector: Selector) -> Bool {
        if commandSelector == #selector(NSResponder.cancelOperation(_:)) {
            duzenlemeyiBitir()
            return true
        }
        if commandSelector == #selector(NSResponder.insertNewline(_:)),
           duzenlemeTuru == .baslik || NSApp.currentEvent?.modifierFlags.contains(.command) == true {
            duzenlemeyiBitir()
            return true
        }
        return false
    }

    private func metniKaldir() {
        if let anahtarGozlemcisi { NotificationCenter.default.removeObserver(anahtarGozlemcisi) }
        anahtarGozlemcisi = nil
        metinGorunumu?.delegate = nil
        metinGorunumu?.removeFromSuperview()
        metinGorunumu = nil
        panel.duzenleniyor = false
        panel.level = Kart.seviye
    }

    /// Yazılanı kaydeder. Boş kalan not kaldırılır; numaralı satırlar yapılacaklar listesine çevrilir.
    func duzenlemeyiBitir() {
        guard let metin = metinGorunumu else { return }
        let yazi = metin.string.trimmingCharacters(in: .whitespacesAndNewlines)
        let tur = duzenlemeTuru
        metniKaldir()
        // Esc ile bitince klavye, notu açmadan önceki uygulamaya dönsün (ayarlar penceresi açık değilse).
        if NSApp.isActive, !NSApp.windows.contains(where: { $0.isVisible && $0.styleMask.contains(.titled) }) {
            NSApp.deactivate()
        }
        if tur == .baslik {
            oge.metin = yazi
            pano.kaydet(oge)
            icerigiYenile()
            return
        }
        if yazi.isEmpty {
            pano.kaldir(self, animasyonlu: true)
            return
        }
        if let liste = Self.numaraliListe(yazi) {
            oge.metin = liste.metin
            oge.liste = liste.liste
        } else {
            oge.metin = yazi
            if let eski = oge.liste {
                let n = yazi.components(separatedBy: "\n").count
                oge.liste = (0..<n).map { $0 < eski.count ? eski[$0] : 0 }
            }
        }
        pano.kaydet(oge)
        icerigiYenile()
    }

    // MARK: - Test

    #if DEBUG
    /// Fareyle sürüklemenin aynısı: kart kalkar, kayarak gider, raptiye batar.
    func testSurukle(dx: CGFloat, dy: CGFloat) {
        let bas = oge.raptiye
        pano.onaGetir(self)
        eleAl()
        let adim = 36
        for i in 1...adim {
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.12 + Double(i) * 0.016) { [weak self] in
                guard let self else { return }
                let t = CGFloat(i) / CGFloat(adim)
                let e = t * t * (3 - 2 * t)
                self.pivotHedef = CGPoint(x: bas.x + dx * e, y: bas.y + dy * e)
                if i == adim {
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.25) { self.cak() }
                }
            }
        }
    }

    func testKutucuk(_ satir: Int) { kutucuguDegistir(satir) }

    func testYaz(_ yazi: String) {
        metinGorunumu?.insertText(yazi, replacementRange: metinGorunumu?.selectedRange() ?? NSRange(location: 0, length: 0))
    }

    /// Fizik testi için: kartın şu anki açısı ve raptiye yüksekliği.
    var testDurum: String { String(format: "aci=%.3f hiz=%.2f z=%.2f kalkma=%.2f", aci, aciHiz, raptiyeZ.deger, kalkma.deger) }
    #endif
}
