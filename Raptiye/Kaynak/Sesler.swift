import AppKit

/// Raptiye'nin sesleri koddan sentezlenir (hazır ses dosyası yok): gürültü, filtreler ve sönümlü titreşimler.
/// Her sesin birkaç çeşidi üretilir; art arda iğnelerken hep aynısı duyulmaz.
enum SesSentezi {
    static let ornekleme = 44_100.0

    /// Tekrarlanabilir beyaz gürültü (-1...1).
    struct Gurultu {
        private var durum: UInt64
        init(_ tohum: UInt64) { durum = tohum &* 0x9E37_79B9_7F4A_7C15 &+ 1 }
        mutating func sonraki() -> Double {
            durum = durum &* 6364136223846793005 &+ 1442695040888963407
            return Double(Int64(bitPattern: durum) >> 11) / Double(1 << 52)
        }
        mutating func aralik(_ a: Double, _ b: Double) -> Double { a + (b - a) * (sonraki() * 0.5 + 0.5) }
    }

    /// İkinci dereceden filtre (RBJ): alçak, yüksek ve bant geçiren.
    struct Filtre {
        enum Tur { case alcak, yuksek, bant }
        let tur: Tur
        var q: Double
        private var b0 = 0.0, b1 = 0.0, b2 = 0.0, a1 = 0.0, a2 = 0.0
        private var x1 = 0.0, x2 = 0.0, y1 = 0.0, y2 = 0.0

        init(_ tur: Tur, _ frekans: Double, q: Double = 0.707) {
            self.tur = tur
            self.q = q
            ayarla(frekans)
        }

        mutating func ayarla(_ frekans: Double) {
            let w = 2 * Double.pi * min(frekans, SesSentezi.ornekleme * 0.45) / SesSentezi.ornekleme
            let alfa = sin(w) / (2 * q), cw = cos(w), a0 = 1 + alfa
            switch tur {
            case .alcak: b0 = (1 - cw) / 2; b1 = 1 - cw; b2 = (1 - cw) / 2
            case .yuksek: b0 = (1 + cw) / 2; b1 = -(1 + cw); b2 = (1 + cw) / 2
            case .bant: b0 = alfa; b1 = 0; b2 = -alfa
            }
            b0 /= a0; b1 /= a0; b2 /= a0
            a1 = -2 * cw / a0
            a2 = (1 - alfa) / a0
        }

        mutating func isle(_ x: Double) -> Double {
            let y = b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2
            x2 = x1; x1 = x
            y2 = y1; y1 = y
            return y
        }
    }

    private static func tampon(_ saniye: Double) -> [Double] { [Double](repeating: 0, count: Int(saniye * ornekleme)) }

    /// `t0` anında başlayan, `tau` ile sönen sinüs (yumuşak başlangıçlı).
    private static func titresim(_ t: inout [Double], t0: Double, frekans: Double, tau: Double, genlik: Double, atak: Double = 0.0007) {
        let bas = Int(t0 * ornekleme)
        guard bas < t.count else { return }
        let faz = Double(bas % 97) * 0.37
        for i in bas..<t.count {
            let s = Double(i - bas) / ornekleme
            let zarf = exp(-s / tau) * (1 - exp(-s / atak))
            if zarf < 0.0005 && s > tau { break }
            t[i] += genlik * zarf * sin(2 * .pi * frekans * s + faz)
        }
    }

    /// `t0` anında süzülmüş gürültü patlaması.
    private static func patlama(_ t: inout [Double], t0: Double, tau: Double, genlik: Double, filtre: Filtre, gurultu: inout Gurultu) {
        var f = filtre
        let bas = Int(t0 * ornekleme)
        guard bas < t.count else { return }
        for i in bas..<t.count {
            let s = Double(i - bas) / ornekleme
            let zarf = exp(-s / tau) * (1 - exp(-s / 0.00015))
            if zarf < 0.0003 && s > tau { break }
            t[i] += genlik * zarf * f.isle(gurultu.sonraki())
        }
    }

    /// İğnenin mantara kayarken çıkardığı sürtünme: bant geçiren gürültü, frekansı kayabilir.
    private static func surtunme(_ t: inout [Double], t0: Double, sure: Double, genlik: Double, basFrekans: Double, sonFrekans: Double,
                                 q: Double, gurultu: inout Gurultu) {
        var f = Filtre(.bant, basFrekans, q: q)
        let bas = Int(t0 * ornekleme), son = min(t.count, Int((t0 + sure) * ornekleme))
        guard bas < son else { return }
        var titreme = 1.0
        for i in bas..<son {
            let u = Double(i - bas) / Double(son - bas)
            if i % 32 == 0 { f.ayarla(basFrekans + (sonFrekans - basFrekans) * u) }
            if i % 90 == 0 { titreme = gurultu.aralik(0.55, 1.0) }
            let zarf = min(1, u * 5) * min(1, (1 - u) * 8) * titreme
            t[i] += genlik * zarf * f.isle(gurultu.sonraki())
        }
    }

    /// Raptiye batar: önce iğne kâğıdı delip mantara kayar, sonra plastik baş kâğıda oturur ("tok").
    static func batma(_ tohum: UInt64) -> [Double] {
        var g = Gurultu(tohum)
        var t = tampon(0.16)
        // Kâğıdın delindiği an
        patlama(&t, t0: 0.002, tau: 0.0006, genlik: 0.16, filtre: Filtre(.yuksek, 3200), gurultu: &g)
        // İğne mantara kayıyor
        let kayma = g.aralik(0.018, 0.03)
        surtunme(&t, t0: 0.003, sure: kayma, genlik: 0.11, basFrekans: 2100, sonFrekans: 1500, q: 0.9, gurultu: &g)
        // Baş oturur: çarpma tıkı, plastik başın tınısı, mantar ve duvarın boğuk gövdesi
        let t0 = 0.003 + kayma
        patlama(&t, t0: t0, tau: 0.0005, genlik: 0.5, filtre: Filtre(.yuksek, 1500), gurultu: &g)
        let bas = g.aralik(2300, 3000)
        titresim(&t, t0: t0, frekans: bas, tau: 0.0035, genlik: 0.18)
        titresim(&t, t0: t0, frekans: bas * 1.62, tau: 0.002, genlik: 0.07)
        titresim(&t, t0: t0, frekans: g.aralik(150, 185), tau: 0.0095, genlik: 0.3, atak: 0.0009)
        titresim(&t, t0: t0, frekans: g.aralik(390, 460), tau: 0.0065, genlik: 0.2)
        patlama(&t, t0: t0, tau: 0.012, genlik: 0.55, filtre: Filtre(.alcak, 1200), gurultu: &g)
        return t
    }

    /// Raptiye sökülür: yükselen kısa bir sürtünme, iğne çıkınca hafif bir "pıt".
    static func sokme(_ tohum: UInt64) -> [Double] {
        var g = Gurultu(tohum)
        var t = tampon(0.16)
        let sure = g.aralik(0.055, 0.075)
        surtunme(&t, t0: 0.004, sure: sure, genlik: 0.2, basFrekans: 1400, sonFrekans: 3800, q: 2.4, gurultu: &g)
        let t0 = 0.004 + sure
        patlama(&t, t0: t0, tau: 0.0004, genlik: 0.32, filtre: Filtre(.yuksek, 2000), gurultu: &g)
        titresim(&t, t0: t0, frekans: g.aralik(900, 1100), tau: 0.007, genlik: 0.2)
        titresim(&t, t0: t0, frekans: g.aralik(200, 240), tau: 0.01, genlik: 0.15)
        return t
    }

    /// Mıknatıs buzdolabı kapağına yapışır: sert plastik "klak" ve kapağın boğuk "güm"ü.
    static func miknatis(_ tohum: UInt64) -> [Double] {
        var g = Gurultu(tohum)
        var t = tampon(0.14)
        let t0 = 0.003
        patlama(&t, t0: t0, tau: 0.00035, genlik: 0.7, filtre: Filtre(.yuksek, 1000), gurultu: &g)
        titresim(&t, t0: t0, frekans: g.aralik(1800, 2100), tau: 0.005, genlik: 0.3)
        titresim(&t, t0: t0, frekans: g.aralik(3200, 3700), tau: 0.003, genlik: 0.18)
        titresim(&t, t0: t0, frekans: g.aralik(95, 120), tau: 0.02, genlik: 0.25, atak: 0.001)
        titresim(&t, t0: t0, frekans: g.aralik(240, 280), tau: 0.018, genlik: 0.15)
        return t
    }

    /// Mıknatıs çekilir: kapaktan ayrılırken küçük, boğuk bir tık.
    static func miknatisCekme(_ tohum: UInt64) -> [Double] {
        var g = Gurultu(tohum)
        var t = tampon(0.08)
        patlama(&t, t0: 0.002, tau: 0.0006, genlik: 0.25, filtre: Filtre(.yuksek, 800), gurultu: &g)
        titresim(&t, t0: 0.002, frekans: g.aralik(130, 150), tau: 0.015, genlik: 0.2)
        return t
    }

    /// Çıkartma bastırılır: yumuşak bir "pat" ve hafif yapışkan çıtırtı.
    static func yapisma(_ tohum: UInt64) -> [Double] {
        var g = Gurultu(tohum)
        var t = tampon(0.12)
        patlama(&t, t0: 0.002, tau: 0.018, genlik: 0.5, filtre: Filtre(.alcak, 700), gurultu: &g)
        for _ in 0..<6 {
            patlama(&t, t0: g.aralik(0.004, 0.045), tau: 0.0003, genlik: 0.05, filtre: Filtre(.yuksek, 3000), gurultu: &g)
        }
        return t
    }

    /// Kalemle kutucuk işaretlenir: kısa, kuru bir "çıt" ve kağıtta kalem sürtünmesi.
    static func isaret(_ tohum: UInt64) -> [Double] {
        var g = Gurultu(tohum)
        var t = tampon(0.09)
        surtunme(&t, t0: 0.002, sure: 0.035, genlik: 0.12, basFrekans: 2600, sonFrekans: 3600, q: 1.2, gurultu: &g)
        patlama(&t, t0: 0.036, tau: 0.0005, genlik: 0.28, filtre: Filtre(.yuksek, 2200), gurultu: &g)
        titresim(&t, t0: 0.036, frekans: g.aralik(700, 900), tau: 0.006, genlik: 0.08)
        return t
    }

    /// Takvim yaprağı koparılır: art arda kâğıt lifi çıtırtıları ve gazete kâğıdı hışırtısı ("cırt").
    static func yirtilma(_ tohum: UInt64) -> [Double] {
        var g = Gurultu(tohum)
        var t = tampon(0.34)
        let sure = g.aralik(0.2, 0.26)
        surtunme(&t, t0: 0.005, sure: sure, genlik: 0.16, basFrekans: 1800, sonFrekans: 3400, q: 0.8, gurultu: &g)
        var an = 0.006
        while an < 0.006 + sure {
            let u = (an - 0.006) / sure
            let guc = 0.12 + 0.5 * sin(Double.pi * u)
            patlama(&t, t0: an, tau: g.aralik(0.0002, 0.0006), genlik: guc * g.aralik(0.4, 1), filtre: Filtre(.yuksek, g.aralik(1500, 3500)), gurultu: &g)
            an += g.aralik(0.0015, 0.007)
        }
        // Son kopuş
        patlama(&t, t0: 0.006 + sure, tau: 0.0012, genlik: 0.55, filtre: Filtre(.bant, 2600, q: 0.9), gurultu: &g)
        return t
    }

    /// Kart panodan kalkarken kağıdın hafif hışırtısı.
    static func kalkma(_ tohum: UInt64) -> [Double] {
        var g = Gurultu(tohum)
        var t = tampon(0.1)
        surtunme(&t, t0: 0.002, sure: 0.075, genlik: 0.07, basFrekans: 3200, sonFrekans: 4200, q: 0.7, gurultu: &g)
        return t
    }

    /// Örnekleri tepe değeri `tepe` olacak şekilde ölçekler, sonunu yumuşatır ve 16 bit WAV yapar.
    static func wav(_ ornekler: [Double], tepe: Double = 0.85) -> Data {
        var o = ornekler
        let enBuyuk = o.map(abs).max() ?? 1
        let carpan = enBuyuk > 0 ? tepe / enBuyuk : 1
        let sonum = min(o.count, Int(0.006 * ornekleme))
        for i in 0..<o.count {
            o[i] *= carpan
            let kalan = o.count - i
            if kalan < sonum { o[i] *= Double(kalan) / Double(sonum) }
        }
        var veri = Data()
        func ekle<T: FixedWidthInteger>(_ deger: T) { withUnsafeBytes(of: deger.littleEndian) { veri.append(contentsOf: $0) } }
        let baytlar = UInt32(o.count * 2)
        veri.append(contentsOf: Array("RIFF".utf8)); ekle(UInt32(36) + baytlar)
        veri.append(contentsOf: Array("WAVE".utf8))
        veri.append(contentsOf: Array("fmt ".utf8)); ekle(UInt32(16)); ekle(UInt16(1)); ekle(UInt16(1))
        ekle(UInt32(ornekleme)); ekle(UInt32(ornekleme) * 2); ekle(UInt16(2)); ekle(UInt16(16))
        veri.append(contentsOf: Array("data".utf8)); ekle(baytlar)
        for x in o { ekle(Int16(max(-1, min(1, x)) * 32_767)) }
        return veri
    }
}

/// Seslerin çeşitlerini bir kez üretip saklar ve çalar.
@MainActor
final class RaptiyeSesleri {
    enum Tur: CaseIterable { case batma, sokme, miknatis, miknatisCekme, yapisma, kalkma, isaret, yirtilma }

    private var cesitler: [Tur: [NSSound]] = [:]
    private var calanlar: [NSSound] = []

    private static func uret(_ tur: Tur, _ tohum: UInt64) -> [Double] {
        switch tur {
        case .batma: SesSentezi.batma(tohum)
        case .sokme: SesSentezi.sokme(tohum)
        case .miknatis: SesSentezi.miknatis(tohum)
        case .miknatisCekme: SesSentezi.miknatisCekme(tohum)
        case .yapisma: SesSentezi.yapisma(tohum)
        case .kalkma: SesSentezi.kalkma(tohum)
        case .isaret: SesSentezi.isaret(tohum)
        case .yirtilma: SesSentezi.yirtilma(tohum)
        }
    }

    /// Her türün varsayılan ses düzeyi.
    private static func duzey(_ tur: Tur) -> Float {
        switch tur {
        case .batma: 0.55
        case .sokme: 0.45
        case .miknatis: 0.5
        case .miknatisCekme: 0.35
        case .yapisma: 0.4
        case .kalkma: 0.22
        case .isaret: 0.3
        case .yirtilma: 0.5
        }
    }

    func cal(_ tur: Tur) {
        if cesitler[tur] == nil {
            cesitler[tur] = (1...5).compactMap { NSSound(data: SesSentezi.wav(Self.uret(tur, UInt64($0) &* 7919))) }
        }
        guard let kaynak = cesitler[tur]?.randomElement(), let ses = kaynak.copy() as? NSSound else { return }
        ses.volume = Self.duzey(tur) * Float.random(in: 0.85...1.0)
        calanlar.removeAll { !$0.isPlaying }
        calanlar.append(ses)
        ses.play()
    }

    #if DEBUG
    /// Sesleri dinlemek için WAV dosyası olarak yazar.
    static func dosyalaraYaz(_ klasor: URL) {
        let adlar: [(Tur, String)] = [(.batma, "raptiye-batma"), (.sokme, "raptiye-sokme"), (.miknatis, "miknatis"),
                                      (.miknatisCekme, "miknatis-cekme"), (.yapisma, "cikartma"), (.kalkma, "kagit-kalkma")]
        for (tur, ad) in adlar {
            for n in 1...2 {
                try? SesSentezi.wav(uret(tur, UInt64(n) &* 7919)).write(to: klasor.appendingPathComponent("\(ad)-\(n).wav"))
            }
        }
    }
    #endif
}
