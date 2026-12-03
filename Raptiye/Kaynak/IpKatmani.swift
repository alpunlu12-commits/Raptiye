import AppKit
import Ortak

/// İplerin çizildiği görünüm. Tıklama almaz: ipin rengi ve çözülmesi kartın sağ tık menüsünden.
@MainActor
final class IpGorunumu: NSView {
    override init(frame: NSRect) {
        super.init(frame: frame)
        wantsLayer = true
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) { nil }

    override var isFlipped: Bool { false }
    override func hitTest(_ point: NSPoint) -> NSView? { nil }
}

/// Raptiyeler arasına gerilmiş ipler (dedektif panosu gibi). Ekran başına bir pencere, kartların üstünde;
/// ip, raptiyenin dibine dolanır, raptiyenin başı açıkta kalır. Raptiyeler hareket ettikçe ipler izler.
@MainActor
final class IpKatmani {
    private unowned let pano: PanoDenetleyici
    private var pencereler: [MasaustuPenceresi] = []
    private var katmanlar: [UUID: [CAShapeLayer]] = [:]
    private var geciciKatmanlar: [CAShapeLayer] = []
    private var gorunur = false

    init(pano: PanoDenetleyici) {
        self.pano = pano
    }

    // MARK: - Pencereler

    private func pencereleriKur() {
        let ekranlar = NSScreen.screens
        if pencereler.count == ekranlar.count, zip(pencereler, ekranlar).allSatisfy({ $0.frame == $1.frame }) { return }
        pencereler.forEach { $0.close() }
        katmanlar.removeAll()
        geciciKatmanlar.removeAll()
        pencereler = ekranlar.map { ekran in
            // Ekranı kaplayan bu pencere hiçbir tıklamayı almaz (MasaustuPenceresi zaten tıklamaları geçirir):
            // masaüstü ikonları ve kartlar her zamanki gibi tıklanır.
            let pencere = MasaustuPenceresi(cerceve: ekran.frame, katman: .ikonlarinUstu(sira: 6))
            let gorunum = IpGorunumu(frame: NSRect(origin: .zero, size: ekran.frame.size))
            pencere.contentView = gorunum
            if gorunur { pencere.orderFront(nil) }
            return pencere
        }
        for ip in pano.depo.baglantilar { katmanEkle(ip) }
        hepsiniGuncelle()
    }

    func goster() {
        gorunur = true
        pencereleriKur()
        pencereler.forEach { $0.orderFront(nil) }
        hepsiniGuncelle()
    }

    func gizle() {
        gorunur = false
        pencereler.forEach { $0.orderOut(nil) }
    }

    func ekranlarDegisti() {
        guard gorunur else { return }
        pencereleriKur()
    }

    // MARK: - İpler

    private func yeniKatman(renk: UInt32) -> CAShapeLayer {
        let k = CAShapeLayer()
        k.fillColor = nil
        k.strokeColor = MantarCizici.renk(renk)
        k.lineWidth = 2.1
        k.lineCap = .round
        k.lineJoin = .round
        k.shadowColor = CGColor(gray: 0, alpha: 1)
        k.shadowOpacity = 0.45
        k.shadowRadius = 1.3
        k.shadowOffset = CGSize(width: 1.2, height: -2)
        k.actions = ["path": NSNull(), "strokeColor": NSNull(), "hidden": NSNull()]
        return k
    }

    private func katmanEkle(_ ip: IpBaglantisi) {
        guard katmanlar[ip.id] == nil else { return }
        let renk = IpBaglantisi.renkler[min(max(ip.renk, 0), IpBaglantisi.renkler.count - 1)].renk
        katmanlar[ip.id] = pencereler.map { pencere in
            let k = yeniKatman(renk: renk)
            pencere.contentView?.layer?.addSublayer(k)
            return k
        }
    }

    func ekle(_ ip: IpBaglantisi) {
        pencereleriKur()
        katmanEkle(ip)
        guncelle(ip)
    }

    func kaldir(_ id: UUID) {
        katmanlar[id]?.forEach { $0.removeFromSuperlayer() }
        katmanlar[id] = nil
    }

    func renkDegisti(_ ip: IpBaglantisi) {
        let renk = MantarCizici.renk(IpBaglantisi.renkler[min(max(ip.renk, 0), IpBaglantisi.renkler.count - 1)].renk)
        katmanlar[ip.id]?.forEach { $0.strokeColor = renk }
    }

    /// Bir kartın raptiyesi oynadı: ona bağlı ipler yeniden çizilir.
    func kartOynadi(_ id: UUID) {
        for ip in pano.depo.baglantilar where ip.a == id || ip.b == id { guncelle(ip) }
    }

    func hepsiniGuncelle() {
        for ip in pano.depo.baglantilar { guncelle(ip) }
    }

    private func guncelle(_ ip: IpBaglantisi) {
        guard let katman = katmanlar[ip.id] else { return }
        guard let a = pano.raptiyeYeri(ip.a), let b = pano.raptiyeYeri(ip.b) else {
            katman.forEach { $0.isHidden = true }
            return
        }
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        for (i, pencere) in pencereler.enumerated() where i < katman.count {
            let o = pencere.frame.origin
            katman[i].isHidden = false
            katman[i].path = Self.yol(CGPoint(x: a.nokta.x - o.x, y: a.nokta.y - o.y), a.yaricap,
                                      CGPoint(x: b.nokta.x - o.x, y: b.nokta.y - o.y), b.yaricap)
        }
        CATransaction.commit()
    }

    /// İp: raptiyelerin dibine dolanan halkalar ve aralarında hafifçe sarkan, gergin bir eğri.
    static func yol(_ p: CGPoint, _ rp: CGFloat, _ q: CGPoint, _ rq: CGFloat) -> CGPath {
        let yol = CGMutablePath()
        let d = hypot(q.x - p.x, q.y - p.y)
        yol.addEllipse(in: CGRect(x: p.x - rp, y: p.y - rp, width: 2 * rp, height: 2 * rp))
        yol.addEllipse(in: CGRect(x: q.x - rq, y: q.y - rq, width: 2 * rq, height: 2 * rq))
        guard d > rp + rq + 2 else { return yol }
        let u = CGPoint(x: (q.x - p.x) / d, y: (q.y - p.y) / d)
        let a = CGPoint(x: p.x + u.x * rp, y: p.y + u.y * rp)
        let b = CGPoint(x: q.x - u.x * rq, y: q.y - u.y * rq)
        let sarkma = min(22, d * 0.03)
        let orta = CGPoint(x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 - sarkma)
        yol.move(to: a)
        yol.addQuadCurve(to: b, control: CGPoint(x: 2 * orta.x - (a.x + b.x) / 2, y: 2 * orta.y - (a.y + b.y) / 2))
        return yol
    }

    /// Genel koordinattaki bir noktanın yakınındaki ip (sağ tık ve çift tık için).
    func ipBul(_ nokta: CGPoint) -> IpBaglantisi? {
        var enIyi: (IpBaglantisi, CGFloat)?
        for ip in pano.depo.baglantilar {
            guard let a = pano.raptiyeYeri(ip.a), let b = pano.raptiyeYeri(ip.b) else { continue }
            let d = hypot(b.nokta.x - a.nokta.x, b.nokta.y - a.nokta.y)
            let sarkma = min(22, d * 0.03)
            let orta = CGPoint(x: (a.nokta.x + b.nokta.x) / 2, y: (a.nokta.y + b.nokta.y) / 2 - sarkma)
            let kontrol = CGPoint(x: 2 * orta.x - (a.nokta.x + b.nokta.x) / 2, y: 2 * orta.y - (a.nokta.y + b.nokta.y) / 2)
            for i in 0...40 {
                let t = CGFloat(i) / 40, s = 1 - t
                let x = s * s * a.nokta.x + 2 * s * t * kontrol.x + t * t * b.nokta.x
                let y = s * s * a.nokta.y + 2 * s * t * kontrol.y + t * t * b.nokta.y
                let mesafe = hypot(x - nokta.x, y - nokta.y)
                if mesafe < 5, enIyi == nil || mesafe < enIyi!.1 { enIyi = (ip, mesafe) }
            }
        }
        return enIyi?.0
    }

    // MARK: - Çekilen ip

    /// Raptiyeden çekilmekte olan ip (ucu farede). `uc` nil ise gizlenir.
    func geciciIp(bas: (nokta: CGPoint, yaricap: CGFloat)?, uc: CGPoint?) {
        pencereleriKur()
        if geciciKatmanlar.isEmpty {
            geciciKatmanlar = pencereler.map { pencere in
                let k = yeniKatman(renk: IpBaglantisi.renkler[0].renk)
                k.lineDashPattern = nil
                pencere.contentView?.layer?.addSublayer(k)
                return k
            }
        }
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        for (i, pencere) in pencereler.enumerated() where i < geciciKatmanlar.count {
            guard let bas, let uc else {
                geciciKatmanlar[i].isHidden = true
                continue
            }
            let o = pencere.frame.origin
            geciciKatmanlar[i].isHidden = false
            geciciKatmanlar[i].path = Self.yol(CGPoint(x: bas.nokta.x - o.x, y: bas.nokta.y - o.y), bas.yaricap,
                                               CGPoint(x: uc.x - o.x, y: uc.y - o.y), 1.5)
        }
        CATransaction.commit()
        if bas != nil { pencereler.forEach { if !$0.isVisible { $0.orderFront(nil) } } }
    }
}
