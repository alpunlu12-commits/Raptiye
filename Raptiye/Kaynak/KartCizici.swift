import AppKit
import CoreImage

/// Fotoğraf görünümleri, tutturma (ip, kıskaç), çıkartmalar ve malzeme kutusu çizimleri.
extension MantarCizici {
    // MARK: - Raptiyenin gölgesi

    /// Raptiye ya da mıknatısın gölgesi: ayrı katmanda durur, raptiye kalkınca uzaklaşır ve yumuşar.
    static func tutucuGolgesi(olcek: CGFloat, buzdolabi: Bool) -> CGImage {
        let b = raptiyeBoyutu
        let c = baglam(b, olcek)
        let m = CGPoint(x: b.width / 2, y: b.height / 2)
        let r: CGFloat = buzdolabi ? 13 : 9.5
        c.drawRadialGradient(gradyan([renk(0x000000, 0.55), renk(0x000000, 0.45), renk(0x000000, 0)], [0, 0.55, 1]),
                             startCenter: m, startRadius: 0, endCenter: m, endRadius: r + 3.5, options: [])
        return c.makeImage()!
    }

    // MARK: - Fotoğraf görünümleri

    /// Görünüme göre fotoğraf alanının varsayılan boyu (fotoğrafın oranıyla).
    static func varsayilanFotoKutusu(_ foto: CGImage?, stil: PanoOgesi.Stil) -> CGSize {
        let oran = foto.map { CGFloat($0.width) / CGFloat(max(1, $0.height)) } ?? 4.0 / 3.0
        func sigdir(_ uzun: CGFloat, _ o: CGFloat) -> CGSize {
            o >= 1 ? CGSize(width: uzun, height: (uzun / o).rounded()) : CGSize(width: (uzun * o).rounded(), height: uzun)
        }
        switch stil {
        case .polaroid: return CGSize(width: 176, height: (176 / min(max(oran, 0.72), 1.6)).rounded())
        case .baski, .kenarsiz: return sigdir(230, oran)
        case .yakaKarti: return CGSize(width: 90, height: 100)
        case .cikartma, .nesne: return sigdir(190, oran)
        }
    }

    static func fotoKarti(_ foto: CGImage?, baslik: String, stil: PanoOgesi.Stil, kutu: CGSize?, olcek: CGFloat, renkNo: Int) -> Kart {
        let k = kutu ?? varsayilanFotoKutusu(foto, stil: stil)
        switch stil {
        case .polaroid: return polaroid(foto: foto, baslik: baslik, olcek: olcek, ic: k)
        case .baski: return baski(foto, kutu: k, olcek: olcek)
        case .kenarsiz: return kenarsiz(foto, kutu: k, olcek: olcek)
        case .yakaKarti: return yakaKarti(foto, baslik: baslik, olcek: olcek, renkNo: renkNo)
        case .cikartma, .nesne: return serbest(foto, kutu: k, olcek: olcek)
        }
    }

    /// Resmi alanı dolduracak kadar büyütüp ortalar; taşan kısım kırpılır.
    static func doldur(_ foto: CGImage?, _ alan: CGRect, _ c: CGContext) {
        c.setFillColor(renk(0x26262A))
        c.fill(alan)
        guard let foto else { return }
        c.saveGState()
        c.clip(to: alan)
        let fo = CGFloat(foto.width) / CGFloat(max(1, foto.height))
        let r: CGRect
        if fo > alan.width / alan.height {
            let w = alan.height * fo
            r = CGRect(x: alan.midX - w / 2, y: alan.minY, width: w, height: alan.height)
        } else {
            let h = alan.width / fo
            r = CGRect(x: alan.minX, y: alan.midY - h / 2, width: alan.width, height: h)
        }
        c.draw(foto, in: r)
        c.restoreGState()
    }

    /// Beyaz kenarlı fotoğraf baskısı.
    private static func baski(_ foto: CGImage?, kutu k: CGSize, olcek: CGFloat) -> Kart {
        let kenar = max(5, (min(k.width, k.height) * 0.045).rounded())
        let b = CGSize(width: k.width + 2 * kenar, height: k.height + 2 * kenar)
        let c = baglam(b, olcek)
        let tum = CGRect(origin: .zero, size: b)
        c.setFillColor(renk(0xFBFAF6))
        c.fill(tum)
        doldur(foto, CGRect(x: kenar, y: kenar, width: k.width, height: k.height), c)
        greniUygula(c, tum, alfa: 0.04)
        return Kart(resim: c.makeImage()!, boyut: b, raptiye: CGPoint(x: b.width / 2, y: b.height - max(8, kenar * 0.9)))
    }

    /// Kenarsız fotoğraf.
    private static func kenarsiz(_ foto: CGImage?, kutu k: CGSize, olcek: CGFloat) -> Kart {
        let c = baglam(k, olcek)
        let tum = CGRect(origin: .zero, size: k)
        doldur(foto, tum, c)
        c.setStrokeColor(renk(0x000000, 0.18))
        c.stroke(tum.insetBy(dx: 0.5, dy: 0.5), width: 1)
        return Kart(resim: c.makeImage()!, boyut: k, raptiye: CGPoint(x: k.width / 2, y: k.height - 11))
    }

    /// Yaka kartındaki ismin yeri (düzenleyici de burayı kullanır).
    static let yakaKartiIsimAlani = CGRect(x: 8, y: 22, width: 134, height: 20)

    /// Yaka kartı: plastik kart, üstte renkli bant ve askı yuvası, fotoğraf, isim ve barkod.
    private static func yakaKarti(_ foto: CGImage?, baslik: String, olcek: CGFloat, renkNo: Int) -> Kart {
        let b = CGSize(width: 150, height: 214)
        let c = baglam(b, olcek)
        let tum = CGRect(origin: .zero, size: b)
        let yol = CGPath(roundedRect: tum, cornerWidth: 11, cornerHeight: 11, transform: nil)
        c.saveGState()
        c.addPath(yol)
        c.clip()
        c.setFillColor(renk(0xFFFFFF))
        c.fill(tum)
        var bantRengi = raptiyeRenkleri[((renkNo % raptiyeRenkleri.count) + raptiyeRenkleri.count) % raptiyeRenkleri.count].renk
        if bantRengi == 0xF2F2F2 || bantRengi == 0xFDD835 { bantRengi = 0x1E88E5 }
        let bant = CGRect(x: 0, y: b.height - 64, width: b.width, height: 64)
        c.drawLinearGradient(gradyan([renk(karistir(bantRengi, 0xFFFFFF, 0.15)), renk(karistir(bantRengi, 0x000000, 0.12))], [0, 1]),
                             start: CGPoint(x: 0, y: bant.maxY), end: CGPoint(x: 0, y: bant.minY), options: [])
        yaz("ZİYARETÇİ", c, alan: CGRect(x: 8, y: bant.minY + 8, width: b.width - 16, height: 20),
            font: .systemFont(ofSize: 13, weight: .heavy), renk: 0xFFFFFF, alfa: 1, hizalama: .center)
        let fotoAlani = CGRect(x: (b.width - 90) / 2, y: 46, width: 90, height: 100)
        doldur(foto, fotoAlani, c)
        c.setStrokeColor(renk(0x000000, 0.15))
        c.stroke(fotoAlani, width: 1)
        let isim = baslik.isEmpty ? "Misafir" : baslik
        yaz(isim, c, alan: yakaKartiIsimAlani,
            font: sigan(isim, fontAdi: "HelveticaNeue-Bold", alan: yakaKartiIsimAlani.size, enBuyuk: 13, enKucuk: 8, hizalama: .center),
            renk: 0x222222, alfa: 1, hizalama: .center)
        // Barkod
        var r = MantarRastgele(tohum: UInt64(isim.unicodeScalars.reduce(0) { $0 &+ UInt64($1.value) }))
        var x: CGFloat = 36
        c.setFillColor(renk(0x222222))
        while x < b.width - 36 {
            let k = r.sayi(0.6, 2.4)
            c.fill(CGRect(x: x, y: 7, width: k, height: 11))
            x += k + r.sayi(0.8, 2.2)
        }
        // Plastik kılıfın parlaması
        c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0), renk(0xFFFFFF, 0.22), renk(0xFFFFFF, 0)], [0.3, 0.45, 0.6]),
                             start: CGPoint(x: 0, y: b.height), end: CGPoint(x: b.width, y: 0), options: [])
        c.restoreGState()
        // Askı yuvası (delik) ve kenar
        let yuva = CGRect(x: b.width / 2 - 17, y: b.height - 21, width: 34, height: 8)
        let yuvaYolu = CGPath(roundedRect: yuva, cornerWidth: 4, cornerHeight: 4, transform: nil)
        c.saveGState()
        c.setBlendMode(.clear)
        c.addPath(yuvaYolu)
        c.fillPath()
        c.restoreGState()
        c.setStrokeColor(renk(0x000000, 0.35))
        c.setLineWidth(1)
        c.addPath(yuvaYolu)
        c.strokePath()
        c.setStrokeColor(renk(0x000000, 0.18))
        c.addPath(CGPath(roundedRect: tum.insetBy(dx: 0.5, dy: 0.5), cornerWidth: 10.5, cornerHeight: 10.5, transform: nil))
        c.strokePath()
        return Kart(resim: c.makeImage()!, boyut: b, raptiye: CGPoint(x: b.width / 2, y: b.height - 17))
    }

    /// Kesik resim (çıkartma ya da nesne): olduğu gibi, şeffaf yerleriyle. Raptiye üst kenarına batar.
    private static func serbest(_ foto: CGImage?, kutu k: CGSize, olcek: CGFloat) -> Kart {
        let c = baglam(k, olcek)
        let tum = CGRect(origin: .zero, size: k)
        guard let foto else {
            return Kart(resim: c.makeImage()!, boyut: k, raptiye: CGPoint(x: k.width / 2, y: k.height - 12), seffaf: true)
        }
        let r = sigdir(foto, tum)
        c.draw(foto, in: r)
        var ust = ustNokta(foto, kutu: r)
        ust.y = max(r.minY + 4, ust.y - 10)
        return Kart(resim: c.makeImage()!, boyut: k, raptiye: ust, icerik: r, seffaf: true)
    }

    // MARK: - Tutturma

    static func tuttur(_ k: Kart, tutucu: PanoOgesi.Tutucu, olcek: CGFloat) -> Kart {
        switch tutucu {
        case .raptiye:
            return k
        case .yok:
            var y = k
            y.raptiyeli = false
            let ic = k.icerikKutusu
            y.raptiye = CGPoint(x: ic.midX, y: ic.midY)
            return y
        case .ip:
            return ipleAs(k, olcek: olcek)
        case .kiskac:
            return kiskacla(k, olcek: olcek)
        }
    }

    /// Kart, raptiyeye bağlı bir iple asılır: kartın tutma noktasında küçük bir kuşgözü, oradan yukarı ip.
    private static func ipleAs(_ k: Kart, olcek: CGFloat) -> Kart {
        let ipBoyu: CGFloat = 62
        let tutma = k.raptiye
        let ust = CGPoint(x: tutma.x, y: tutma.y + ipBoyu)
        let b = CGSize(width: k.boyut.width, height: max(k.boyut.height, ust.y + 8))
        let c = baglam(b, olcek)
        c.draw(k.resim, in: CGRect(origin: .zero, size: k.boyut))
        if !k.seffaf {
            // Kuşgözü: metal halka, ortası delik.
            c.setFillColor(renk(0xB9BDC2))
            c.fillEllipse(in: CGRect(x: tutma.x - 5, y: tutma.y - 5, width: 10, height: 10))
            c.setFillColor(renk(0x5A5F66))
            c.fillEllipse(in: CGRect(x: tutma.x - 2.6, y: tutma.y - 2.6, width: 5.2, height: 5.2))
        }
        c.setLineCap(.round)
        // Açık renkli bükümlü pamuk ip: mantarın üstünde seçilsin diye panoya düşen ince bir gölgeyle.
        c.saveGState()
        c.setShadow(offset: CGSize(width: 1.2, height: -1.8), blur: 1.6, color: renk(0x000000, 0.5))
        c.setStrokeColor(renk(0xEFE4CB))
        c.setLineWidth(2.2)
        c.strokeLineSegments(between: [tutma, ust])
        // İpin raptiyeye dolandığı halka (raptiyenin başının altında kalır).
        c.setLineWidth(1.8)
        c.strokeEllipse(in: CGRect(x: ust.x - 4, y: ust.y - 4, width: 8, height: 8))
        c.restoreGState()
        c.setStrokeColor(renk(0xB59E72, 0.9))
        c.setLineWidth(0.8)
        c.setLineDash(phase: 0, lengths: [1.4, 2])
        c.strokeLineSegments(between: [CGPoint(x: tutma.x + 0.5, y: tutma.y), CGPoint(x: ust.x + 0.5, y: ust.y)])
        c.setLineDash(phase: 0, lengths: [])
        return Kart(resim: c.makeImage()!, boyut: b, raptiye: ust, icerik: k.icerikKutusu, raptiyeli: true, seffaf: k.seffaf)
    }

    /// Kartın üst kenarına siyah bir kıskaç takılır; kıskacın telleri raptiyeye asılır.
    private static func kiskacla(_ k: Kart, olcek: CGFloat) -> Kart {
        let ic = k.icerikKutusu
        let genislik = min(58, max(34, ic.width * 0.34))
        let yukseklik = genislik * 0.44
        let telBoyu = genislik * 0.66
        let mx = ic.midX
        let alt = ic.maxY - yukseklik * 0.62
        let govdeUst = ic.maxY + yukseklik * 0.38
        let pivot = CGPoint(x: mx, y: govdeUst + telBoyu)
        let b = CGSize(width: max(k.boyut.width, genislik + 8), height: max(k.boyut.height, pivot.y + 8))
        let c = baglam(b, olcek)
        c.draw(k.resim, in: CGRect(origin: .zero, size: k.boyut))
        // Teller: gövdenin iki yanından yukarı çıkıp raptiyede birleşir.
        c.setLineCap(.round)
        for (renkKodu, kalinlik) in [(UInt32(0x6E737A), CGFloat(2.6)), (0xD9DDE2, 1.4)] {
            c.setStrokeColor(renk(renkKodu))
            c.setLineWidth(kalinlik)
            for yon in [CGFloat(-1), 1] {
                c.move(to: CGPoint(x: mx + yon * genislik * 0.3, y: govdeUst - 3))
                c.addCurve(to: CGPoint(x: mx + yon * 2.5, y: pivot.y - 2),
                           control1: CGPoint(x: mx + yon * genislik * 0.34, y: govdeUst + telBoyu * 0.5),
                           control2: CGPoint(x: mx + yon * 6, y: pivot.y - 2))
                c.strokePath()
            }
        }
        // Gövde: kağıdın üst kenarını saran siyah yamuk.
        let govde = CGMutablePath()
        govde.move(to: CGPoint(x: mx - genislik / 2, y: alt))
        govde.addLine(to: CGPoint(x: mx + genislik / 2, y: alt))
        govde.addLine(to: CGPoint(x: mx + genislik * 0.4, y: govdeUst))
        govde.addLine(to: CGPoint(x: mx - genislik * 0.4, y: govdeUst))
        govde.closeSubpath()
        c.saveGState()
        c.setShadow(offset: CGSize(width: 1, height: -1.5), blur: 2.5, color: renk(0x000000, 0.4))
        c.addPath(govde)
        c.setFillColor(renk(0x1D1D20))
        c.fillPath()
        c.restoreGState()
        c.saveGState()
        c.addPath(govde)
        c.clip()
        c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0.28), renk(0xFFFFFF, 0), renk(0xFFFFFF, 0.08)], [0, 0.45, 1]),
                             start: CGPoint(x: 0, y: govdeUst), end: CGPoint(x: 0, y: alt), options: [])
        c.restoreGState()
        return Kart(resim: c.makeImage()!, boyut: b, raptiye: pivot, icerik: ic, raptiyeli: true, seffaf: k.seffaf)
    }

    /// Panoda tek başına duran raptiye (ya da mıknatıs).
    static func tekRaptiye() -> Kart {
        let b = CGSize(width: 22, height: 22)
        let c = baglam(b, 1)
        return Kart(resim: c.makeImage()!, boyut: b, raptiye: CGPoint(x: 11, y: 11), seffaf: true)
    }

    // MARK: - Çıkartma

    private static func kucukAlfa(_ resim: CGImage, _ n: Int) -> [UInt8]? {
        var veri = [UInt8](repeating: 0, count: n * n * 4)
        let tamam = veri.withUnsafeMutableBytes { tampon -> Bool in
            guard let c = CGContext(data: tampon.baseAddress, width: n, height: n, bitsPerComponent: 8, bytesPerRow: n * 4,
                                    space: renkUzayi, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return false }
            c.draw(resim, in: CGRect(x: 0, y: 0, width: n, height: n))
            return true
        }
        return tamam ? veri : nil
    }

    /// Resmin arka planı şeffaf mı (PNG çıkartma, kesik nesne)?
    static func seffafMi(_ resim: CGImage) -> Bool {
        switch resim.alphaInfo {
        case .none, .noneSkipFirst, .noneSkipLast: return false
        default: break
        }
        let n = 64
        guard let v = kucukAlfa(resim, n) else { return false }
        var seffaf = 0
        for i in 0..<(n * n) where v[i * 4 + 3] < 20 { seffaf += 1 }
        return Double(seffaf) / Double(n * n) > 0.03
    }

    /// Kesik resmin kenarı zaten beyaz mı (hazır çıkartma)? Öyleyse ikinci bir beyaz kenar eklenmez.
    static func kenariAcikMi(_ resim: CGImage) -> Bool {
        let n = 96
        guard let v = kucukAlfa(resim, n) else { return false }
        func a(_ x: Int, _ y: Int) -> UInt8 { (x < 0 || y < 0 || x >= n || y >= n) ? 0 : v[(y * n + x) * 4 + 3] }
        var kenar = 0, acik = 0
        for y in 0..<n {
            for x in 0..<n where a(x, y) > 200 {
                guard a(x - 1, y) < 40 || a(x + 1, y) < 40 || a(x, y - 1) < 40 || a(x, y + 1) < 40 else { continue }
                kenar += 1
                let i = (y * n + x) * 4
                if (Int(v[i]) + Int(v[i + 1]) + Int(v[i + 2])) / 3 > 222 { acik += 1 }
            }
        }
        return kenar > 20 && Double(acik) / Double(kenar) > 0.55
    }

    /// Kesik resmin çevresine çıkartma gibi beyaz kenar ekler.
    static func cikartmaKenari(_ resim: CGImage) -> CGImage {
        let w = CGFloat(resim.width), h = CGFloat(resim.height)
        let kalinlik = max(4, min(w, h) * 0.035)
        let pay = ceil(kalinlik * 2 + 4)
        let alan = CGRect(x: 0, y: 0, width: w + 2 * pay, height: h + 2 * pay)
        let tuval = CIImage(cgImage: resim).transformed(by: CGAffineTransform(translationX: pay, y: pay))
            .composited(over: CIImage(color: .clear).cropped(to: alan))
        let maske = tuval.applyingFilter("CIMorphologyMaximum", parameters: [kCIInputRadiusKey: kalinlik])
            .applyingGaussianBlur(sigma: 0.9).cropped(to: alan)
        let beyaz = CIImage(color: .white).cropped(to: alan)
            .applyingFilter("CIBlendWithAlphaMask", parameters: [kCIInputBackgroundImageKey: CIImage(color: .clear).cropped(to: alan),
                                                                 kCIInputMaskImageKey: maske])
        let sonuc = tuval.composited(over: beyaz).cropped(to: alan)
        return ciBaglami.createCGImage(sonuc, from: alan) ?? resim
    }

    /// Kesik resmin üst kenarında, ortaya yakın en yüksek dolu nokta (raptiye ya da ip buraya takılır).
    static func ustNokta(_ resim: CGImage, kutu: CGRect) -> CGPoint {
        let n = 64
        guard let v = kucukAlfa(resim, n) else { return CGPoint(x: kutu.midX, y: kutu.maxY - 8) }
        var enIyi: (x: Int, y: Int)?
        for x in Int(Double(n) * 0.3)...Int(Double(n) * 0.7) {
            // Bitmap satırları üstten başlar.
            for satir in 0..<n where v[(satir * n + x) * 4 + 3] > 140 {
                let y = n - 1 - satir
                if enIyi == nil || y > enIyi!.y || (y == enIyi!.y && abs(x - n / 2) < abs(enIyi!.x - n / 2)) { enIyi = (x, y) }
                break
            }
        }
        guard let enIyi else { return CGPoint(x: kutu.midX, y: kutu.maxY - 8) }
        return CGPoint(x: kutu.minX + (CGFloat(enIyi.x) + 0.5) / CGFloat(n) * kutu.width,
                       y: kutu.minY + (CGFloat(enIyi.y) + 0.5) / CGFloat(n) * kutu.height)
    }

    /// Çekim için örnek çıkartma: şeffaf arka planlı, el çizimi bir kalp ve üstünde parlama.
    static func ornekCikartma() -> CGImage {
        let n: CGFloat = 300
        let c = baglam(CGSize(width: n, height: n), 2)
        let kalp = CGMutablePath()
        kalp.move(to: CGPoint(x: 150, y: 40))
        kalp.addCurve(to: CGPoint(x: 30, y: 190), control1: CGPoint(x: 100, y: 90), control2: CGPoint(x: 30, y: 120))
        kalp.addCurve(to: CGPoint(x: 150, y: 220), control1: CGPoint(x: 30, y: 270), control2: CGPoint(x: 130, y: 280))
        kalp.addCurve(to: CGPoint(x: 270, y: 190), control1: CGPoint(x: 170, y: 280), control2: CGPoint(x: 270, y: 270))
        kalp.addCurve(to: CGPoint(x: 150, y: 40), control1: CGPoint(x: 270, y: 120), control2: CGPoint(x: 200, y: 90))
        kalp.closeSubpath()
        c.saveGState()
        c.addPath(kalp)
        c.clip()
        c.drawLinearGradient(gradyan([renk(0xFF5A79), renk(0xE5195A)], [0, 1]), start: CGPoint(x: 0, y: 260), end: CGPoint(x: 0, y: 40), options: [])
        c.setFillColor(renk(0xFFFFFF, 0.35))
        c.fillEllipse(in: CGRect(x: 68, y: 178, width: 50, height: 30))
        c.restoreGState()
        yaz("RAPTİYE", c, alan: CGRect(x: 40, y: 118, width: 220, height: 40), font: .systemFont(ofSize: 30, weight: .black),
            renk: 0xFFFFFF, alfa: 1, hizalama: .center)
        return c.makeImage()!
    }

    // MARK: - Malzeme kutusu

    /// Sağ alttaki raf: üstünde raptiye kutusu, not desteleri, çizgili yapraklar, polaroidler, ip makarası ve kıskaçlar.
    static func malzemeRafi(olcek: CGFloat, buzdolabi: Bool) -> (resim: CGImage, boyut: CGSize, bolgeler: [(Malzeme, CGRect)]) {
        let b = CGSize(width: 520, height: 104)
        let c = baglam(b, olcek)
        let raf: CGFloat = 16
        var bolgeler: [(Malzeme, CGRect)] = []
        // Raf tahtası ve panoya düşen gölgesi.
        let tahta = CGRect(x: 4, y: 6, width: b.width - 8, height: raf)
        c.saveGState()
        c.setShadow(offset: CGSize(width: 0, height: -5), blur: 9, color: renk(0x000000, 0.45))
        c.setFillColor(renk(buzdolabi ? 0xE9EAEC : 0x8A5A30))
        c.addPath(CGPath(roundedRect: tahta, cornerWidth: 3, cornerHeight: 3, transform: nil))
        c.fillPath()
        c.restoreGState()
        c.saveGState()
        c.addPath(CGPath(roundedRect: tahta, cornerWidth: 3, cornerHeight: 3, transform: nil))
        c.clip()
        if buzdolabi {
            c.drawLinearGradient(gradyan([renk(0xFFFFFF), renk(0xD5D7DA)], [0, 1]), start: CGPoint(x: 0, y: tahta.maxY), end: CGPoint(x: 0, y: tahta.minY), options: [])
        } else {
            c.drawLinearGradient(gradyan([renk(0xB57E4A), renk(0x7A4C27)], [0, 1]), start: CGPoint(x: 0, y: tahta.maxY), end: CGPoint(x: 0, y: tahta.minY), options: [])
            var r = MantarRastgele(tohum: 77)
            for _ in 0..<9 {
                c.setStrokeColor(renk(0x5E3A1C, r.sayi(0.15, 0.4)))
                c.setLineWidth(r.sayi(0.5, 1.2))
                let y = r.sayi(tahta.minY + 2, tahta.maxY - 2)
                c.move(to: CGPoint(x: tahta.minX, y: y))
                c.addCurve(to: CGPoint(x: tahta.maxX, y: y + r.sayi(-2, 2)),
                           control1: CGPoint(x: tahta.width * 0.3, y: y + r.sayi(-2, 2)), control2: CGPoint(x: tahta.width * 0.7, y: y + r.sayi(-2, 2)))
                c.strokePath()
            }
        }
        c.setFillColor(renk(0xFFFFFF, 0.25))
        c.fill(CGRect(x: tahta.minX, y: tahta.maxY - 1.5, width: tahta.width, height: 1.5))
        c.restoreGState()

        let zemin = tahta.maxY
        var x: CGFloat = 18
        func yer(_ g: CGFloat, _ h: CGFloat) -> CGRect {
            defer { x += g + 14 }
            return CGRect(x: x, y: zemin, width: g, height: h)
        }
        func golgeli(_ cizim: () -> Void) {
            c.saveGState()
            c.setShadow(offset: CGSize(width: 1.5, height: -2), blur: 3.5, color: renk(0x000000, 0.35))
            c.beginTransparencyLayer(auxiliaryInfo: nil)
            cizim()
            c.endTransparencyLayer()
            c.restoreGState()
        }

        // 1. Raptiye kutusu: şeffaf kapaklı küçük kutu, içinde renkli raptiyeler (buzdolabında mıknatıslar).
        let kutu = yer(78, 46)
        golgeli {
            c.setFillColor(renk(0xFFFFFF, 0.35))
            c.addPath(CGPath(roundedRect: kutu, cornerWidth: 7, cornerHeight: 7, transform: nil))
            c.fillPath()
            if buzdolabi {
                // Buzdolabında kutuda hediyelik mıknatıslar: nazar boncuğu, renkli harf, çilek.
                for (tur, renkNo, merkez, uzun) in [(MiknatisTuru.nazar, 0, CGPoint(x: kutu.minX + 19, y: kutu.midY - 1), CGFloat(27)),
                                                    (.harf, 0, CGPoint(x: kutu.midX + 1, y: kutu.midY + 1), 27),
                                                    (.cilek, 0, CGPoint(x: kutu.maxX - 18, y: kutu.midY - 2), 26)] {
                    let m = miknatisCiz(tur, renkNo: renkNo, olcek: olcek)
                    let govde = tur.govdeBoyutu
                    let s = uzun / max(govde.width, govde.height)
                    let w = m.boyut.width * s, h = m.boyut.height * s
                    c.draw(m.resim, in: CGRect(x: merkez.x - w / 2, y: merkez.y - h / 2, width: w, height: h))
                }
            } else {
                var r = MantarRastgele(tohum: 9)
                for i in 0..<11 {
                    let px = kutu.minX + 12 + CGFloat(i % 6) * 11 + r.sayi(-2, 2)
                    let py = kutu.minY + 11 + CGFloat(i / 6) * 13 + r.sayi(-2, 2)
                    let resim = raptiye(renkNo: i, olcek: olcek, golgeli: false)
                    let s: CGFloat = 0.78
                    c.draw(resim, in: CGRect(x: px - raptiyeBoyutu.width * s / 2, y: py - raptiyeBoyutu.height * s / 2,
                                             width: raptiyeBoyutu.width * s, height: raptiyeBoyutu.height * s))
                }
            }
            c.setStrokeColor(renk(0xFFFFFF, 0.8))
            c.setLineWidth(1.2)
            c.addPath(CGPath(roundedRect: kutu.insetBy(dx: 0.6, dy: 0.6), cornerWidth: 7, cornerHeight: 7, transform: nil))
            c.strokePath()
            c.setFillColor(renk(0xFFFFFF, 0.3))
            c.fill(CGRect(x: kutu.minX + 6, y: kutu.maxY - 9, width: kutu.width - 12, height: 3))
        }
        bolgeler.append((.raptiye, kutu))

        // 2–4. Not desteleri: küçük sarı, kare pembe, çizgili yaprak.
        func deste(_ alan: CGRect, renkKodu: UInt32, cizgili: Bool) {
            golgeli {
                for k in (0..<4).reversed() {
                    let r = alan.offsetBy(dx: CGFloat(k) * 0.8, dy: CGFloat(k) * -0.9).insetBy(dx: 0, dy: 0)
                    c.setFillColor(renk(karistir(renkKodu, 0x000000, CGFloat(k) * 0.05)))
                    c.fill(r)
                }
                if cizgili {
                    c.setFillColor(renk(0x6FA8DC, 0.5))
                    var y = alan.maxY - 16
                    while y > alan.minY + 4 { c.fill(CGRect(x: alan.minX, y: y, width: alan.width, height: 0.7)); y -= 7 }
                    c.setFillColor(renk(0xE06666, 0.55))
                    c.fill(CGRect(x: alan.minX + 8, y: alan.minY, width: 0.8, height: alan.height))
                } else {
                    c.setFillColor(renk(0x000000, 0.04))
                    c.fill(CGRect(x: alan.minX, y: alan.maxY - 9, width: alan.width, height: 9))
                }
            }
        }
        let kucuk = yer(46, 46)
        deste(kucuk, renkKodu: 0xFFE873, cizgili: false)
        bolgeler.append((.kucukNot, kucuk))
        let kare = yer(60, 60)
        deste(kare, renkKodu: 0xFFB8CB, cizgili: false)
        bolgeler.append((.not, kare))
        let yaprak = yer(50, 64)
        deste(yaprak, renkKodu: 0xFDFDF8, cizgili: true)
        bolgeler.append((.cizgili, yaprak))

        // 5. Polaroid destesi.
        let pol = yer(54, 64)
        golgeli {
            for k in (0..<3).reversed() {
                let r = pol.offsetBy(dx: CGFloat(k) * 1.2, dy: CGFloat(k) * -1)
                c.setFillColor(renk(karistir(0xFBFAF6, 0x000000, CGFloat(k) * 0.05)))
                c.fill(r)
            }
            let ic = CGRect(x: pol.minX + 4, y: pol.minY + 15, width: pol.width - 8, height: pol.height - 19)
            c.saveGState()
            c.clip(to: ic)
            c.drawLinearGradient(gradyan([renk(0x7C8796), renk(0x3A3A40)], [0, 1]),
                                 start: CGPoint(x: ic.minX, y: ic.maxY), end: CGPoint(x: ic.maxX, y: ic.minY), options: [])
            c.restoreGState()
        }
        bolgeler.append((.polaroid, pol))

        // 6. İp makarası.
        let makara = yer(46, 54)
        golgeli {
            let govde = CGRect(x: makara.minX + 7, y: makara.minY + 7, width: makara.width - 14, height: makara.height - 14)
            c.setFillColor(renk(0xC9A877))
            c.fill(govde)
            c.setStrokeColor(renk(0x8E7247))
            c.setLineWidth(1.1)
            var y = govde.minY + 1
            while y < govde.maxY {
                c.move(to: CGPoint(x: govde.minX, y: y))
                c.addLine(to: CGPoint(x: govde.maxX, y: y + 2.2))
                y += 2.6
            }
            c.strokePath()
            for kenar in [CGRect(x: makara.minX, y: makara.minY, width: makara.width, height: 7),
                          CGRect(x: makara.minX, y: makara.maxY - 7, width: makara.width, height: 7)] {
                c.setFillColor(renk(0x8A5A30))
                c.addPath(CGPath(roundedRect: kenar, cornerWidth: 2, cornerHeight: 2, transform: nil))
                c.fillPath()
            }
            // Sarkan ip ucu
            c.setStrokeColor(renk(0x9C7F52))
            c.setLineWidth(1.6)
            c.move(to: CGPoint(x: govde.maxX, y: govde.midY))
            c.addQuadCurve(to: CGPoint(x: makara.maxX + 5, y: makara.minY + 2), control: CGPoint(x: makara.maxX + 7, y: govde.midY - 4))
            c.strokePath()
        }
        bolgeler.append((.ip, makara.insetBy(dx: -4, dy: 0)))

        // 7. Kıskaç.
        let kiskaclar = yer(40, 40)
        golgeli {
            for dx in [CGFloat(4)] {
                let g: CGFloat = 32, h: CGFloat = 15
                let x0 = kiskaclar.minX + dx
                let y0 = kiskaclar.minY + 2
                let govde = CGMutablePath()
                govde.move(to: CGPoint(x: x0, y: y0))
                govde.addLine(to: CGPoint(x: x0 + g, y: y0))
                govde.addLine(to: CGPoint(x: x0 + g * 0.9, y: y0 + h))
                govde.addLine(to: CGPoint(x: x0 + g * 0.1, y: y0 + h))
                govde.closeSubpath()
                c.setStrokeColor(renk(0xC9CDD2))
                c.setLineWidth(1.4)
                for yon in [CGFloat(-1), 1] {
                    c.move(to: CGPoint(x: x0 + g / 2 + yon * g * 0.3, y: y0 + h - 2))
                    c.addCurve(to: CGPoint(x: x0 + g / 2 + yon * 2, y: y0 + h + 18),
                               control1: CGPoint(x: x0 + g / 2 + yon * g * 0.34, y: y0 + h + 9),
                               control2: CGPoint(x: x0 + g / 2 + yon * 5, y: y0 + h + 18))
                    c.strokePath()
                }
                c.addPath(govde)
                c.setFillColor(renk(0x1D1D20))
                c.fillPath()
            }
        }
        bolgeler.append((.kiskac, kiskaclar))
        return (c.makeImage()!, b, bolgeler)
    }
}
