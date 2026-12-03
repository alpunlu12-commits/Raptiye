import AppKit
import CoreImage

/// Tekrarlanabilir rastgele sayı üreteci: aynı tohum, aynı mantar dokusu.
struct MantarRastgele {
    private var durum: UInt64

    init(tohum: UInt64) { durum = tohum &+ 0x9E37_79B9_7F4A_7C15 }

    mutating func sonraki() -> UInt64 {
        durum &+= 0x9E37_79B9_7F4A_7C15
        var z = durum
        z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
        z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
        return z ^ (z >> 31)
    }

    mutating func sayi(_ a: CGFloat, _ b: CGFloat) -> CGFloat {
        a + (b - a) * CGFloat(Double(sonraki() >> 11) / Double(UInt64(1) << 53))
    }
}

/// Raptiye'nin bütün çizimleri: mantar dokusu, ahşap çerçeve, raptiyeler ve kartlar.
/// Hazır görsel kullanılmaz, hepsi koddan üretilir. İkon üreticisi de bu dosyayı kullanır.
/// Bütün ölçüler nokta (pt) cinsindendir; `olcek` ekranın piksel yoğunluğudur.
enum MantarCizici {
    static let renkUzayi = CGColorSpace(name: CGColorSpace.sRGB)!
    /// Not yazılarının mürekkebi.
    static let murekkep: UInt32 = 0x1F2A44
    static let notFontu = "Noteworthy-Bold"
    static let raptiyeBoyutu = CGSize(width: 44, height: 44)

    static let raptiyeRenkleri: [(ad: String, renk: UInt32)] = [
        ("Kırmızı", 0xE53935), ("Mavi", 0x1E88E5), ("Yeşil", 0x43A047), ("Sarı", 0xFDD835),
        ("Turuncu", 0xFB8C00), ("Mor", 0x8E24AA), ("Beyaz", 0xF2F2F2),
    ]
    static let notRenkleri: [(ad: String, renk: UInt32)] = [
        ("Sarı", 0xFFE873), ("Pembe", 0xFFB8CB), ("Mavi", 0xAEDCFF), ("Yeşil", 0xC6F0A9), ("Turuncu", 0xFFCB8E), ("Beyaz", 0xFAF8F2),
    ]

    /// Çizilmiş bir kart: resmi, boyutu ve raptiyenin kart üzerindeki yeri (sol alt köşeden, y yukarı).
    struct Kart {
        let resim: CGImage
        var boyut: CGSize
        var raptiye: CGPoint
        /// Asıl kartın (kağıt, fotoğraf) resim içindeki yeri; ip ya da kıskaç eklenince resim yukarı uzar.
        var icerik: CGRect? = nil
        /// Raptiye (ya da mıknatıs) çizilsin mi? Yapışık kartlarda çizilmez.
        var raptiyeli = true
        /// Kartın şekli şeffaf (çıkartma, nesne, tek raptiye): gölge resmin kendisinden alınır.
        var seffaf = false
        /// Yapılacaklar listesinin kutucukları: hangi satır, kart üzerinde nerede.
        var kutucuklar: [(satir: Int, alan: CGRect)] = []

        var icerikKutusu: CGRect { icerik ?? CGRect(origin: .zero, size: boyut) }

        /// Aynı resim, `s` kat büyük gösterilecek (resim zaten `s` kat çözünürlükte çizilmiş olmalı).
        func olceklendi(_ s: CGFloat) -> Kart {
            var k = self
            k.boyut = CGSize(width: boyut.width * s, height: boyut.height * s)
            k.raptiye = CGPoint(x: raptiye.x * s, y: raptiye.y * s)
            let ic = icerikKutusu
            k.icerik = CGRect(x: ic.minX * s, y: ic.minY * s, width: ic.width * s, height: ic.height * s)
            k.kutucuklar = kutucuklar.map { ($0.satir, CGRect(x: $0.alan.minX * s, y: $0.alan.minY * s, width: $0.alan.width * s, height: $0.alan.height * s)) }
            return k
        }
    }

    // MARK: - Yardımcılar

    static func renk(_ h: UInt32, _ a: CGFloat = 1) -> CGColor {
        CGColor(colorSpace: renkUzayi, components: [
            CGFloat((h >> 16) & 0xFF) / 255, CGFloat((h >> 8) & 0xFF) / 255, CGFloat(h & 0xFF) / 255, a,
        ])!
    }

    /// İki rengi karıştırır (`t` = 0 ise `a`, 1 ise `b`).
    static func karistir(_ a: UInt32, _ b: UInt32, _ t: CGFloat) -> UInt32 {
        func kanal(_ kaydir: UInt32) -> UInt32 {
            let x = CGFloat((a >> kaydir) & 0xFF), y = CGFloat((b >> kaydir) & 0xFF)
            return UInt32(max(0, min(255, (x + (y - x) * t).rounded())))
        }
        return (kanal(16) << 16) | (kanal(8) << 8) | kanal(0)
    }

    static func gradyan(_ renkler: [CGColor], _ konumlar: [CGFloat]) -> CGGradient {
        CGGradient(colorsSpace: renkUzayi, colors: renkler as CFArray, locations: konumlar)!
    }

    /// Nokta biriminde çizilen, `olcek` kat çözünürlüklü şeffaf bağlam.
    static func baglam(_ boyut: CGSize, _ olcek: CGFloat) -> CGContext {
        let c = CGContext(
            data: nil,
            width: max(1, Int((boyut.width * olcek).rounded(.up))),
            height: max(1, Int((boyut.height * olcek).rounded(.up))),
            bitsPerComponent: 8, bytesPerRow: 0, space: renkUzayi,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        )!
        c.scaleBy(x: olcek, y: olcek)
        c.interpolationQuality = .high
        return c
    }

    /// Bütün gürültü üretimi için tek bağlam (her seferinde yenisi bellekte iz bırakıyor). İş parçacığı güvenlidir.
    static let ciBaglami = CIContext(options: [.useSoftwareRenderer: false, .cacheIntermediates: false])

    static func gurultu(_ genislik: Int, _ yukseklik: Int, bulanik: CGFloat = 0, kontrast: CGFloat = 1.1) -> CGImage? {
        guard genislik > 0, yukseklik > 0, let uretec = CIFilter(name: "CIRandomGenerator")?.outputImage else { return nil }
        let alan = CGRect(x: 0, y: 0, width: genislik, height: yukseklik)
        var resim = uretec.cropped(to: alan)
            .applyingFilter("CIColorControls", parameters: [kCIInputSaturationKey: 0, kCIInputContrastKey: kontrast])
        if bulanik > 0 {
            resim = resim.clampedToExtent().applyingGaussianBlur(sigma: Double(bulanik)).cropped(to: alan)
        }
        return ciBaglami.createCGImage(resim, from: alan)
    }

    /// Kağıtlara hafif doku vermek için bir kez üretilen gren.
    static let kagitGreni: CGImage? = gurultu(512, 512, bulanik: 0.6)

    static func greniUygula(_ c: CGContext, _ alan: CGRect, alfa: CGFloat) {
        guard let gren = kagitGreni else { return }
        c.saveGState()
        c.setBlendMode(.overlay)
        c.setAlpha(alfa)
        c.draw(gren, in: alan)
        c.restoreGState()
    }

    static func font(_ ad: String, _ boy: CGFloat) -> NSFont {
        NSFont(name: ad, size: boy) ?? .systemFont(ofSize: boy, weight: .medium)
    }

    static func yaziOzellikleri(font: NSFont, renk r: UInt32, alfa: CGFloat = 0.92, hizalama: NSTextAlignment,
                                satir: CGFloat? = nil) -> [NSAttributedString.Key: Any] {
        let stil = NSMutableParagraphStyle()
        stil.alignment = hizalama
        if let satir {
            // Çizgili kağıtta her satır bir çizgiye otursun.
            stil.minimumLineHeight = satir
            stil.maximumLineHeight = satir
        } else {
            stil.lineHeightMultiple = 0.9
        }
        stil.lineBreakMode = .byWordWrapping
        return [.font: font, .foregroundColor: NSColor(cgColor: renk(r, alfa)) ?? .black, .paragraphStyle: stil]
    }

    /// Metnin `alan`a sığdığı en büyük punto (`enBuyuk` ile `enKucuk` arasında).
    static func sigan(_ metin: String, fontAdi: String, alan: CGSize, enBuyuk: CGFloat, enKucuk: CGFloat, hizalama: NSTextAlignment = .left) -> NSFont {
        var boy = enBuyuk
        while boy > enKucuk {
            let f = font(fontAdi, boy)
            let yazi = NSAttributedString(string: metin, attributes: yaziOzellikleri(font: f, renk: murekkep, hizalama: hizalama))
            let r = yazi.boundingRect(with: CGSize(width: alan.width, height: 10_000), options: [.usesLineFragmentOrigin, .usesFontLeading])
            if r.height <= alan.height { return f }
            boy -= 1
        }
        return font(fontAdi, enKucuk)
    }

    /// Metni `alan`ın içine yazar (üstten başlar; `dikeyOrtala` ise ortalar). Sığmayan kısım kesilir.
    static func yaz(_ metin: String, _ c: CGContext, alan: CGRect, font: NSFont, renk r: UInt32, alfa: CGFloat = 0.92,
                    hizalama: NSTextAlignment, dikeyOrtala: Bool = false, satir: CGFloat? = nil, ustuCizili: Bool = false) {
        var ozellik = yaziOzellikleri(font: font, renk: r, alfa: alfa, hizalama: hizalama, satir: satir)
        if ustuCizili {
            ozellik[.strikethroughStyle] = NSUnderlineStyle.single.rawValue
            ozellik[.strikethroughColor] = NSColor(cgColor: renk(r, min(1, alfa + 0.25))) ?? .black
        }
        let yazi = NSAttributedString(string: metin, attributes: ozellik)
        var hedef = alan
        if dikeyOrtala {
            let h = ceil(yazi.boundingRect(with: CGSize(width: alan.width, height: 10_000), options: [.usesLineFragmentOrigin, .usesFontLeading]).height)
            if h < alan.height {
                hedef = CGRect(x: alan.minX, y: alan.minY + (alan.height - h) / 2, width: alan.width, height: h + 2)
            }
        }
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(cgContext: c, flipped: false)
        yazi.draw(in: hedef)
        NSGraphicsContext.restoreGraphicsState()
    }

    /// Resmi kutunun içine oranını bozmadan sığdırır.
    static func sigdir(_ resim: CGImage, _ kutu: CGRect) -> CGRect {
        let oran = CGFloat(resim.width) / CGFloat(max(1, resim.height))
        if oran > kutu.width / kutu.height {
            let h = kutu.width / oran
            return CGRect(x: kutu.minX, y: kutu.midY - h / 2, width: kutu.width, height: h)
        }
        let w = kutu.height * oran
        return CGRect(x: kutu.midX - w / 2, y: kutu.minY, width: w, height: kutu.height)
    }

    // MARK: - Mantar

    private struct Ton {
        let taban: UInt32, acik: UInt32, koyu: UInt32, gozenek: UInt32
    }

    private static let tonlar: [Ton] = [
        Ton(taban: 0xCB9A63, acik: 0xEDCB9A, koyu: 0x9E6B3F, gozenek: 0x5E3B1E),
        Ton(taban: 0xB5824F, acik: 0xD9AC75, koyu: 0x845530, gozenek: 0x45280F),
        Ton(taban: 0x8F603A, acik: 0xB4844F, koyu: 0x633F21, gozenek: 0x2F1B0B),
    ]

    /// Preslenmiş mantar levhası: renkli lekeler, açık ve koyu kırıntılar, gözenekler, ince gren.
    /// `cerceveUst` verilirse ahşap çerçeve de aynı resme çizilir (ekran başına tek resim, daha az bellek).
    /// Ekran boyunda üretildiği için arka planda (ana iş parçacığı dışında) çağrılabilir.
    static func mantar(boyut: CGSize, olcek: CGFloat, ton tonNo: Int, tohum: UInt64 = 7, cerceveUst: CGFloat? = nil, iri: Bool = false) -> CGImage {
        let t = tonlar[min(max(tonNo, 0), tonlar.count - 1)]
        let w = boyut.width, h = boyut.height
        let tum = CGRect(origin: .zero, size: boyut)
        let c = baglam(boyut, olcek)
        c.setFillColor(renk(t.taban))
        c.fill(tum)
        var r = MantarRastgele(tohum: tohum)

        // 1. Büyük, yumuşak lekeler: levha hiçbir yerde tek renk değildir.
        if let leke = gurultu(max(2, Int(w / 26)), max(2, Int(h / 26)), bulanik: 1.2) {
            c.saveGState()
            c.setBlendMode(.softLight)
            c.setAlpha(0.55)
            c.draw(leke, in: tum)
            c.restoreGState()
        }
        for _ in 0..<Int(w * h / 22_000) {
            let m = CGPoint(x: r.sayi(-40, w + 40), y: r.sayi(-40, h + 40))
            let yaricap = r.sayi(24, 90)
            let lekeRengi = r.sayi(0, 1) < 0.5 ? renk(t.koyu, r.sayi(0.05, 0.14)) : renk(t.acik, r.sayi(0.05, 0.12))
            c.drawRadialGradient(gradyan([lekeRengi, lekeRengi.copy(alpha: 0)!], [0, 1]),
                                 startCenter: m, startRadius: 0, endCenter: m, endRadius: yaricap, options: [])
        }

        // İri taneli mantar: koyu zeminde sık, köşeli kırıntılar (aralarındaki boşluklar koyu kalır).
        if iri { iriKirintilar(c, boyut: boyut, t: t, r: &r) }

        // 2. Sık taneler: farklı iriliklerde gürültü katmanları üst üste (preslenmiş mantar kırıntısı görünümü).
        for (irilik, alfa) in iri ? [(CGFloat(6.5), CGFloat(0.35)), (2.2, 0.3)] : [(CGFloat(3.4), CGFloat(0.5)), (1.7, 0.42)] {
            if let tane = gurultu(max(2, Int(w / irilik)), max(2, Int(h / irilik)), kontrast: 1.7) {
                c.saveGState()
                c.interpolationQuality = .low
                c.setBlendMode(.overlay)
                c.setAlpha(alfa)
                c.draw(tane, in: tum)
                c.restoreGState()
            }
        }

        // 3. Kırıntılar: çoğu küçük, bazıları iri; açık ve koyu.
        for i in 0..<Int(w * h / 60) {
            let x = r.sayi(0, w), y = r.sayi(0, h)
            let s = pow(r.sayi(0, 1), 2.4) * 2.8 + 0.45
            let acikMi = i % 3 != 0
            c.setFillColor(acikMi ? renk(t.acik, r.sayi(0.16, 0.5)) : renk(t.koyu, r.sayi(0.22, 0.55)))
            c.fillEllipse(in: CGRect(x: x, y: y, width: s * r.sayi(0.6, 1.5), height: s * r.sayi(0.6, 1.5)))
        }

        // 4. Gözenekler: seyrek, koyu, düzensiz.
        for _ in 0..<Int(w * h / 1100) {
            let x = r.sayi(0, w), y = r.sayi(0, h), s = r.sayi(0.7, 2.2)
            c.setFillColor(renk(t.gozenek, r.sayi(0.3, 0.65)))
            c.fillEllipse(in: CGRect(x: x, y: y, width: s * r.sayi(0.8, 1.7), height: s * r.sayi(0.6, 1.2)))
        }

        // 5. İnce gren.
        if let gren = gurultu(Int(w), Int(h), bulanik: 0.5) {
            c.saveGState()
            c.setBlendMode(.overlay)
            c.setAlpha(0.22)
            c.draw(gren, in: tum)
            c.restoreGState()
        }

        // 6. Işık: üstten hafif aydınlık, kenarlara doğru kararma.
        c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0.07), renk(0xFFFFFF, 0), renk(0x000000, 0.07)], [0, 0.5, 1]),
                             start: CGPoint(x: 0, y: h), end: .zero, options: [])
        let m = CGPoint(x: w / 2, y: h / 2)
        c.drawRadialGradient(gradyan([renk(0x000000, 0), renk(0x000000, 0.2)], [0.55, 1]),
                             startCenter: m, startRadius: 0, endCenter: m, endRadius: hypot(w, h) / 2, options: [])
        if let cerceveUst { cerceveCiz(c, boyut: boyut, ust: cerceveUst) }
        ciBaglami.clearCaches()
        return c.makeImage()!
    }

    private static func iriKirintilar(_ c: CGContext, boyut: CGSize, t: Ton, r: inout MantarRastgele) {
        let w = boyut.width, h = boyut.height
        c.setFillColor(renk(karistir(t.koyu, 0x000000, 0.25), 0.55))
        c.fill(CGRect(origin: .zero, size: boyut))
        let sayi = Int(w * h / 13)
        for _ in 0..<sayi {
            let m = CGPoint(x: r.sayi(-4, w + 4), y: r.sayi(-4, h + 4))
            let yaricap = r.sayi(1.5, 4.2)
            let kose = 5 + Int(r.sayi(0, 3))
            let yol = CGMutablePath()
            for k in 0..<kose {
                let a = CGFloat(k) / CGFloat(kose) * 2 * .pi + r.sayi(-0.3, 0.3)
                let rr = yaricap * r.sayi(0.6, 1.15)
                let p = CGPoint(x: m.x + cos(a) * rr, y: m.y + sin(a) * rr)
                if k == 0 { yol.move(to: p) } else { yol.addLine(to: p) }
            }
            yol.closeSubpath()
            let aydinlik = r.sayi(0, 1)
            let ton = aydinlik < 0.18 ? karistir(t.koyu, t.taban, r.sayi(0, 0.6))
                : aydinlik < 0.75 ? karistir(t.taban, t.acik, r.sayi(0, 0.7))
                : karistir(t.acik, 0xFFFFFF, r.sayi(0, 0.25))
            c.addPath(yol)
            c.setFillColor(renk(ton, r.sayi(0.75, 1)))
            c.fillPath()
        }
    }

    // MARK: - Ahşap çerçeve

    static let cerceveKalinligi: CGFloat = 18

    /// Ekranın kenarlarını saran, köşeleri 45° birleşen ahşap çerçeve; ortası şeffaf.
    /// `ust`: menü çubuğunun yüksekliği. Üst çıta menü çubuğunun altında biter, menü çubuğunun arkası da ahşapla dolar.
    private static func cerceveCiz(_ c: CGContext, boyut: CGSize, ust: CGFloat) {
        let k = cerceveKalinligi
        let w = boyut.width, h = boyut.height
        let dis = CGRect(origin: .zero, size: boyut)
        let ic = CGRect(x: k, y: k, width: w - 2 * k, height: h - ust - 2 * k)

        // 1. Çerçevenin mantara düşen gölgesi.
        c.saveGState()
        c.clip(to: ic)
        let halka = CGMutablePath()
        halka.addRect(ic.insetBy(dx: -80, dy: -80))
        halka.addRect(ic)
        c.setShadow(offset: CGSize(width: 0, height: -2), blur: 12, color: renk(0x000000, 0.6))
        c.addPath(halka)
        c.setFillColor(renk(0x000000))
        c.fillPath(using: .evenOdd)
        c.restoreGState()

        // 2. Dört çıta.
        let parcalar: [(noktalar: [CGPoint], yatay: Bool, disKenar: CGPoint, icKenar: CGPoint)] = [
            ([CGPoint(x: dis.minX, y: dis.minY), CGPoint(x: dis.maxX, y: dis.minY), CGPoint(x: ic.maxX, y: ic.minY), CGPoint(x: ic.minX, y: ic.minY)],
             true, CGPoint(x: 0, y: dis.minY), CGPoint(x: 0, y: ic.minY)),
            ([CGPoint(x: dis.minX, y: dis.maxY), CGPoint(x: ic.minX, y: ic.maxY), CGPoint(x: ic.maxX, y: ic.maxY), CGPoint(x: dis.maxX, y: dis.maxY)],
             true, CGPoint(x: 0, y: dis.maxY), CGPoint(x: 0, y: ic.maxY)),
            ([CGPoint(x: dis.minX, y: dis.minY), CGPoint(x: ic.minX, y: ic.minY), CGPoint(x: ic.minX, y: ic.maxY), CGPoint(x: dis.minX, y: dis.maxY)],
             false, CGPoint(x: dis.minX, y: 0), CGPoint(x: ic.minX, y: 0)),
            ([CGPoint(x: dis.maxX, y: dis.minY), CGPoint(x: dis.maxX, y: dis.maxY), CGPoint(x: ic.maxX, y: ic.maxY), CGPoint(x: ic.maxX, y: ic.minY)],
             false, CGPoint(x: dis.maxX, y: 0), CGPoint(x: ic.maxX, y: 0)),
        ]
        var r = MantarRastgele(tohum: 31)
        for parca in parcalar {
            let yol = CGMutablePath()
            yol.addLines(between: parca.noktalar)
            yol.closeSubpath()
            c.saveGState()
            c.addPath(yol)
            c.clip()
            let kutu = yol.boundingBox
            c.setFillColor(renk(0x8A5A30))
            c.fill(kutu)
            // Damarlar: çıta boyunca hafif dalgalanan ince çizgiler.
            let uzunluk = parca.yatay ? kutu.width : kutu.height
            let enine = parca.yatay ? kutu.height : kutu.width
            var konum: CGFloat = 0
            while konum < enine {
                let dalga = CGMutablePath()
                let f1 = r.sayi(0.003, 0.01), f2 = r.sayi(0.02, 0.05)
                let g1 = r.sayi(0.5, 2.4), g2 = r.sayi(0.1, 0.6), faz = r.sayi(0, 6.28)
                var t: CGFloat = 0
                while t <= uzunluk + 12 {
                    let sapma = konum + g1 * sin(t * f1 + faz) + g2 * sin(t * f2 + faz * 1.7)
                    let p = parca.yatay ? CGPoint(x: kutu.minX + t, y: kutu.minY + sapma) : CGPoint(x: kutu.minX + sapma, y: kutu.minY + t)
                    if t == 0 { dalga.move(to: p) } else { dalga.addLine(to: p) }
                    t += 12
                }
                c.addPath(dalga)
                c.setStrokeColor(renk(r.sayi(0, 1) < 0.5 ? 0x6B4220 : 0xA87545, r.sayi(0.25, 0.7)))
                c.setLineWidth(r.sayi(0.4, 1.6))
                c.strokePath()
                konum += r.sayi(1.2, 3.2)
            }
            // Yuvarlak profil: dış kenar koyu, ortası parlak, iç kenara doğru gölge.
            c.drawLinearGradient(
                gradyan([renk(0x000000, 0.3), renk(0xFFFFFF, 0.16), renk(0xFFFFFF, 0.03), renk(0x000000, 0.4)], [0, 0.18, 0.6, 1]),
                start: parca.disKenar, end: parca.icKenar, options: []
            )
            c.restoreGState()
        }
        // Köşe birleşimleri ve iç kenar çizgisi.
        c.setStrokeColor(renk(0x2A170A, 0.5))
        c.setLineWidth(1)
        c.strokeLineSegments(between: [
            CGPoint(x: dis.minX, y: dis.minY), CGPoint(x: ic.minX, y: ic.minY),
            CGPoint(x: dis.maxX, y: dis.minY), CGPoint(x: ic.maxX, y: ic.minY),
            CGPoint(x: dis.minX, y: dis.maxY), CGPoint(x: ic.minX, y: ic.maxY),
            CGPoint(x: dis.maxX, y: dis.maxY), CGPoint(x: ic.maxX, y: ic.maxY),
        ])
        c.setStrokeColor(renk(0x2A170A, 0.6))
        c.stroke(ic.insetBy(dx: -0.5, dy: -0.5), width: 1)
    }

    // MARK: - Raptiye

    /// Yukarıdan bakılan raptiye başı ve mantara düşen gölgesi. Raptiyenin battığı nokta resmin ortasıdır.
    static func raptiye(renkNo: Int, olcek: CGFloat, golgeli: Bool = true) -> CGImage {
        let b = raptiyeBoyutu
        let c = baglam(b, olcek)
        let m = CGPoint(x: b.width / 2, y: b.height / 2)
        let ana = raptiyeRenkleri[((renkNo % raptiyeRenkleri.count) + raptiyeRenkleri.count) % raptiyeRenkleri.count].renk
        let r: CGFloat = 9
        let bas = CGRect(x: m.x - r, y: m.y - r, width: 2 * r, height: 2 * r)

        // Gölge (iğnenin gölgesiyle birlikte). Kartlarda gölge ayrı katmanda çizilir, raptiye kalkınca uzaklaşır.
        c.saveGState()
        if golgeli { c.setShadow(offset: CGSize(width: 3.5, height: -4.5), blur: 3.5, color: renk(0x000000, 0.55)) }
        c.setFillColor(renk(ana))
        c.fillEllipse(in: bas)
        c.restoreGState()

        // Gövde: kenara doğru koyulaşan kubbe.
        c.saveGState()
        c.addEllipse(in: bas)
        c.clip()
        c.drawRadialGradient(
            gradyan([renk(karistir(ana, 0xFFFFFF, 0.45)), renk(ana), renk(karistir(ana, 0x000000, 0.45))], [0, 0.55, 1]),
            startCenter: CGPoint(x: m.x - 3, y: m.y + 3), startRadius: 0, endCenter: m, endRadius: r * 1.05,
            options: [.drawsAfterEndLocation]
        )
        // Tepedeki küçük ikinci kubbe.
        let tepe = CGRect(x: m.x - 5, y: m.y - 5, width: 10, height: 10)
        c.setStrokeColor(renk(karistir(ana, 0x000000, 0.35), 0.6))
        c.setLineWidth(0.8)
        c.strokeEllipse(in: tepe)
        c.restoreGState()

        // Parlama.
        c.setFillColor(renk(0xFFFFFF, 0.8))
        c.fillEllipse(in: CGRect(x: m.x - 5.5, y: m.y + 1.8, width: 4.6, height: 3.2))
        c.setFillColor(renk(0xFFFFFF, 0.35))
        c.fillEllipse(in: CGRect(x: m.x + 2.5, y: m.y - 5.5, width: 2.5, height: 2))
        return c.makeImage()!
    }

    // MARK: - Buzdolabı

    private static let buzdolabiRenkleri: [UInt32] = [0xF3F3EF, 0xF0E3C4, 0xBFE2D3]

    /// Buzdolabı kapağı: emaye, hafif "portakal kabuğu" dokusu ve çapraz yansıma.
    /// `kenarUst` verilirse kapının yuvarlak kenarı, çevresindeki gövde ve sağdaki krom kulp da çizilir.
    static func buzdolabi(boyut: CGSize, olcek: CGFloat, ton tonNo: Int, kenarUst: CGFloat? = nil) -> CGImage {
        let ana = buzdolabiRenkleri[min(max(tonNo, 0), buzdolabiRenkleri.count - 1)]
        let w = boyut.width, h = boyut.height
        let tum = CGRect(origin: .zero, size: boyut)
        let c = baglam(boyut, olcek)
        c.drawLinearGradient(
            gradyan([renk(karistir(ana, 0xFFFFFF, 0.4)), renk(ana), renk(karistir(ana, 0x000000, 0.08))], [0, 0.45, 1]),
            start: CGPoint(x: 0, y: h), end: .zero, options: []
        )
        if let doku = gurultu(max(2, Int(w / 1.5)), max(2, Int(h / 1.5)), bulanik: 0.9) {
            c.saveGState()
            c.setBlendMode(.overlay)
            c.setAlpha(0.07)
            c.draw(doku, in: tum)
            c.restoreGState()
        }
        // Yansıma: iki çapraz parlak bant.
        c.saveGState()
        c.setBlendMode(.screen)
        c.translateBy(x: w * 0.6, y: h * 0.5)
        c.rotate(by: 0.42)
        for (konum, genislik, alfa) in [(CGFloat(0), w * 0.16, CGFloat(0.22)), (w * 0.2, w * 0.04, 0.16)] {
            c.drawLinearGradient(
                gradyan([renk(0xFFFFFF, 0), renk(0xFFFFFF, alfa), renk(0xFFFFFF, 0)], [0, 0.5, 1]),
                start: CGPoint(x: konum - genislik, y: 0), end: CGPoint(x: konum + genislik, y: 0), options: []
            )
        }
        c.restoreGState()
        let m = CGPoint(x: w / 2, y: h / 2)
        c.drawRadialGradient(gradyan([renk(0x000000, 0), renk(0x000000, 0.1)], [0.6, 1]),
                             startCenter: m, startRadius: 0, endCenter: m, endRadius: hypot(w, h) / 2, options: [])
        if let kenarUst { kapiKenari(c, boyut: boyut, ust: kenarUst, ana: ana) }
        ciBaglami.clearCaches()
        return c.makeImage()!
    }

    private static func kapiKenari(_ c: CGContext, boyut: CGSize, ust: CGFloat, ana: UInt32) {
        let w = boyut.width, h = boyut.height
        let kapi = CGRect(x: 7, y: 7, width: w - 14, height: h - ust - 14)
        let kose: CGFloat = 26
        let kapiYolu = CGPath(roundedRect: kapi, cornerWidth: kose, cornerHeight: kose, transform: nil)
        // Kapının çevresi: gövde ve aradaki koyu boşluk (menü çubuğunun arkası da gövde).
        let dis = CGMutablePath()
        dis.addRect(CGRect(origin: .zero, size: boyut))
        dis.addPath(kapiYolu)
        c.addPath(dis)
        c.setFillColor(renk(karistir(ana, 0x000000, 0.55)))
        c.fillPath(using: .evenOdd)
        // Kapının bombeli kenarı: içe doğru yumuşak gölge, en dışta ince parlak çizgi.
        c.saveGState()
        c.addPath(kapiYolu)
        c.clip()
        let halka = CGMutablePath()
        halka.addRect(kapi.insetBy(dx: -40, dy: -40))
        halka.addPath(kapiYolu)
        c.setShadow(offset: CGSize(width: 0, height: -1.5), blur: 16, color: renk(0x000000, 0.4))
        c.addPath(halka)
        c.setFillColor(renk(0x000000))
        c.fillPath(using: .evenOdd)
        c.restoreGState()
        c.setStrokeColor(renk(0xFFFFFF, 0.55))
        c.setLineWidth(1)
        c.addPath(CGPath(roundedRect: kapi.insetBy(dx: 1.5, dy: 1.5), cornerWidth: kose - 1.5, cornerHeight: kose - 1.5, transform: nil))
        c.strokePath()
        // Krom kulp: sağ kenarda, iki ayağa oturan kalın dikey çubuk.
        let uzunluk = min(kapi.height * 0.4, 440)
        let kulp = CGRect(x: kapi.maxX - 50, y: kapi.midY - uzunluk / 2, width: 22, height: uzunluk)
        let ayaklar = [CGRect(x: kulp.minX - 3, y: kulp.minY - 2, width: kulp.width + 6, height: 30),
                       CGRect(x: kulp.minX - 3, y: kulp.maxY - 28, width: kulp.width + 6, height: 30)]
        func krom(_ yol: CGPath, _ r: CGRect, koyu: Bool) {
            c.saveGState()
            c.addPath(yol)
            c.clip()
            let renkler = koyu
                ? [renk(0x5F646B), renk(0xD9DDE2), renk(0x989DA4), renk(0x50555C)]
                : [renk(0x7F848B), renk(0xF7F9FB), renk(0xB4B9BF), renk(0x666B72)]
            c.drawLinearGradient(gradyan(renkler, [0, 0.35, 0.68, 1]), start: CGPoint(x: r.minX, y: 0), end: CGPoint(x: r.maxX, y: 0), options: [])
            c.restoreGState()
        }
        let kulpYolu = CGPath(roundedRect: kulp, cornerWidth: 11, cornerHeight: 11, transform: nil)
        let ayakYollari = ayaklar.map { CGPath(roundedRect: $0, cornerWidth: 6, cornerHeight: 6, transform: nil) }
        // Gölge: kulp kapıdan biraz uzakta durur.
        c.saveGState()
        c.setShadow(offset: CGSize(width: -6, height: -9), blur: 14, color: renk(0x000000, 0.4))
        c.setFillColor(renk(0xBFC3C8))
        c.addPath(kulpYolu)
        ayakYollari.forEach(c.addPath)
        c.fillPath()
        c.restoreGState()
        for (yol, r) in zip(ayakYollari, ayaklar) { krom(yol, r, koyu: true) }
        krom(kulpYolu, kulp, koyu: false)
        c.setStrokeColor(renk(0x000000, 0.18))
        c.setLineWidth(1)
        c.addPath(kulpYolu)
        c.strokePath()
    }

    /// Yuvarlak buzdolabı mıknatısı ve kapıya düşen gölgesi. Tuttuğu nokta resmin ortasıdır.
    static func miknatis(renkNo: Int, olcek: CGFloat, golgeli: Bool = true) -> CGImage {
        let b = raptiyeBoyutu
        let c = baglam(b, olcek)
        let m = CGPoint(x: b.width / 2, y: b.height / 2)
        let ana = raptiyeRenkleri[((renkNo % raptiyeRenkleri.count) + raptiyeRenkleri.count) % raptiyeRenkleri.count].renk
        let r: CGFloat = 12.5
        let govde = CGRect(x: m.x - r, y: m.y - r, width: 2 * r, height: 2 * r)
        c.saveGState()
        if golgeli { c.setShadow(offset: CGSize(width: 1.5, height: -3.5), blur: 4.5, color: renk(0x000000, 0.45)) }
        c.setFillColor(renk(karistir(ana, 0x000000, 0.3)))
        c.fillEllipse(in: govde)
        c.restoreGState()
        // Yan yüz (kalınlık) ve düz üst yüz.
        c.saveGState()
        c.addEllipse(in: govde)
        c.clip()
        c.drawLinearGradient(gradyan([renk(karistir(ana, 0xFFFFFF, 0.2)), renk(karistir(ana, 0x000000, 0.35))], [0, 1]),
                             start: CGPoint(x: 0, y: govde.maxY), end: CGPoint(x: 0, y: govde.minY), options: [])
        let ust = govde.insetBy(dx: 2.2, dy: 2.2).offsetBy(dx: 0, dy: 0.8)
        c.addEllipse(in: ust)
        c.clip()
        c.drawLinearGradient(gradyan([renk(karistir(ana, 0xFFFFFF, 0.3)), renk(ana), renk(karistir(ana, 0x000000, 0.1))], [0, 0.6, 1]),
                             start: CGPoint(x: ust.minX, y: ust.maxY), end: CGPoint(x: ust.maxX, y: ust.minY), options: [])
        c.restoreGState()
        // Plastik parlaması.
        c.setFillColor(renk(0xFFFFFF, 0.55))
        c.fillEllipse(in: CGRect(x: m.x - 7.5, y: m.y + 3.5, width: 8, height: 4.2))
        c.setFillColor(renk(0xFFFFFF, 0.25))
        c.fillEllipse(in: CGRect(x: m.x + 3, y: m.y - 8, width: 4, height: 2.6))
        return c.makeImage()!
    }

    // MARK: - Kartlar

    static let notBoyutu = CGSize(width: 188, height: 188)
    static let cizgiliBoyutu = CGSize(width: 220, height: 280)
    static let satirAraligi: CGFloat = 22

    /// Notun yazı düzeni: kağıdın (yazı sığmıyorsa uzamış) boyu, yazı alanı, yazı tipi ve yapılacaklar satırları.
    /// Kart çizilirken de düzenlenirken de aynısı kullanılır.
    struct NotDuzeni {
        let boyut: CGSize
        let alan: CGRect
        let font: NSFont
        let satir: CGFloat?
        /// Yapılacaklar listesinde satırlar: yazı, yeri, kutucuğun yeri (başlık satırında nil), durumu (-1 başlık, 0 açık, 1 bitti).
        let satirlar: [(metin: String, alan: CGRect, kutu: CGRect?, durum: Int)]
    }

    static func notDuzeni(_ metin: String, liste: [Int]?, boyut taban: CGSize, cizgili: Bool) -> NotDuzeni {
        let w = taban.width
        func yaziAlani(_ h: CGFloat) -> CGRect {
            cizgili ? CGRect(x: 32, y: 8, width: w - 44, height: h - 50)
                : CGRect(x: w * 0.09, y: h * 0.085, width: w * 0.82, height: h * 0.915 - 36)
        }
        let ilk = yaziAlani(taban.height)
        let satirMetinleri = metin.components(separatedBy: "\n")
        let listeli = liste != nil
        func durum(_ i: Int) -> Int { i < (liste?.count ?? 0) ? liste![i] : 0 }
        // Yazı tipi: çizgili yaprakta sabit; yapışkan notta sığan en büyük punto, en küçük 14'e kadar. Daha da sığmazsa kağıt uzar.
        let f: NSFont
        if cizgili {
            f = font(notFontu, 16)
        } else {
            let carpan = min(max(sqrt(w * taban.height) / 188, 0.75), 2)
            f = sigan(metin.isEmpty ? "A" : metin, fontAdi: notFontu, alan: CGSize(width: ilk.width - (listeli ? 22 : 0), height: ilk.height),
                      enBuyuk: (24 * carpan).rounded(), enKucuk: (14 * min(carpan, 1.3)).rounded())
        }
        let satirYuksekligi: CGFloat? = cizgili ? satirAraligi : nil
        let ozellik = yaziOzellikleri(font: f, renk: murekkep, hizalama: .left, satir: satirYuksekligi)
        func yukseklik(_ s: String, _ genislik: CGFloat) -> CGFloat {
            ceil(NSAttributedString(string: s.isEmpty ? " " : s, attributes: ozellik)
                .boundingRect(with: CGSize(width: max(10, genislik), height: 100_000), options: [.usesLineFragmentOrigin, .usesFontLeading]).height)
        }
        let girinti: CGFloat = listeli ? ceil(f.pointSize * 1.25) : 0
        var olculer: [CGFloat] = []
        var toplam: CGFloat = 0
        if listeli {
            for (i, s) in satirMetinleri.enumerated() {
                let y = yukseklik(s, durum(i) >= 0 ? ilk.width - girinti : ilk.width)
                olculer.append(y)
                toplam += y
            }
        } else if !metin.isEmpty {
            toplam = yukseklik(metin, ilk.width)
        }
        var h = taban.height
        if toplam > ilk.height {
            h = cizgili ? ceil(toplam + 50 + 6) : ceil((toplam + 6 + 36) / 0.915)
        }
        let alan = yaziAlani(h)
        var satirlar: [(metin: String, alan: CGRect, kutu: CGRect?, durum: Int)] = []
        if listeli {
            var ust = alan.maxY
            let ilkSatir = satirYuksekligi ?? ceil((f.ascender - f.descender + f.leading) * 0.9)
            let k = ceil(f.pointSize * 0.72)
            for (i, s) in satirMetinleri.enumerated() {
                let d = durum(i)
                let x0 = d >= 0 ? alan.minX + girinti : alan.minX
                let yaziYeri = CGRect(x: x0, y: ust - olculer[i], width: alan.maxX - x0, height: olculer[i])
                let kutu = d >= 0 ? CGRect(x: alan.minX + 1, y: ust - ilkSatir / 2 - k / 2 - (cizgili ? 2 : 0), width: k, height: k) : nil
                satirlar.append((s, yaziYeri, kutu, d))
                ust -= olculer[i]
            }
        }
        return NotDuzeni(boyut: CGSize(width: w, height: h), alan: alan, font: f, satir: satirYuksekligi, satirlar: satirlar)
    }

    /// El çizimi kutucuk; işaretliyse kırmızı kalemle tik.
    private static func kutucukCiz(_ c: CGContext, _ k: CGRect, isaretli: Bool, tohum: UInt64) {
        var r = MantarRastgele(tohum: tohum)
        c.saveGState()
        c.setLineCap(.round)
        c.setLineJoin(.round)
        c.setStrokeColor(renk(murekkep, 0.85))
        c.setLineWidth(max(1.2, k.width * 0.11))
        let koseler = [CGPoint(x: k.minX, y: k.minY), CGPoint(x: k.maxX, y: k.minY), CGPoint(x: k.maxX, y: k.maxY), CGPoint(x: k.minX, y: k.maxY)]
            .map { CGPoint(x: $0.x + r.sayi(-0.6, 0.6), y: $0.y + r.sayi(-0.6, 0.6)) }
        c.move(to: koseler[0])
        for p in koseler.dropFirst() { c.addLine(to: p) }
        c.addLine(to: CGPoint(x: koseler[0].x + 0.5, y: koseler[0].y + 0.4))
        c.strokePath()
        if isaretli {
            c.setStrokeColor(renk(0xC62828, 0.9))
            c.setLineWidth(max(1.6, k.width * 0.16))
            c.move(to: CGPoint(x: k.minX + k.width * 0.15, y: k.midY))
            c.addLine(to: CGPoint(x: k.minX + k.width * 0.42, y: k.minY + k.height * 0.12))
            c.addQuadCurve(to: CGPoint(x: k.maxX + k.width * 0.35, y: k.maxY + k.height * 0.45),
                           control: CGPoint(x: k.minX + k.width * 0.7, y: k.midY + k.height * 0.2))
            c.strokePath()
        }
        c.restoreGState()
    }

    /// Defter yaprağı: üst kenarı koparılmış gibi tırtıklı.
    private static func yaprakYolu(_ b: CGSize) -> CGPath {
        let yol = CGMutablePath()
        yol.move(to: .zero)
        yol.addLine(to: CGPoint(x: b.width, y: 0))
        var x = b.width
        var r = MantarRastgele(tohum: UInt64(b.width * 7 + b.height))
        yol.addLine(to: CGPoint(x: x, y: b.height - 5))
        while x > 0 {
            x -= r.sayi(3, 6)
            yol.addLine(to: CGPoint(x: max(0, x), y: b.height - r.sayi(1, 6)))
        }
        yol.closeSubpath()
        return yol
    }

    /// Not kağıdı: yapışkan not ya da çizgili defter yaprağı. `metin` nil ise yazısız (düzenlenirken).
    /// Kağıdın boyu `olcuMetni`ne (yoksa `metin`e) göre uzar. `liste` verilirse satırlar yapılacaklar listesi olarak çizilir.
    static func notKarti(metin: String?, renkNo: Int, olcek: CGFloat, boyut: CGSize? = nil, cizgili: Bool = false,
                         liste: [Int]? = nil, olcuMetni: String? = nil) -> Kart {
        let taban = boyut ?? (cizgili ? cizgiliBoyutu : notBoyutu)
        let duzen = notDuzeni(olcuMetni ?? metin ?? "", liste: liste, boyut: taban, cizgili: cizgili)
        let b = duzen.boyut
        let c = baglam(b, olcek)
        let tum = CGRect(origin: .zero, size: b)
        if cizgili {
            c.saveGState()
            c.addPath(yaprakYolu(b))
            c.clip()
            c.drawLinearGradient(gradyan([renk(0xFFFFFC), renk(0xF6F5EE)], [0, 1]), start: CGPoint(x: 0, y: b.height), end: CGPoint(x: b.width, y: 0), options: [])
            var y = duzen.alan.maxY - 19
            c.setFillColor(renk(0x6FA8DC, 0.5))
            while y > 6 {
                c.fill(CGRect(x: 0, y: y, width: b.width, height: 0.8))
                y -= satirAraligi
            }
            c.setFillColor(renk(0xE06666, 0.55))
            c.fill(CGRect(x: 25, y: 0, width: 1, height: b.height))
            greniUygula(c, tum, alfa: 0.06)
            c.restoreGState()
        } else {
            let ana = notRenkleri[((renkNo % notRenkleri.count) + notRenkleri.count) % notRenkleri.count].renk
            c.drawLinearGradient(
                gradyan([renk(karistir(ana, 0xFFFFFF, 0.22)), renk(ana), renk(karistir(ana, 0x000000, 0.05))], [0, 0.45, 1]),
                start: CGPoint(x: 0, y: b.height), end: CGPoint(x: b.width, y: 0), options: []
            )
            // Üstteki yapışkan şerit biraz daha koyu.
            c.setFillColor(renk(0x000000, 0.035))
            c.fill(CGRect(x: 0, y: b.height - 30, width: b.width, height: 30))
            // Sağ alt köşe hafifçe kalkık.
            c.drawLinearGradient(gradyan([renk(0x000000, 0), renk(0x000000, 0.09)], [0, 1]),
                                 start: CGPoint(x: b.width * 0.72, y: b.height * 0.28), end: CGPoint(x: b.width, y: 0), options: [])
            greniUygula(c, tum, alfa: 0.08)
        }
        var kutucuklar: [(satir: Int, alan: CGRect)] = []
        if let metin, !metin.isEmpty {
            if liste != nil {
                let gercek = metin == (olcuMetni ?? metin) ? duzen : notDuzeni(metin, liste: liste, boyut: taban, cizgili: cizgili)
                for (i, satir) in gercek.satirlar.enumerated() {
                    let bitti = satir.durum == 1
                    if let k = satir.kutu {
                        kutucukCiz(c, k, isaretli: bitti, tohum: UInt64(i * 31 + 7))
                        kutucuklar.append((i, k.insetBy(dx: -6, dy: -6)))
                    }
                    yaz(satir.metin, c, alan: satir.alan, font: gercek.font, renk: murekkep, alfa: bitti ? 0.45 : 0.92,
                        hizalama: .left, satir: gercek.satir, ustuCizili: bitti)
                }
            } else {
                yaz(metin, c, alan: duzen.alan, font: duzen.font, renk: murekkep, hizalama: .left, satir: duzen.satir)
            }
        }
        return Kart(resim: c.makeImage()!, boyut: b, raptiye: CGPoint(x: b.width / 2, y: b.height - (cizgili ? 18 : 14)), kutucuklar: kutucuklar)
    }

    /// Polaroidin başlık alanı (kart üzerinde): düzenleyici de burayı kullanır.
    static func polaroidBaslikAlani(ic: CGSize) -> CGRect {
        let kenar = (ic.width * 0.0625).rounded()
        let alt = max(40, ic.width * 0.261).rounded()
        return CGRect(x: 10, y: 5, width: ic.width + 2 * kenar - 20, height: alt - 9)
    }

    /// Polaroid fotoğraf: beyaz çerçeve, altında el yazısıyla başlık.
    /// `ic`: fotoğraf alanının boyu (verilmezse 176 genişlik, fotoğrafın oranı). Fotoğraf alanı doldurur, taşanı kırpılır.
    static func polaroid(foto: CGImage?, baslik: String, olcek: CGFloat, ic icBoyu: CGSize? = nil) -> Kart {
        let oran = foto.map { CGFloat($0.width) / CGFloat(max(1, $0.height)) } ?? 4.0 / 3.0
        let icG: CGFloat = icBoyu?.width ?? 176
        let icY = icBoyu?.height ?? (icG / min(max(oran, 0.72), 1.6)).rounded()
        let kenar: CGFloat = (icG * 0.0625).rounded()
        let alt: CGFloat = max(40, icG * 0.261).rounded()
        let b = CGSize(width: icG + 2 * kenar, height: icY + kenar + alt)
        let c = baglam(b, olcek)
        c.drawLinearGradient(gradyan([renk(0xFFFFFF), renk(0xF1EEE6)], [0, 1]),
                             start: CGPoint(x: 0, y: b.height), end: CGPoint(x: b.width, y: 0), options: [])
        let ic = CGRect(x: kenar, y: alt, width: icG, height: icY)
        c.setFillColor(renk(0x26262A))
        c.fill(ic)
        if let foto {
            c.saveGState()
            c.clip(to: ic)
            let fo = CGFloat(foto.width) / CGFloat(max(1, foto.height))
            let r: CGRect
            if fo > ic.width / ic.height {
                let w = ic.height * fo
                r = CGRect(x: ic.midX - w / 2, y: ic.minY, width: w, height: ic.height)
            } else {
                let h = ic.width / fo
                r = CGRect(x: ic.minX, y: ic.midY - h / 2, width: ic.width, height: h)
            }
            c.draw(foto, in: r)
            c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0.1), renk(0xFFFFFF, 0)], [0, 1]),
                                 start: CGPoint(x: ic.minX, y: ic.maxY), end: CGPoint(x: ic.midX, y: ic.midY), options: [])
            c.restoreGState()
        }
        c.setStrokeColor(renk(0x000000, 0.12))
        c.stroke(ic.insetBy(dx: 0.5, dy: 0.5), width: 1)
        if !baslik.isEmpty {
            let alan = CGRect(x: 10, y: 5, width: b.width - 20, height: alt - 9)
            yaz(baslik, c, alan: alan, font: sigan(baslik, fontAdi: notFontu, alan: alan.size, enBuyuk: 16, enKucuk: 11, hizalama: .center),
                renk: murekkep, hizalama: .center, dikeyOrtala: true)
        }
        greniUygula(c, CGRect(origin: .zero, size: b), alfa: 0.05)
        return Kart(resim: c.makeImage()!, boyut: b, raptiye: CGPoint(x: b.width / 2, y: b.height - max(7, kenar * 0.65)))
    }

    static func fisKagidi(_ c: CGContext, _ b: CGSize) {
        c.setFillColor(renk(0xFDFBF4))
        c.fill(CGRect(origin: .zero, size: b))
        c.setFillColor(renk(0x6FA8DC, 0.22))
        var y = b.height - 26 - 16
        while y > 6 {
            c.fill(CGRect(x: 0, y: y, width: b.width, height: 0.8))
            y -= 16
        }
        c.setFillColor(renk(0xE06666, 0.55))
        c.fill(CGRect(x: 0, y: b.height - 26, width: b.width, height: 1.2))
        greniUygula(c, CGRect(origin: .zero, size: b), alfa: 0.06)
    }

    /// Dosya fişi: önizleme ya da dosya ikonu, altında dosyanın adı.
    static func dosyaKarti(onizleme: CGImage?, ad: String, olcek: CGFloat) -> Kart {
        let b = CGSize(width: 172, height: 156)
        let c = baglam(b, olcek)
        fisKagidi(c, b)
        if let onizleme {
            let r = sigdir(onizleme, CGRect(x: (b.width - 100) / 2, y: 50, width: 100, height: 72))
            c.saveGState()
            c.setShadow(offset: CGSize(width: 0, height: -1.5), blur: 3, color: renk(0x000000, 0.25))
            c.draw(onizleme, in: r)
            c.restoreGState()
        }
        let alan = CGRect(x: 10, y: 6, width: b.width - 20, height: 40)
        yaz(ad, c, alan: alan, font: sigan(ad, fontAdi: notFontu, alan: alan.size, enBuyuk: 14, enKucuk: 10, hizalama: .center),
            renk: murekkep, hizalama: .center, dikeyOrtala: true)
        return Kart(resim: c.makeImage()!, boyut: b, raptiye: CGPoint(x: b.width / 2, y: b.height - 13))
    }

    /// Bağlantı fişi: sayfanın başlığı ve alan adı.
    static func baglantiKarti(baslik: String, alanAdi: String, olcek: CGFloat) -> Kart {
        let b = CGSize(width: 204, height: 126)
        let c = baglam(b, olcek)
        fisKagidi(c, b)
        let alan = CGRect(x: 12, y: 34, width: b.width - 24, height: 60)
        yaz(baslik, c, alan: alan, font: sigan(baslik, fontAdi: notFontu, alan: alan.size, enBuyuk: 18, enKucuk: 11, hizalama: .center),
            renk: murekkep, hizalama: .center, dikeyOrtala: true)
        let mavi: UInt32 = 0x2F5DA8
        if let sembol = NSImage(systemSymbolName: "link", accessibilityDescription: nil)?
            .withSymbolConfiguration(NSImage.SymbolConfiguration(pointSize: 11, weight: .semibold)
                .applying(NSImage.SymbolConfiguration(paletteColors: [NSColor(cgColor: renk(mavi)) ?? .systemBlue]))) {
            NSGraphicsContext.saveGraphicsState()
            NSGraphicsContext.current = NSGraphicsContext(cgContext: c, flipped: false)
            sembol.draw(in: CGRect(x: 14, y: 11, width: 14, height: 14))
            NSGraphicsContext.restoreGraphicsState()
        }
        yaz(alanAdi, c, alan: CGRect(x: 32, y: 7, width: b.width - 44, height: 22), font: font("MarkerFelt-Thin", 14),
            renk: mavi, alfa: 1, hizalama: .left)
        return Kart(resim: c.makeImage()!, boyut: b, raptiye: CGPoint(x: b.width / 2, y: b.height - 13))
    }

    // MARK: - Cep

    static let cepBoyutu = CGSize(width: 190, height: 138)

    /// Sürüklerken sağ alt köşede beliren küçük mantar cep.
    static func cep(olcek: CGFloat, buzdolabi: Bool = false) -> CGImage {
        let b = cepBoyutu
        let c = baglam(b, olcek)
        let dis = CGRect(origin: .zero, size: b).insetBy(dx: 8, dy: 8)
        let disYol = CGPath(roundedRect: dis, cornerWidth: 10, cornerHeight: 10, transform: nil)
        c.saveGState()
        c.setShadow(offset: CGSize(width: 0, height: -4), blur: 10, color: renk(0x000000, 0.45))
        c.addPath(disYol)
        c.setFillColor(renk(buzdolabi ? 0x55575A : 0x8A5A30))
        c.fillPath()
        c.restoreGState()
        c.saveGState()
        c.addPath(disYol)
        c.clip()
        if buzdolabi {
            c.drawLinearGradient(gradyan([renk(0x6A6D71), renk(0x45474A)], [0, 1]), start: CGPoint(x: 0, y: dis.maxY), end: CGPoint(x: 0, y: dis.minY), options: [])
        } else {
            c.drawLinearGradient(gradyan([renk(0xA8703F), renk(0x7E4F28)], [0, 1]), start: CGPoint(x: 0, y: dis.maxY), end: CGPoint(x: 0, y: dis.minY), options: [])
        }
        c.restoreGState()
        let ic = dis.insetBy(dx: buzdolabi ? 5 : 9, dy: buzdolabi ? 5 : 9)
        c.saveGState()
        c.addPath(CGPath(roundedRect: ic, cornerWidth: buzdolabi ? 8 : 3, cornerHeight: buzdolabi ? 8 : 3, transform: nil))
        c.clip()
        c.draw(buzdolabi ? self.buzdolabi(boyut: ic.size, olcek: olcek, ton: 0) : mantar(boyut: ic.size, olcek: olcek, ton: 1, tohum: 3), in: ic)
        let halka = CGMutablePath()
        halka.addRect(ic.insetBy(dx: -30, dy: -30))
        halka.addRect(ic)
        c.setShadow(offset: CGSize(width: 0, height: -1.5), blur: 5, color: renk(0x000000, 0.55))
        c.addPath(halka)
        c.setFillColor(renk(0x000000))
        c.fillPath(using: .evenOdd)
        c.restoreGState()

        c.saveGState()
        c.translateBy(x: b.width / 2, y: b.height / 2 - 4)
        c.rotate(by: -0.05)
        let not = CGRect(x: -60, y: -37, width: 120, height: 74)
        c.saveGState()
        c.setShadow(offset: CGSize(width: 1, height: -2), blur: 3, color: renk(0x000000, 0.35))
        c.setFillColor(renk(0xFFE873))
        c.fill(not)
        c.restoreGState()
        // Yazı raptiyenin altında kalsın.
        yaz(buzdolabi ? "Buraya bırak,\nyapıştırayım" : "Buraya bırak,\niğneleyeyim", c, alan: CGRect(x: not.minX + 6, y: not.minY + 3, width: not.width - 12, height: not.height - 20),
            font: font(notFontu, 13), renk: murekkep, hizalama: .center, dikeyOrtala: true)
        c.draw(buzdolabi ? miknatis(renkNo: 1, olcek: olcek) : raptiye(renkNo: 0, olcek: olcek),
               in: CGRect(x: -raptiyeBoyutu.width / 2, y: not.maxY - 8 - raptiyeBoyutu.height / 2,
                          width: raptiyeBoyutu.width, height: raptiyeBoyutu.height))
        c.restoreGState()
        return c.makeImage()!
    }

    // MARK: - Örnek fotoğraf ve ikon

    /// Çekim için örnek panoya konan fotoğraf: Boğaz'da gün batımı (koddan çizilir).
    static func ornekFoto() -> CGImage {
        let b = CGSize(width: 360, height: 270)
        let c = baglam(b, 2)
        let ufuk: CGFloat = 112
        c.drawLinearGradient(gradyan([renk(0x2B1E5A), renk(0xB64F7A), renk(0xF59A5B), renk(0xFFD38A)], [0, 0.45, 0.8, 1]),
                             start: CGPoint(x: 0, y: b.height), end: CGPoint(x: 0, y: ufuk),
                             options: [.drawsAfterEndLocation, .drawsBeforeStartLocation])
        c.setFillColor(renk(0xFFF1C9))
        c.fillEllipse(in: CGRect(x: 236, y: ufuk - 6, width: 52, height: 52))
        c.drawLinearGradient(gradyan([renk(0xE38B6A), renk(0x5A3D7A), renk(0x24204A)], [0, 0.4, 1]),
                             start: CGPoint(x: 0, y: ufuk), end: .zero, options: [])
        for i in 0..<10 {
            c.setFillColor(renk(0xFFE3A6, 0.55 - CGFloat(i) * 0.045))
            let g = 34 - CGFloat(i) * 2.6
            c.fill(CGRect(x: 262 - g / 2, y: ufuk - 6 - CGFloat(i) * 10, width: g, height: 2.4))
        }
        // Karşı kıyı: tepeler, kubbeler, minareler.
        let siluet = renk(0x3A2350)
        c.setFillColor(siluet)
        let kiyi = CGMutablePath()
        kiyi.move(to: CGPoint(x: 0, y: ufuk))
        kiyi.addLine(to: CGPoint(x: 0, y: ufuk + 14))
        kiyi.addQuadCurve(to: CGPoint(x: 120, y: ufuk + 10), control: CGPoint(x: 60, y: ufuk + 28))
        kiyi.addQuadCurve(to: CGPoint(x: 360, y: ufuk + 8), control: CGPoint(x: 250, y: ufuk + 22))
        kiyi.addLine(to: CGPoint(x: 360, y: ufuk))
        kiyi.closeSubpath()
        c.addPath(kiyi)
        c.fillPath()
        c.fillEllipse(in: CGRect(x: 52, y: ufuk + 14, width: 30, height: 26))
        c.fillEllipse(in: CGRect(x: 40, y: ufuk + 12, width: 14, height: 12))
        c.fillEllipse(in: CGRect(x: 80, y: ufuk + 12, width: 14, height: 12))
        for x in [CGFloat(32), 100] {
            c.fill(CGRect(x: x, y: ufuk + 10, width: 3.4, height: 40))
            c.move(to: CGPoint(x: x - 0.6, y: ufuk + 50))
            c.addLine(to: CGPoint(x: x + 1.7, y: ufuk + 58))
            c.addLine(to: CGPoint(x: x + 4, y: ufuk + 50))
            c.fillPath()
        }
        // Köprü: iki kule, yol ve asma halatlar.
        let kopru = renk(0x2A1A40)
        c.setFillColor(kopru)
        c.fill(CGRect(x: 0, y: ufuk + 30, width: b.width, height: 3))
        for x in [CGFloat(150), 300] { c.fill(CGRect(x: x, y: ufuk + 30, width: 5, height: 58)) }
        c.setStrokeColor(kopru)
        c.setLineWidth(1.4)
        c.move(to: CGPoint(x: 0, y: ufuk + 60))
        c.addQuadCurve(to: CGPoint(x: 152, y: ufuk + 88), control: CGPoint(x: 90, y: ufuk + 34))
        c.addQuadCurve(to: CGPoint(x: 302, y: ufuk + 88), control: CGPoint(x: 227, y: ufuk + 32))
        c.addQuadCurve(to: CGPoint(x: 360, y: ufuk + 70), control: CGPoint(x: 334, y: ufuk + 60))
        c.strokePath()
        c.setLineWidth(0.5)
        var x: CGFloat = 160
        while x < 296 {
            let t = (x - 152) / 150
            let y = ufuk + 88 - 4 * 56 * t * (1 - t) * 0.98
            c.strokeLineSegments(between: [CGPoint(x: x, y: ufuk + 33), CGPoint(x: x, y: y)])
            x += 9
        }
        return c.makeImage()!
    }

    /// Uygulama ikonu: mantar levhada raptiyeyle tutturulmuş sarı not.
    static func ikon(_ c: CGContext, _ r: CGRect) {
        c.draw(mantar(boyut: CGSize(width: r.width / 3, height: r.height / 3), olcek: 3, ton: 1, tohum: 5), in: r)
        let not = notKarti(metin: nil, renkNo: 0, olcek: 3)
        let olcu: CGFloat = 2.3
        let raptiyeYeri = CGPoint(x: r.midX + 8, y: r.midY + 168)
        c.saveGState()
        c.translateBy(x: raptiyeYeri.x, y: raptiyeYeri.y)
        c.rotate(by: -0.1)
        let notKutusu = CGRect(x: -not.raptiye.x * olcu, y: -not.raptiye.y * olcu, width: not.boyut.width * olcu, height: not.boyut.height * olcu)
        c.saveGState()
        c.setShadow(offset: CGSize(width: 10, height: -18), blur: 26, color: renk(0x000000, 0.45))
        c.draw(not.resim, in: notKutusu)
        c.restoreGState()
        // Karalama satırları.
        c.setStrokeColor(renk(murekkep, 0.82))
        c.setLineWidth(13)
        c.setLineCap(.round)
        for (i, uzunluk) in [CGFloat(0.72), 0.58, 0.66].enumerated() {
            let y = notKutusu.maxY - 120 - CGFloat(i) * 70
            let bas = notKutusu.minX + 48
            let son = bas + (notKutusu.width - 96) * uzunluk
            c.move(to: CGPoint(x: bas, y: y))
            var x = bas
            while x < son {
                c.addQuadCurve(to: CGPoint(x: min(son, x + 36), y: y), control: CGPoint(x: x + 18, y: y + (Int(x) % 2 == 0 ? 9 : -9)))
                x += 36
            }
            c.strokePath()
        }
        c.restoreGState()
        let rb = raptiyeBoyutu.width * olcu * 1.15
        c.draw(raptiye(renkNo: 0, olcek: 3), in: CGRect(x: raptiyeYeri.x - rb / 2, y: raptiyeYeri.y - rb / 2, width: rb, height: rb))
    }
}
