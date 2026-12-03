import AppKit
import CoreImage

/// Buzdolabı mıknatısı tasarımları.
enum MiknatisTuru: String, CaseIterable, Codable {
    case duz          // yuvarlak plastik düğme mıknatıs (rengi renkNo'dan)
    case nazar        // nazar boncuğu (cam, lacivert-beyaz-açık mavi-siyah halkalar, parlama)
    case kizKulesi    // İstanbul Kız Kulesi: oval reçine hediyelik mıknatıs, gün batımı, deniz, kule silueti
    case galata       // Galata Kulesi silueti, konik çatı, İstanbul siluetiyle
    case kapadokya    // Kapadokya: peri bacaları üstünde sıcak hava balonları
    case cay          // ince belli Türk çay bardağı + tabak (kesik şekilli mıknatıs)
    case simit        // susamlı simit (halka, kesik şekil)
    case lale         // lale (kesik şekil)
    case plakaIstanbul, plakaAnkara, plakaIzmir   // "34 İSTANBUL", "06 ANKARA", "35 İZMİR" plaka mıknatısları
    case harf         // çocuk oyuncağı gibi kalın renkli plastik harf (harf ve renk renkNo'dan)
    case cilek        // çilek (kesik şekil)
    case kedi         // İstanbul kedisi yüzü (kesik şekil)

    /// Menüde görünecek Türkçe ad, ör. "Kız Kulesi", "Ankara Plakası", "Nazar Boncuğu".
    var ad: String {
        switch self {
        case .duz: "Yuvarlak Mıknatıs"
        case .nazar: "Nazar Boncuğu"
        case .kizKulesi: "Kız Kulesi"
        case .galata: "Galata Kulesi"
        case .kapadokya: "Kapadokya"
        case .cay: "Çay Bardağı"
        case .simit: "Simit"
        case .lale: "Lale"
        case .plakaIstanbul: "İstanbul Plakası"
        case .plakaAnkara: "Ankara Plakası"
        case .plakaIzmir: "İzmir Plakası"
        case .harf: "Renkli Harf"
        case .cilek: "Çilek"
        case .kedi: "İstanbul Kedisi"
        }
    }

    /// Mıknatısın kendi boyu (gölge payı hariç), nokta cinsinden.
    var govdeBoyutu: CGSize {
        switch self {
        case .duz: CGSize(width: 25, height: 25)
        case .nazar: CGSize(width: 40, height: 40)
        case .kizKulesi: CGSize(width: 78, height: 60)
        case .galata: CGSize(width: 50, height: 70)
        case .kapadokya: CGSize(width: 76, height: 56)
        case .cay: CGSize(width: 34, height: 56)
        case .simit: CGSize(width: 54, height: 54)
        case .lale: CGSize(width: 38, height: 58)
        case .plakaIstanbul, .plakaAnkara, .plakaIzmir: CGSize(width: 124, height: 36)
        case .harf: CGSize(width: 40, height: 46)
        case .cilek: CGSize(width: 38, height: 44)
        case .kedi: CGSize(width: 52, height: 46)
        }
    }
}

extension MantarCizici {
    /// Mıknatıs tuvalinde gölgenin bulanıklığı için her yanda bırakılan pay (nokta).
    static let miknatisPayi: CGFloat = 9

    /// Mıknatısın resmi (gölgesiz) ve ayrı gölgesi. İkisi de aynı tuval boyunda (`boyut`, nokta cinsinden),
    /// mıknatıs tuvalin ortasında durur; mıknatısın kartı tuttuğu nokta tuvalin ortasıdır.
    /// Gölge: mıknatısın siluetinin yumuşak, koyu, KAYDIRILMAMIŞ hali (kaydırmayı çağıran yapar). Tuvalde bulanıklık için pay bırak.
    /// `olcek`: ekranın piksel yoğunluğu (çağıran 1, 2 ya da daha büyük verir).
    static func miknatisCiz(_ tur: MiknatisTuru, renkNo: Int, olcek: CGFloat) -> (resim: CGImage, golge: CGImage, boyut: CGSize) {
        let govde = tur.govdeBoyutu
        let pay = miknatisPayi
        let boyut = CGSize(width: govde.width + 2 * pay, height: govde.height + 2 * pay)
        let c = baglam(boyut, olcek)
        c.translateBy(x: pay, y: pay)
        c.setLineJoin(.round)
        c.setLineCap(.round)
        let k = CGRect(origin: .zero, size: govde)
        switch tur {
        case .duz: MiknatisCizimi.duz(c, k, renkNo: renkNo)
        case .nazar: MiknatisCizimi.nazar(c, k)
        case .kizKulesi: MiknatisCizimi.kizKulesi(c, k)
        case .galata: MiknatisCizimi.galata(c, k)
        case .kapadokya: MiknatisCizimi.kapadokya(c, k)
        case .cay: MiknatisCizimi.cay(c, k)
        case .simit: MiknatisCizimi.simit(c, k)
        case .lale: MiknatisCizimi.lale(c, k)
        case .plakaIstanbul: MiknatisCizimi.plaka(c, k, "34 İSTANBUL")
        case .plakaAnkara: MiknatisCizimi.plaka(c, k, "06 ANKARA")
        case .plakaIzmir: MiknatisCizimi.plaka(c, k, "35 İZMİR")
        case .harf: MiknatisCizimi.harf(c, k, renkNo: renkNo)
        case .cilek: MiknatisCizimi.cilek(c, k)
        case .kedi: MiknatisCizimi.kedi(c, k)
        }
        let resim = c.makeImage()!
        return (resim, MiknatisCizimi.golge(resim, olcek: olcek), boyut)
    }

    /// Mıknatısların çizimi. Her tasarım kendi koordinatında (sol alt köşe 0,0; y yukarı) çizilir.
    /// MantarCizici'nin yardımcıları (renk, gradyan, karistir...) buradan doğrudan kullanılır.
    private enum MiknatisCizimi {
        // MARK: - Gölge

        static let golgeKoyulugu: CGFloat = 0.5
        static let golgeYumusakligi: CGFloat = 1.8

        /// Resmin siluetinden yumuşak, koyu gölge (kaydırılmamış, aynı tuval).
        static func golge(_ resim: CGImage, olcek: CGFloat) -> CGImage {
            let alan = CGRect(x: 0, y: 0, width: resim.width, height: resim.height)
            let sifir = CIVector(x: 0, y: 0, z: 0, w: 0)
            let siluet = CIImage(cgImage: resim).applyingFilter("CIColorMatrix", parameters: [
                "inputRVector": sifir, "inputGVector": sifir, "inputBVector": sifir,
                "inputAVector": CIVector(x: 0, y: 0, z: 0, w: golgeKoyulugu), "inputBiasVector": sifir,
            ])
            let yumusak = siluet.applyingGaussianBlur(sigma: Double(golgeYumusakligi * olcek)).cropped(to: alan)
            if let g = ciBaglami.createCGImage(yumusak, from: alan, format: .RGBA8, colorSpace: renkUzayi) { return g }
            // Core Image çalışmazsa: resim tuvalin dışına çizilir, yalnız Core Graphics gölgesi içeri düşer.
            let b = CGSize(width: CGFloat(resim.width) / olcek, height: CGFloat(resim.height) / olcek)
            let c = baglam(b, olcek)
            let uzak = b.width + 40
            golgeKoy(c, dx: uzak, dy: 0, bulaniklik: golgeYumusakligi * 2, renk: renk(0x000000, golgeKoyulugu))
            c.draw(resim, in: CGRect(x: -uzak, y: 0, width: b.width, height: b.height))
            return c.makeImage()!
        }

        // MARK: - Yardımcılar

        /// Core Graphics gölgesi ölçekten etkilenmez (piksel cinsindendir); burada nokta cinsinden verilir.
        static func golgeKoy(_ c: CGContext, dx: CGFloat, dy: CGFloat, bulaniklik: CGFloat, renk r: CGColor) {
            let t = c.userSpaceToDeviceSpaceTransform
            let s = max(0.01, sqrt(abs(t.a * t.d - t.b * t.c)))
            c.setShadow(offset: CGSize(width: dx * s, height: dy * s), blur: bulaniklik * s, color: r)
        }

        static func gr(_ hexler: [UInt32], _ konumlar: [CGFloat], alfa: CGFloat = 1) -> CGGradient {
            gradyan(hexler.map { renk($0, alfa) }, konumlar)
        }

        static func daire(_ m: CGPoint, _ r: CGFloat) -> CGRect {
            CGRect(x: m.x - r, y: m.y - r, width: 2 * r, height: 2 * r)
        }

        static func elips(_ m: CGPoint, _ rx: CGFloat, _ ry: CGFloat) -> CGRect {
            CGRect(x: m.x - rx, y: m.y - ry, width: 2 * rx, height: 2 * ry)
        }

        static func kirp(_ c: CGContext, _ yol: CGPath, ciftTek: Bool = false, _ ciz: () -> Void) {
            c.saveGState()
            c.addPath(yol)
            if ciftTek { c.clip(using: .evenOdd) } else { c.clip() }
            ciz()
            c.restoreGState()
        }

        static func boya(_ c: CGContext, _ yol: CGPath, _ h: UInt32, _ a: CGFloat = 1, ciftTek: Bool = false) {
            c.addPath(yol)
            c.setFillColor(renk(h, a))
            c.fillPath(using: ciftTek ? .evenOdd : .winding)
        }

        static func cizgi(_ c: CGContext, _ yol: CGPath, _ h: UInt32, _ a: CGFloat, _ kalinlik: CGFloat) {
            c.addPath(yol)
            c.setStrokeColor(renk(h, a))
            c.setLineWidth(kalinlik)
            c.strokePath()
        }

        /// Yolun içini iki nokta arasında doğrusal gradyanla doldurur.
        static func dogrusal(_ c: CGContext, _ yol: CGPath, _ hexler: [UInt32], _ konumlar: [CGFloat], _ bas: CGPoint, _ son: CGPoint,
                             alfa: CGFloat = 1, ciftTek: Bool = false) {
            kirp(c, yol, ciftTek: ciftTek) {
                c.drawLinearGradient(gr(hexler, konumlar, alfa: alfa), start: bas, end: son,
                                     options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
            }
        }

        /// Elips biçiminde ışınsal gradyan: merkezde ilk renk, `yaricap`ta son renk (dışı son renkle dolar).
        /// `basiklik`: dikey yarıçapın yataya oranı; `aci`: elipsin dönüşü.
        static func isinsal(_ c: CGContext, _ m: CGPoint, _ yaricap: CGFloat, _ renkler: [CGColor], _ konumlar: [CGFloat],
                            basiklik: CGFloat = 1, aci: CGFloat = 0) {
            c.saveGState()
            c.translateBy(x: m.x, y: m.y)
            c.rotate(by: aci)
            c.scaleBy(x: 1, y: basiklik)
            c.drawRadialGradient(gradyan(renkler, konumlar), startCenter: .zero, startRadius: 0, endCenter: .zero, endRadius: yaricap,
                                 options: [.drawsAfterEndLocation])
            c.restoreGState()
        }

        /// Yumuşak kenarlı parlama lekesi.
        static func parilti(_ c: CGContext, _ m: CGPoint, _ r: CGFloat, _ a: CGFloat, basiklik: CGFloat = 1, aci: CGFloat = 0) {
            isinsal(c, m, r, [renk(0xFFFFFF, a), renk(0xFFFFFF, a * 0.55), renk(0xFFFFFF, 0)], [0, 0.45, 1], basiklik: basiklik, aci: aci)
        }

        /// Eğik, keskin kenarlı elips (plastik parlaması).
        static func egikElips(_ c: CGContext, _ m: CGPoint, _ rx: CGFloat, _ ry: CGFloat, aci: CGFloat, _ h: UInt32, _ a: CGFloat) {
            c.saveGState()
            c.translateBy(x: m.x, y: m.y)
            c.rotate(by: aci)
            c.setFillColor(renk(h, a))
            c.fillEllipse(in: CGRect(x: -rx, y: -ry, width: 2 * rx, height: 2 * ry))
            c.restoreGState()
        }

        static func tasi(_ yol: CGPath, _ dx: CGFloat, _ dy: CGFloat) -> CGPath {
            var t = CGAffineTransform(translationX: dx, y: dy)
            return yol.copy(using: &t) ?? yol
        }

        /// `x` ekseninde aynalar (sol parçadan sağ parça).
        static func aynala(_ yol: CGPath, _ eksen: CGFloat) -> CGPath {
            var t = CGAffineTransform(translationX: 2 * eksen, y: 0).scaledBy(x: -1, y: 1)
            return yol.copy(using: &t) ?? yol
        }

        static func birlesim(_ yollar: [CGPath]) -> CGPath {
            guard var sonuc = yollar.first else { return CGMutablePath() }
            for y in yollar.dropFirst() { sonuc = sonuc.union(y) }
            return sonuc
        }

        /// Metnin glif yollarını tek yolda toplar (taban çizgisi y = 0). Yazı tipinde olmayan harf için yedek yazı tipi kullanılır.
        static func metinYolu(_ metin: String, _ font: NSFont) -> CGPath {
            let yol = CGMutablePath()
            let satir = CTLineCreateWithAttributedString(NSAttributedString(string: metin, attributes: [.font: font]))
            guard let parcalar = CTLineGetGlyphRuns(satir) as? [CTRun] else { return yol }
            for parca in parcalar {
                let sayi = CTRunGetGlyphCount(parca)
                guard sayi > 0 else { continue }
                let ozellikler = CTRunGetAttributes(parca) as NSDictionary
                let f = (ozellikler[kCTFontAttributeName as String] as? NSFont) ?? font
                var glifler = [CGGlyph](repeating: 0, count: sayi)
                var konumlar = [CGPoint](repeating: .zero, count: sayi)
                CTRunGetGlyphs(parca, CFRange(location: 0, length: 0), &glifler)
                CTRunGetPositions(parca, CFRange(location: 0, length: 0), &konumlar)
                for i in 0..<sayi {
                    guard let g = CTFontCreatePathForGlyph(f as CTFont, glifler[i], nil) else { continue }
                    yol.addPath(g, transform: CGAffineTransform(translationX: konumlar[i].x, y: konumlar[i].y))
                }
            }
            return yol
        }

        /// Kesik (şekline göre kesilmiş) mıknatısın kenarı: şeklin çevresinde `kalinlik` kadar beyaz pay, dışında ince koyu hat.
        /// Dönen yol mıknatısın dış hattıdır.
        @discardableResult
        static func kesikKenar(_ c: CGContext, _ sekil: CGPath, kalinlik: CGFloat, renkKodu: UInt32 = 0xFFFFFF) -> CGPath {
            let dis = sekil.union(sekil.copy(strokingWithWidth: 2 * kalinlik, lineCap: .round, lineJoin: .round, miterLimit: 2))
            // Hattın yarısı beyazın altında kalır; dışta ince bir çizgi görünür.
            cizgi(c, dis, 0x000000, 0.3, 1.1)
            boya(c, dis, renkKodu)
            // Kalın baskının kenarı: alt sağa doğru hafif gri.
            let kutu = dis.boundingBoxOfPath
            kirp(c, dis) {
                c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0), renk(0x000000, 0), renk(0x000000, 0.1)], [0, 0.55, 1]),
                                     start: CGPoint(x: kutu.minX, y: kutu.maxY), end: CGPoint(x: kutu.maxX, y: kutu.minY), options: [])
            }
            return dis
        }

        /// Plaketin çerçevesi: dış ve iç hat arasındaki halka, çapraz gradyanla (metal, sır ya da kil).
        static func cerceve(_ c: CGContext, dis: CGPath, ic: CGPath, kutu: CGRect, _ hexler: [UInt32], _ konumlar: [CGFloat]) {
            let halka = CGMutablePath()
            halka.addPath(dis)
            halka.addPath(ic)
            cizgi(c, dis, 0x000000, 0.38, 1.0)
            dogrusal(c, halka, hexler, konumlar, CGPoint(x: kutu.minX, y: kutu.maxY), CGPoint(x: kutu.maxX, y: kutu.minY), ciftTek: true)
            // Kenarın yuvarlaklığı: dışta ince açık çizgi, içe doğru koyu.
            kirp(c, halka, ciftTek: true) {
                cizgi(c, dis, 0xFFFFFF, 0.4, 1.1)
                cizgi(c, ic, 0x000000, 0.35, 1.3)
            }
        }

        /// Reçine kubbe: kenarlarda koyulaşma, üst yarıda yumuşak parlama, sol üstte ince ışık çizgisi, altta sönük yansıma.
        static func kubbe(_ c: CGContext, _ yol: CGPath, _ r: CGRect) {
            kirp(c, yol) {
                // İç gölge: kubbenin kenarı merceklenip koyulaşır.
                let disari = CGMutablePath()
                disari.addRect(r.insetBy(dx: -30, dy: -30))
                disari.addPath(yol)
                c.saveGState()
                golgeKoy(c, dx: 0, dy: -0.6, bulaniklik: 3.2, renk: renk(0x000000, 0.55))
                c.addPath(disari)
                c.setFillColor(renk(0x000000))
                c.fillPath(using: .evenOdd)
                c.restoreGState()
                // Üstte geniş, yumuşak parlama (alt kenarı görünmesin diye sıfıra iner).
                let p = CGRect(x: r.minX + r.width * 0.08, y: r.minY + r.height * 0.5, width: r.width * 0.84, height: r.height * 0.6)
                c.saveGState()
                c.addEllipse(in: p)
                c.clip()
                c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0.34), renk(0xFFFFFF, 0.08), renk(0xFFFFFF, 0)], [0, 0.55, 1]),
                                     start: CGPoint(x: 0, y: p.maxY), end: CGPoint(x: 0, y: p.minY + p.height * 0.2), options: [])
                c.restoreGState()
                // Kenara paralel ince ışık çizgileri: sol üstte parlak, altta sönük.
                var t = CGAffineTransform(translationX: r.midX, y: r.midY)
                    .scaledBy(x: (r.width - 2.8) / r.width, y: (r.height - 2.8) / r.height)
                    .translatedBy(x: -r.midX, y: -r.midY)
                guard let ic = yol.copy(using: &t) else { return }
                c.saveGState()
                c.addPath(ic)
                c.setLineWidth(0.9)
                c.replacePathWithStrokedPath()
                c.clip()
                c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0.8), renk(0xFFFFFF, 0)], [0, 1]),
                                     start: CGPoint(x: r.minX + r.width * 0.08, y: r.maxY - r.height * 0.08),
                                     end: CGPoint(x: r.minX + r.width * 0.42, y: r.minY + r.height * 0.58), options: [])
                c.clip(to: CGRect(x: r.minX, y: r.minY, width: r.width, height: r.height * 0.3))
                c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0), renk(0xFFFFFF, 0.32), renk(0xFFFFFF, 0)], [0, 0.55, 1]),
                                     start: CGPoint(x: r.minX + r.width * 0.15, y: 0), end: CGPoint(x: r.maxX - r.width * 0.1, y: 0), options: [])
                c.restoreGState()
            }
        }

        // MARK: - Düz (yuvarlak düğme)

        static func duz(_ c: CGContext, _ k: CGRect, renkNo: Int) {
            let liste = raptiyeRenkleri
            let ana = liste[((renkNo % liste.count) + liste.count) % liste.count].renk
            let m = CGPoint(x: k.midX, y: k.midY)
            let govde = daire(m, k.width / 2)
            let govdeYolu = CGPath(ellipseIn: govde, transform: nil)
            // Dış hat (yarısı gövdenin altında kalır).
            cizgi(c, govdeYolu, karistir(ana, 0x000000, 0.65), 0.55, 0.9)
            // Yan yüz: alta doğru koyulaşan kalınlık.
            dogrusal(c, govdeYolu, [karistir(ana, 0xFFFFFF, 0.25), karistir(ana, 0x000000, 0.45)], [0, 1],
                     CGPoint(x: 0, y: govde.maxY), CGPoint(x: 0, y: govde.minY))
            // Üst yüz: biraz yukarıda, hafif kubbeli.
            let ust = govde.insetBy(dx: 2, dy: 2).offsetBy(dx: 0, dy: 0.9)
            let ustYolu = CGPath(ellipseIn: ust, transform: nil)
            kirp(c, ustYolu) {
                c.drawRadialGradient(gr([karistir(ana, 0xFFFFFF, 0.4), ana, karistir(ana, 0x000000, 0.16)], [0, 0.5, 1]),
                                     startCenter: CGPoint(x: ust.midX - 3, y: ust.midY + 3.5), startRadius: 0,
                                     endCenter: CGPoint(x: ust.midX, y: ust.midY), endRadius: ust.width * 0.56, options: [.drawsAfterEndLocation])
                cizgi(c, ustYolu, 0xFFFFFF, 0.3, 1.0)
            }
            // Parlama.
            egikElips(c, CGPoint(x: m.x - 3.6, y: m.y + 5.3), 3.9, 1.9, aci: 0.42, 0xFFFFFF, 0.62)
            egikElips(c, CGPoint(x: m.x + 4.6, y: m.y - 5.0), 1.8, 1.0, aci: 0.42, 0xFFFFFF, 0.25)
        }

        // MARK: - Nazar boncuğu

        static func nazar(_ c: CGContext, _ k: CGRect) {
            let m = CGPoint(x: k.midX, y: k.midY)
            let yaricap = k.width / 2
            var r = MantarRastgele(tohum: 23)
            /// El yapımı camdaki gibi hafif yamuk halka.
            func halka(_ oran: CGFloat, _ dalga: CGFloat, _ kayma: CGPoint) -> CGPath {
                let yol = CGMutablePath()
                let f1 = r.sayi(0, 6.3), f2 = r.sayi(0, 6.3)
                let n = 120
                for i in 0..<n {
                    let a = CGFloat(i) / CGFloat(n) * 2 * .pi
                    let rr = yaricap * oran * (1 + dalga * (0.6 * sin(2 * a + f1) + 0.4 * sin(3 * a + f2)))
                    let p = CGPoint(x: m.x + kayma.x + cos(a) * rr, y: m.y + kayma.y + sin(a) * rr)
                    if i == 0 { yol.move(to: p) } else { yol.addLine(to: p) }
                }
                yol.closeSubpath()
                return yol
            }
            let dis = CGPath(ellipseIn: daire(m, yaricap), transform: nil)
            // Lacivert cam: ortası ışığı geçirir, kenara doğru koyulaşır.
            kirp(c, dis) {
                isinsal(c, CGPoint(x: m.x - yaricap * 0.12, y: m.y + yaricap * 0.12), yaricap * 1.05,
                        [renk(0x3D7BE6), renk(0x1D4FC0), renk(0x123A9A), renk(0x0A2468)], [0, 0.45, 0.75, 1])
            }
            // Beyaz, açık mavi ve siyah halkalar.
            let beyaz = halka(0.6, 0.018, CGPoint(x: 0.25, y: -0.2))
            kirp(c, beyaz) {
                isinsal(c, CGPoint(x: m.x - 2, y: m.y + 2), yaricap * 0.7, [renk(0xFFFFFF), renk(0xF1F5FA), renk(0xD3DEED)], [0, 0.6, 1])
            }
            let mavi = halka(0.42, 0.022, CGPoint(x: 0.35, y: -0.1))
            kirp(c, mavi) {
                isinsal(c, CGPoint(x: m.x - 1.5, y: m.y + 1.5), yaricap * 0.5, [renk(0x93D6FB), renk(0x4AB2EE), renk(0x2B8AD2)], [0, 0.55, 1])
            }
            let bebek = halka(0.23, 0.03, CGPoint(x: 0.45, y: 0))
            kirp(c, bebek) {
                isinsal(c, CGPoint(x: m.x - 0.8, y: m.y + 0.8), yaricap * 0.28, [renk(0x2A3450), renk(0x0E1222), renk(0x05070F)], [0, 0.6, 1])
            }
            // Cam derinliği: kenarda koyu halka.
            kirp(c, dis) {
                isinsal(c, m, yaricap, [renk(0x000020, 0), renk(0x000020, 0), renk(0x000020, 0.32)], [0, 0.78, 1])
            }
            // Camdaki küçük hava kabarcıkları.
            for _ in 0..<6 {
                let a = r.sayi(0, 2 * .pi), d = r.sayi(yaricap * 0.66, yaricap * 0.9)
                let p = CGPoint(x: m.x + cos(a) * d, y: m.y + sin(a) * d)
                c.setFillColor(renk(0xFFFFFF, r.sayi(0.2, 0.4)))
                c.fillEllipse(in: daire(p, r.sayi(0.3, 0.6)))
            }
            // Parlama: sol üstte hilal, küçük parlak nokta, sağ altta sönük yansıma.
            let hilal = CGPath(ellipseIn: daire(m, yaricap * 0.88), transform: nil)
                .subtracting(CGPath(ellipseIn: daire(CGPoint(x: m.x + yaricap * 0.17, y: m.y - yaricap * 0.17), yaricap * 0.9), transform: nil))
            kirp(c, hilal) {
                c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0.7), renk(0xFFFFFF, 0.1)], [0, 1]),
                                     start: CGPoint(x: m.x - yaricap * 0.6, y: m.y + yaricap * 0.6), end: m, options: [])
            }
            egikElips(c, CGPoint(x: m.x - yaricap * 0.36, y: m.y + yaricap * 0.42), 3.4, 1.7, aci: 0.75, 0xFFFFFF, 0.92)
            let alt = CGPath(ellipseIn: daire(m, yaricap * 0.86), transform: nil)
                .subtracting(CGPath(ellipseIn: daire(CGPoint(x: m.x - yaricap * 0.08, y: m.y + yaricap * 0.08), yaricap * 0.86), transform: nil))
            boya(c, alt, 0xFFFFFF, 0.22)
            // Dış hat.
            cizgi(c, dis, 0x06163F, 0.85, 0.8)
        }

        // MARK: - Kız Kulesi

        static let altin: [UInt32] = [0xFFF1B5, 0xE7BE5C, 0xA77A26, 0xF3D47E, 0xC0912F, 0x7C5512]
        static let altinKonum: [CGFloat] = [0, 0.2, 0.42, 0.6, 0.8, 1]

        static func kizKulesi(_ c: CGContext, _ k: CGRect) {
            let dis = CGPath(ellipseIn: k, transform: nil)
            let icK = k.insetBy(dx: 3, dy: 3)
            let ic = CGPath(ellipseIn: icK, transform: nil)
            cerceve(c, dis: dis, ic: ic, kutu: k, altin, altinKonum)
            kirp(c, ic) {
                c.saveGState()
                c.translateBy(x: icK.minX, y: icK.minY)
                kizKulesiManzarasi(c, icK.width, icK.height)
                c.restoreGState()
            }
            kubbe(c, ic, icK)
        }

        static func kizKulesiManzarasi(_ c: CGContext, _ w: CGFloat, _ h: CGFloat) {
            let ufuk = h * 0.42
            // Gün batımı göğü.
            c.drawLinearGradient(gr([0x2A2062, 0x6B3889, 0xD1587C, 0xFF9C57, 0xFFDB8E], [0, 0.3, 0.62, 0.86, 1]),
                                 start: CGPoint(x: 0, y: h), end: CGPoint(x: 0, y: ufuk), options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
            // Güneş ve hâlesi (ufka değiyor).
            let gunes = CGPoint(x: w * 0.71, y: ufuk + 3.6)
            isinsal(c, gunes, 18, [renk(0xFFEFB0, 0.8), renk(0xFFC46E, 0.35), renk(0xFFC46E, 0)], [0, 0.35, 1])
            c.setFillColor(renk(0xFFF7DC))
            c.fillEllipse(in: daire(gunes, 5))
            // Karşı kıyı: alçak tepeler, kubbe ve minareler.
            let kiyi = CGMutablePath()
            kiyi.move(to: CGPoint(x: 0, y: ufuk - 1))
            kiyi.addLine(to: CGPoint(x: 0, y: ufuk + 2.6))
            kiyi.addQuadCurve(to: CGPoint(x: w * 0.36, y: ufuk + 1.6), control: CGPoint(x: w * 0.18, y: ufuk + 4))
            kiyi.addLine(to: CGPoint(x: w * 0.36, y: ufuk - 1))
            kiyi.closeSubpath()
            kiyi.move(to: CGPoint(x: w * 0.8, y: ufuk - 1))
            kiyi.addQuadCurve(to: CGPoint(x: w, y: ufuk + 2.4), control: CGPoint(x: w * 0.88, y: ufuk + 2.8))
            kiyi.addLine(to: CGPoint(x: w, y: ufuk - 1))
            kiyi.closeSubpath()
            boya(c, kiyi, 0x5B3268)
            c.setFillColor(renk(0x5B3268))
            let cx = w * 0.17
            c.fill(CGRect(x: cx - 3.4, y: ufuk + 1.5, width: 6.8, height: 1.8))
            c.addArc(center: CGPoint(x: cx, y: ufuk + 3.2), radius: 2.6, startAngle: 0, endAngle: .pi, clockwise: false)
            c.fillPath()
            for mx in [cx - 4.6, cx + 4.6] {
                c.fill(CGRect(x: mx - 0.3, y: ufuk + 1.5, width: 0.6, height: 6.5))
                c.move(to: CGPoint(x: mx - 0.35, y: ufuk + 8))
                c.addLine(to: CGPoint(x: mx, y: ufuk + 9.6))
                c.addLine(to: CGPoint(x: mx + 0.35, y: ufuk + 8))
                c.fillPath()
            }
            // Deniz.
            c.saveGState()
            c.clip(to: CGRect(x: 0, y: 0, width: w, height: ufuk))
            c.drawLinearGradient(gr([0xF3A672, 0xC2617E, 0x5A3576, 0x251C4E], [0, 0.28, 0.66, 1]),
                                 start: CGPoint(x: 0, y: ufuk), end: .zero, options: [])
            c.restoreGState()
            // Güneşin denizdeki yansıması.
            for i in 0..<9 {
                let y = ufuk - 1.2 - CGFloat(i) * 2.1
                let g = 9.5 - CGFloat(i) * 0.85
                c.setFillColor(renk(0xFFE7AE, 0.75 - CGFloat(i) * 0.07))
                c.fill(CGRect(x: gunes.x - g / 2 + sin(CGFloat(i) * 1.7) * 0.8, y: y, width: g, height: 0.9))
            }
            // Dalgacıklar.
            var r = MantarRastgele(tohum: 3)
            c.setFillColor(renk(0xFFD0A0, 0.28))
            for _ in 0..<14 {
                let y = r.sayi(2, ufuk - 2)
                c.fill(CGRect(x: r.sayi(0, w - 4), y: y, width: r.sayi(1.5, 4), height: 0.45))
            }
            // Kız Kulesi ve adacığı.
            kizKulesiSilueti(c, x: w * 0.41, y: ufuk - 7.6)
            // Martılar.
            c.setStrokeColor(renk(0x2A1A3C, 0.85))
            c.setLineWidth(0.6)
            for (mx, my, s) in [(w * 0.2, h * 0.8, CGFloat(1)), (w * 0.29, h * 0.72, 0.8), (w * 0.55, h * 0.86, 0.65)] {
                c.move(to: CGPoint(x: mx - 2 * s, y: my + 0.5 * s))
                c.addQuadCurve(to: CGPoint(x: mx, y: my), control: CGPoint(x: mx - 1 * s, y: my + 1.3 * s))
                c.addQuadCurve(to: CGPoint(x: mx + 2 * s, y: my + 0.5 * s), control: CGPoint(x: mx + 1 * s, y: my + 1.3 * s))
                c.strokePath()
            }
            // Yazı.
            let yazi = metinYolu("İstanbul", font("SnellRoundhand-Black", 10.5))
            let bb = yazi.boundingBoxOfPath
            let yer = tasi(yazi, w / 2 - bb.midX, 3.6 - bb.minY)
            c.saveGState()
            golgeKoy(c, dx: 0, dy: -0.4, bulaniklik: 1.2, renk: renk(0x1A1030, 0.7))
            boya(c, yer, 0xFFF4E0)
            c.restoreGState()
        }

        static func kizKulesiSilueti(_ c: CGContext, x: CGFloat, y: CGFloat) {
            let siluet = renk(0x2A1A3C)
            c.setFillColor(siluet)
            // Kayalık adacık.
            let ada = CGMutablePath()
            ada.move(to: CGPoint(x: x - 15, y: y - 0.6))
            ada.addCurve(to: CGPoint(x: x - 9.5, y: y + 2.6), control1: CGPoint(x: x - 13, y: y + 1.4), control2: CGPoint(x: x - 11.5, y: y + 2.4))
            ada.addLine(to: CGPoint(x: x + 10.5, y: y + 2.6))
            ada.addCurve(to: CGPoint(x: x + 16, y: y - 0.6), control1: CGPoint(x: x + 12.5, y: y + 2.4), control2: CGPoint(x: x + 14.5, y: y + 1.2))
            ada.closeSubpath()
            c.addPath(ada)
            c.fillPath()
            // Rıhtım duvarı.
            c.fill(CGRect(x: x - 10, y: y + 2.4, width: 20.5, height: 2.8))
            // Soldaki alçak yapı ve küçük kubbesi.
            c.fill(CGRect(x: x - 9.2, y: y + 5, width: 6.6, height: 4.2))
            c.fillEllipse(in: CGRect(x: x - 8, y: y + 7.4, width: 4.2, height: 3.8))
            c.fill(CGRect(x: x - 6.1, y: y + 10.8, width: 0.4, height: 1.4))
            // Sağdaki çatılı yapı.
            c.fill(CGRect(x: x + 3, y: y + 5, width: 7, height: 3.6))
            c.move(to: CGPoint(x: x + 2.6, y: y + 8.5))
            c.addLine(to: CGPoint(x: x + 6.5, y: y + 10.6))
            c.addLine(to: CGPoint(x: x + 10.4, y: y + 8.5))
            c.fillPath()
            // Kule: gövde, balkon silmesi, köşk, külah, direk.
            c.fill(CGRect(x: x - 3.3, y: y + 5, width: 6.6, height: 14.5))
            c.fill(CGRect(x: x - 4.3, y: y + 19.2, width: 8.6, height: 1.4))
            c.fill(CGRect(x: x - 2.8, y: y + 20.5, width: 5.6, height: 4.2))
            c.move(to: CGPoint(x: x - 3.6, y: y + 24.6))
            c.addQuadCurve(to: CGPoint(x: x, y: y + 31), control: CGPoint(x: x - 1.2, y: y + 27))
            c.addQuadCurve(to: CGPoint(x: x + 3.6, y: y + 24.6), control: CGPoint(x: x + 1.2, y: y + 27))
            c.fillPath()
            c.fill(CGRect(x: x - 0.25, y: y + 30.5, width: 0.5, height: 4.4))
            // Bayrak.
            c.setFillColor(renk(0xE53935))
            c.move(to: CGPoint(x: x + 0.25, y: y + 34.9))
            c.addQuadCurve(to: CGPoint(x: x + 3.2, y: y + 34.7), control: CGPoint(x: x + 1.8, y: y + 35.4))
            c.addLine(to: CGPoint(x: x + 3.2, y: y + 33.1))
            c.addQuadCurve(to: CGPoint(x: x + 0.25, y: y + 33.3), control: CGPoint(x: x + 1.8, y: y + 33.8))
            c.fillPath()
            // Batan güneşin kenar ışığı (sağ kenarlar).
            c.setFillColor(renk(0xFF9E62, 0.55))
            c.fill(CGRect(x: x + 2.8, y: y + 5, width: 0.5, height: 14.2))
            c.fill(CGRect(x: x + 2.3, y: y + 20.6, width: 0.5, height: 4))
            // Işıklı pencereler.
            c.setFillColor(renk(0xFFC86E, 0.95))
            for (px, py) in [(x - 1.6, y + 8), (x + 0.6, y + 8), (x - 1.6, y + 12.5), (x + 0.6, y + 12.5), (x - 1.6, y + 16.5),
                             (x - 1.6, y + 21.8), (x + 0.6, y + 21.8), (x - 7.6, y + 6.4), (x - 5, y + 6.4), (x + 5, y + 6.2), (x + 7.5, y + 6.2)] {
                c.fill(CGRect(x: px, y: py, width: 1, height: 1.4))
            }
            // Denizdeki yansıması.
            c.setFillColor(renk(0x2A1A3C, 0.35))
            for i in 0..<4 {
                let g = 18 - CGFloat(i) * 4
                c.fill(CGRect(x: x - g / 2 + CGFloat(i % 2) * 0.8, y: y - 2 - CGFloat(i) * 1.6, width: g, height: 0.8))
            }
        }

        // MARK: - Galata Kulesi

        /// Üstü yarım daire kemerli plaket.
        static func kemer(_ r: CGRect, alt kose: CGFloat) -> CGPath {
            let yaricap = r.width / 2
            let yol = CGMutablePath()
            yol.move(to: CGPoint(x: r.minX, y: r.maxY - yaricap))
            yol.addArc(center: CGPoint(x: r.midX, y: r.maxY - yaricap), radius: yaricap, startAngle: .pi, endAngle: 0, clockwise: true)
            yol.addLine(to: CGPoint(x: r.maxX, y: r.minY + kose))
            yol.addArc(tangent1End: CGPoint(x: r.maxX, y: r.minY), tangent2End: CGPoint(x: r.maxX - kose, y: r.minY), radius: kose)
            yol.addLine(to: CGPoint(x: r.minX + kose, y: r.minY))
            yol.addArc(tangent1End: CGPoint(x: r.minX, y: r.minY), tangent2End: CGPoint(x: r.minX, y: r.minY + kose), radius: kose)
            yol.closeSubpath()
            return yol
        }

        static func galata(_ c: CGContext, _ k: CGRect) {
            let dis = kemer(k, alt: 6)
            let icK = k.insetBy(dx: 3, dy: 3)
            let ic = kemer(icK, alt: 3.5)
            cerceve(c, dis: dis, ic: ic, kutu: k, [0xFFFFFF, 0xF6F3EC, 0xE2DCD0, 0xF4F0E8, 0xCBC3B5], [0, 0.3, 0.55, 0.75, 1])
            cizgi(c, kemer(k.insetBy(dx: 1.5, dy: 1.5), alt: 4.8), 0x1F4FA3, 0.9, 0.7)
            kirp(c, ic) {
                c.saveGState()
                c.translateBy(x: icK.minX, y: icK.minY)
                galataManzarasi(c, icK.width, icK.height)
                c.restoreGState()
            }
            kubbe(c, ic, icK)
        }

        static func galataManzarasi(_ c: CGContext, _ w: CGFloat, _ h: CGFloat) {
            let ufuk: CGFloat = 12
            // Akşam göğü.
            c.drawLinearGradient(gr([0x111C47, 0x22397A, 0x4A6DB2, 0x9AA3C9, 0xF0B07A], [0, 0.38, 0.68, 0.86, 1]),
                                 start: CGPoint(x: 0, y: h), end: CGPoint(x: 0, y: ufuk + 2), options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
            // Yıldızlar.
            var r = MantarRastgele(tohum: 41)
            for _ in 0..<12 {
                let p = CGPoint(x: r.sayi(3, w - 3), y: r.sayi(h * 0.6, h - 3))
                c.setFillColor(renk(0xFFFFFF, r.sayi(0.45, 0.9)))
                c.fillEllipse(in: daire(p, r.sayi(0.22, 0.42)))
            }
            // Hilal.
            let ay = CGPoint(x: w * 0.22, y: h * 0.8)
            isinsal(c, ay, 8, [renk(0xFFF2C0, 0.3), renk(0xFFF2C0, 0)], [0, 1])
            let hilal = CGPath(ellipseIn: daire(ay, 3.6), transform: nil)
                .subtracting(CGPath(ellipseIn: daire(CGPoint(x: ay.x + 1.7, y: ay.y + 0.9), 3.1), transform: nil))
            boya(c, hilal, 0xFFF3C6)
            // Kulenin çevresindeki ışık.
            isinsal(c, CGPoint(x: w / 2, y: 34), 18, [renk(0xFFD9A0, 0.3), renk(0xFFD9A0, 0)], [0, 1])
            // Karşı kıyı: alçak yapılar ve iki cami (uzakta, biraz açık tonda).
            let uzak: UInt32 = 0x34477E
            c.setFillColor(renk(uzak))
            c.fill(CGRect(x: 0, y: ufuk - 1, width: w, height: 3))
            camiSilueti(c, x: 9.6, y: ufuk + 3.4, olcu: 0.92, renkKodu: uzak)
            camiSilueti(c, x: 35, y: ufuk + 3, olcu: 0.8, renkKodu: uzak)
            c.setFillColor(renk(0xFFCF66, 0.75))
            for (px, py) in [(CGFloat(4.6), ufuk + 0.4), (8.8, ufuk + 0.9), (12.6, ufuk + 0.4), (32.2, ufuk + 0.8), (37.4, ufuk + 0.4), (41, ufuk + 0.9)] {
                c.fill(CGRect(x: px, y: py, width: 0.7, height: 0.9))
            }
            // Ön tepe: Galata'nın evleri, ortada kule.
            let koyu: UInt32 = 0x18224A
            func tepeY(_ x: CGFloat) -> CGFloat { ufuk + 0.4 + 8.4 * exp(-pow((x - w / 2) / (w * 0.24), 2)) }
            let tepe = CGMutablePath()
            tepe.move(to: CGPoint(x: 0, y: ufuk - 1))
            var tx: CGFloat = 0
            while tx <= w + 0.5 {
                tepe.addLine(to: CGPoint(x: tx, y: tepeY(tx)))
                tx += 1
            }
            tepe.addLine(to: CGPoint(x: w, y: ufuk - 1))
            tepe.closeSubpath()
            boya(c, tepe, koyu)
            c.setFillColor(renk(koyu))
            let evler: [(x: CGFloat, g: CGFloat, b: CGFloat)] = [(6.6, 3.6, 2.8), (10.4, 3.8, 3.6), (14.2, 3.6, 3.8), (26.6, 3.6, 3.8), (30.2, 3.8, 3.4), (34, 3.6, 2.8)]
            for e in evler {
                let ey = tepeY(e.x + e.g / 2) - 1.6
                c.fill(CGRect(x: e.x, y: ey, width: e.g, height: e.b))
                c.move(to: CGPoint(x: e.x - 0.4, y: ey + e.b))
                c.addLine(to: CGPoint(x: e.x + e.g / 2, y: ey + e.b + 1.5))
                c.addLine(to: CGPoint(x: e.x + e.g + 0.4, y: ey + e.b))
                c.fillPath()
            }
            c.setFillColor(renk(0xFFCF66, 0.9))
            for (i, e) in evler.enumerated() {
                let ey = tepeY(e.x + e.g / 2) - 1.6
                c.fill(CGRect(x: e.x + (i % 2 == 0 ? 0.8 : 2.1), y: ey + e.b * 0.45, width: 0.9, height: 1.1))
            }
            // Kule.
            galataKulesi(c, x: w / 2, y: ufuk + 7.5)
            // Haliç: koyu su, ışıkların yansımaları.
            c.saveGState()
            c.clip(to: CGRect(x: 0, y: 0, width: w, height: ufuk - 1))
            c.drawLinearGradient(gr([0x2A3F7A, 0x0F1A3E], [0, 1]), start: CGPoint(x: 0, y: ufuk), end: .zero, options: [])
            for i in 0..<6 {
                let g = 4.6 - CGFloat(i) * 0.55
                c.setFillColor(renk(0xF3D9A8, 0.5 - CGFloat(i) * 0.07))
                c.fill(CGRect(x: w / 2 - g / 2 + sin(CGFloat(i) * 2.1) * 0.6, y: ufuk - 2.6 - CGFloat(i) * 1.7, width: g, height: 0.7))
            }
            for _ in 0..<12 {
                c.setFillColor(renk(0xFFCF66, r.sayi(0.25, 0.6)))
                c.fill(CGRect(x: r.sayi(1, w - 3), y: r.sayi(1, ufuk - 3), width: r.sayi(0.8, 2.4), height: 0.5))
            }
            c.restoreGState()
        }

        /// Kubbe ve iki minareli cami silueti; (x, y) gövdenin üst kenarının ortası.
        static func camiSilueti(_ c: CGContext, x: CGFloat, y: CGFloat, olcu s: CGFloat, renkKodu: UInt32) {
            c.setFillColor(renk(renkKodu))
            c.fill(CGRect(x: x - 6 * s, y: y - 5, width: 12 * s, height: 5 + 1.2 * s))
            c.fillEllipse(in: CGRect(x: x - 6.4 * s, y: y - 0.2 * s, width: 4.6 * s, height: 3.4 * s))
            c.fillEllipse(in: CGRect(x: x + 1.8 * s, y: y - 0.2 * s, width: 4.6 * s, height: 3.4 * s))
            c.fill(CGRect(x: x - 3.4 * s, y: y + 1 * s, width: 6.8 * s, height: 1.4 * s))
            c.move(to: CGPoint(x: x + 3.7 * s, y: y + 2.3 * s))
            c.addArc(center: CGPoint(x: x, y: y + 2.3 * s), radius: 3.7 * s, startAngle: 0, endAngle: .pi, clockwise: false)
            c.fillPath()
            c.fill(CGRect(x: x - 0.2 * s, y: y + 5.8 * s, width: 0.4 * s, height: 1.4 * s))
            for mx in [x - 8.4 * s, x + 8.4 * s] {
                c.fill(CGRect(x: mx - 0.55 * s, y: y - 5, width: 1.1 * s, height: 5 + 11 * s))
                c.fill(CGRect(x: mx - 0.95 * s, y: y + 7 * s, width: 1.9 * s, height: 0.6 * s))
                c.move(to: CGPoint(x: mx - 0.6 * s, y: y + 11 * s))
                c.addLine(to: CGPoint(x: mx, y: y + 13.8 * s))
                c.addLine(to: CGPoint(x: mx + 0.6 * s, y: y + 11 * s))
                c.fillPath()
            }
        }

        /// Küçük kemerli pencere; `alt` pencerenin alt ortası.
        static func pencere(_ c: CGContext, _ alt: CGPoint, _ yarim: CGFloat, _ boy: CGFloat, _ h: UInt32, _ a: CGFloat = 1) {
            let yol = CGMutablePath()
            yol.move(to: CGPoint(x: alt.x - yarim, y: alt.y))
            yol.addLine(to: CGPoint(x: alt.x - yarim, y: alt.y + boy - yarim))
            yol.addArc(center: CGPoint(x: alt.x, y: alt.y + boy - yarim), radius: yarim, startAngle: .pi, endAngle: 0, clockwise: true)
            yol.addLine(to: CGPoint(x: alt.x + yarim, y: alt.y))
            yol.closeSubpath()
            boya(c, yol, h, a)
        }

        /// Taş gövdeli, balkonlu, konik çatılı kule; (x, y) gövdenin tabanının ortası.
        static func galataKulesi(_ c: CGContext, x: CGFloat, y: CGFloat) {
            let govdeBoyu: CGFloat = 23.5
            let altG: CGFloat = 6.5, ustG: CGFloat = 5.8
            let govde = CGMutablePath()
            govde.move(to: CGPoint(x: x - altG, y: y))
            govde.addLine(to: CGPoint(x: x + altG, y: y))
            govde.addLine(to: CGPoint(x: x + ustG, y: y + govdeBoyu))
            govde.addLine(to: CGPoint(x: x - ustG, y: y + govdeBoyu))
            govde.closeSubpath()
            dogrusal(c, govde, [0xA9784A, 0xE9CC98, 0xF8E7C4, 0xE2C08C, 0x8E6238], [0, 0.28, 0.45, 0.72, 1],
                     CGPoint(x: x - altG, y: 0), CGPoint(x: x + altG, y: 0))
            // Taş sıraları.
            kirp(c, govde) {
                c.setFillColor(renk(0x6B4A2A, 0.14))
                var yy = y + 3
                while yy < y + govdeBoyu {
                    c.fill(CGRect(x: x - altG, y: yy, width: 2 * altG, height: 0.35))
                    yy += 2.6
                }
            }
            // Pencereler: iki sıra küçük kemerli pencere, bazıları ışıklı.
            for (i, py) in [y + 4.5, y + 9.5, y + 14.5, y + 19].enumerated() {
                for (j, px) in [x - 2.6, x + 2.4].enumerated() {
                    pencere(c, CGPoint(x: px, y: py), 0.75, 2.0, (i + j) % 3 == 0 ? 0xFFCF66 : 0x2A2342)
                }
            }
            // Balkon katı.
            let balkonY = y + govdeBoyu
            c.setFillColor(renk(0x4A3428))
            c.fill(CGRect(x: x - 7.9, y: balkonY - 0.5, width: 15.8, height: 0.9))
            dogrusal(c, CGPath(rect: CGRect(x: x - 7.5, y: balkonY + 0.4, width: 15, height: 3.2), transform: nil),
                     [0xB0844F, 0xF1DDB2, 0xD8B582, 0x8A6038], [0, 0.35, 0.7, 1], CGPoint(x: x - 7.5, y: 0), CGPoint(x: x + 7.5, y: 0))
            for i in 0..<5 {
                pencere(c, CGPoint(x: x - 5.6 + CGFloat(i) * 2.8, y: balkonY + 0.9), 0.8, 2.3, 0xFFD27A)
            }
            c.setFillColor(renk(0x3A2A20))
            c.fill(CGRect(x: x - 7.9, y: balkonY + 3.5, width: 15.8, height: 0.6))
            // Konik çatı.
            let catiY = balkonY + 4
            let tepe = CGPoint(x: x, y: catiY + 13)
            let cati = CGMutablePath()
            cati.move(to: CGPoint(x: x - 7.6, y: catiY))
            cati.addQuadCurve(to: tepe, control: CGPoint(x: x - 3.6, y: catiY + 4.5))
            cati.addQuadCurve(to: CGPoint(x: x + 7.6, y: catiY), control: CGPoint(x: x + 3.6, y: catiY + 4.5))
            cati.closeSubpath()
            dogrusal(c, cati, [0x7D8AA6, 0x56627E, 0x343D57, 0x262C40], [0, 0.35, 0.7, 1], CGPoint(x: x - 7.6, y: 0), CGPoint(x: x + 7.6, y: 0))
            kirp(c, cati) {
                for i in -3...3 {
                    c.move(to: CGPoint(x: x + CGFloat(i) * 2.1, y: catiY))
                    c.addLine(to: tepe)
                }
                c.setStrokeColor(renk(0x000000, 0.18))
                c.setLineWidth(0.3)
                c.strokePath()
            }
            // Alem.
            c.setFillColor(renk(0xE9C46A))
            c.fill(CGRect(x: x - 0.25, y: tepe.y - 0.5, width: 0.5, height: 3))
            c.fillEllipse(in: daire(CGPoint(x: x, y: tepe.y + 0.8), 0.65))
        }

        // MARK: - Kapadokya

        static func kapadokya(_ c: CGContext, _ k: CGRect) {
            let dis = CGPath(roundedRect: k, cornerWidth: 10, cornerHeight: 10, transform: nil)
            let icK = k.insetBy(dx: 3, dy: 3)
            let ic = CGPath(roundedRect: icK, cornerWidth: 7.5, cornerHeight: 7.5, transform: nil)
            cerceve(c, dis: dis, ic: ic, kutu: k, [0xE8A37A, 0xC96B44, 0xA04B2C, 0xD7835A, 0x8A3C20], [0, 0.25, 0.5, 0.72, 1])
            kirp(c, ic) {
                c.saveGState()
                c.translateBy(x: icK.minX, y: icK.minY)
                kapadokyaManzarasi(c, icK.width, icK.height)
                c.restoreGState()
            }
            kubbe(c, ic, icK)
        }

        static func kapadokyaManzarasi(_ c: CGContext, _ w: CGFloat, _ h: CGFloat) {
            // Sabah göğü.
            c.drawLinearGradient(gr([0x6FAEE0, 0xA9D0EC, 0xF3D3BC, 0xFCE3C0], [0, 0.45, 0.82, 1]),
                                 start: CGPoint(x: 0, y: h), end: CGPoint(x: 0, y: h * 0.42), options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
            isinsal(c, CGPoint(x: w * 0.82, y: h * 0.44), 22, [renk(0xFFF4D6, 0.7), renk(0xFFF4D6, 0)], [0, 1])
            // Uzak yayla.
            let yayla = CGMutablePath()
            yayla.move(to: CGPoint(x: 0, y: 16))
            yayla.addLine(to: CGPoint(x: 0, y: 24.5))
            yayla.addLine(to: CGPoint(x: 8, y: 25.5))
            yayla.addLine(to: CGPoint(x: 14, y: 24))
            yayla.addLine(to: CGPoint(x: 24, y: 24.4))
            yayla.addLine(to: CGPoint(x: 29, y: 27))
            yayla.addLine(to: CGPoint(x: 44, y: 27.2))
            yayla.addLine(to: CGPoint(x: 50, y: 24))
            yayla.addLine(to: CGPoint(x: 62, y: 25.2))
            yayla.addLine(to: CGPoint(x: w, y: 24))
            yayla.addLine(to: CGPoint(x: w, y: 16))
            yayla.closeSubpath()
            boya(c, yayla, 0xD9B3AA)
            // Uzak balonlar (pus içinde).
            balon(c, x: w * 0.53, y: h * 0.6, g: 3.8, b: 4.8, [0x43A047, 0xFDD835], pus: 0.35)
            balon(c, x: w * 0.08, y: h * 0.76, g: 4.4, b: 5.5, [0xEC407A, 0xFFFFFF], pus: 0.3)
            balon(c, x: w * 0.42, y: h * 0.84, g: 2.8, b: 3.5, [0xE53935, 0xFDD835], pus: 0.4)
            balon(c, x: w * 0.74, y: h * 0.52, g: 2.6, b: 3.2, [0xFDD835, 0x1E88E5], pus: 0.45)
            // Orta tepeler.
            let tepeler = CGMutablePath()
            tepeler.move(to: CGPoint(x: 0, y: 8))
            tepeler.addLine(to: CGPoint(x: 0, y: 19))
            tepeler.addCurve(to: CGPoint(x: 40, y: 19), control1: CGPoint(x: 12, y: 22.5), control2: CGPoint(x: 26, y: 17))
            tepeler.addCurve(to: CGPoint(x: w, y: 20), control1: CGPoint(x: 52, y: 21.5), control2: CGPoint(x: 62, y: 21))
            tepeler.addLine(to: CGPoint(x: w, y: 8))
            tepeler.closeSubpath()
            boya(c, tepeler, 0xE5BA92)
            // Arka sıra peri bacaları (soluk).
            for (x, y, b, g, sapka) in [(CGFloat(6.5), CGFloat(15), CGFloat(11), CGFloat(6.2), true), (14.5, 16, 14, 7, true),
                                       (55, 16, 12, 6.4, true), (63, 15, 8.5, 6, false), (38.5, 16.5, 7, 5.4, false)] {
                peribacasi(c, x: x, y: y, b: b, g: g, sapka: sapka, pus: 0.32, kapi: false)
            }
            // Ön sıra peri bacaları.
            peribacasi(c, x: 11.5, y: 4, b: 12, g: 10, sapka: false, pus: 0, kapi: true)
            peribacasi(c, x: 23, y: 5, b: 21, g: 10.5, sapka: true, pus: 0, kapi: true)
            peribacasi(c, x: 33.5, y: 5, b: 15, g: 9.5, sapka: true, pus: 0, kapi: false)
            peribacasi(c, x: 46, y: 5, b: 25, g: 11.5, sapka: true, pus: 0, kapi: true)
            peribacasi(c, x: 58.5, y: 4, b: 14, g: 10.5, sapka: false, pus: 0, kapi: true)
            // Ön zemin ve çalılar.
            let zemin = CGMutablePath()
            zemin.move(to: CGPoint(x: 0, y: 0))
            zemin.addLine(to: CGPoint(x: 0, y: 7))
            zemin.addCurve(to: CGPoint(x: w, y: 6.5), control1: CGPoint(x: w * 0.3, y: 4.5), control2: CGPoint(x: w * 0.7, y: 9))
            zemin.addLine(to: CGPoint(x: w, y: 0))
            zemin.closeSubpath()
            dogrusal(c, zemin, [0xE7B585, 0xCF9563], [0, 1], CGPoint(x: 0, y: 8), .zero)
            var r = MantarRastgele(tohum: 19)
            for _ in 0..<9 {
                let p = CGPoint(x: r.sayi(2, w - 2), y: r.sayi(1, 5))
                c.setFillColor(renk(r.sayi(0, 1) < 0.5 ? 0x6F8A3A : 0x8A9B45))
                c.fillEllipse(in: elips(p, r.sayi(1.2, 2.2), r.sayi(0.8, 1.3)))
            }
            // Yakın balonlar.
            balon(c, x: w * 0.27, y: h * 0.6, g: 12, b: 15.5, [0xE53935, 0xFDD835], pus: 0)
            balon(c, x: w * 0.6, y: h * 0.74, g: 8, b: 10, [0x1E88E5, 0xFFFFFF], pus: 0.06)
            balon(c, x: w * 0.86, y: h * 0.63, g: 6.2, b: 8, [0xFB8C00, 0x8E24AA], pus: 0.12)
        }

        /// Sıcak hava balonu: dilimli zarf, sepet ve ipleri. (x, y) zarfın ağzı; `g` genişlik, `b` zarfın boyu.
        static func balon(_ c: CGContext, x: CGFloat, y: CGFloat, g: CGFloat, b: CGFloat, _ renkler: [UInt32], pus: CGFloat) {
            let pusRengi: UInt32 = 0xDCE8F2
            let birinci = karistir(renkler[0], pusRengi, pus), ikinci = karistir(renkler[1], pusRengi, pus)
            let yaricap = g / 2
            let ekvator = y + b - yaricap
            let agiz = g * 0.15
            let zarf = CGMutablePath()
            zarf.move(to: CGPoint(x: x - agiz, y: y))
            zarf.addCurve(to: CGPoint(x: x - yaricap, y: ekvator), control1: CGPoint(x: x - yaricap * 0.55, y: y + (ekvator - y) * 0.35),
                          control2: CGPoint(x: x - yaricap, y: ekvator - (ekvator - y) * 0.45))
            zarf.addArc(center: CGPoint(x: x, y: ekvator), radius: yaricap, startAngle: .pi, endAngle: 0, clockwise: true)
            zarf.addCurve(to: CGPoint(x: x + agiz, y: y), control1: CGPoint(x: x + yaricap, y: ekvator - (ekvator - y) * 0.45),
                          control2: CGPoint(x: x + yaricap * 0.55, y: y + (ekvator - y) * 0.35))
            zarf.closeSubpath()
            boya(c, zarf, birinci)
            for (i, s) in [CGFloat(0.66), 0.3].enumerated() {
                var t = CGAffineTransform(translationX: x, y: 0).scaledBy(x: s, y: 1).translatedBy(x: -x, y: 0)
                if let dilim = zarf.copy(using: &t) { boya(c, dilim, i == 0 ? ikinci : birinci) }
            }
            kirp(c, zarf) {
                c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0.3), renk(0xFFFFFF, 0), renk(0x000000, 0.3)], [0, 0.45, 1]),
                                     start: CGPoint(x: x - yaricap, y: 0), end: CGPoint(x: x + yaricap, y: 0), options: [])
            }
            if g > 5 { parilti(c, CGPoint(x: x - yaricap * 0.4, y: ekvator + yaricap * 0.4), yaricap * 0.45, 0.45) }
            // İpler ve sepet.
            let sepetG = max(1, g * 0.2)
            let sepetY = y - max(1.4, b * 0.2)
            c.setStrokeColor(renk(karistir(0x4A3220, pusRengi, pus), 0.85))
            c.setLineWidth(max(0.25, g * 0.03))
            c.strokeLineSegments(between: [CGPoint(x: x - agiz, y: y), CGPoint(x: x - sepetG / 2, y: sepetY + sepetG * 0.7),
                                           CGPoint(x: x + agiz, y: y), CGPoint(x: x + sepetG / 2, y: sepetY + sepetG * 0.7)])
            c.setFillColor(renk(karistir(0x6D4C2E, pusRengi, pus)))
            c.fill(CGRect(x: x - sepetG / 2, y: sepetY, width: sepetG, height: sepetG * 0.75))
        }

        /// Peri bacası: koni biçimli tüf, kimisinin tepesinde koyu bazalt şapka. (x, y) tabanın ortası.
        static func peribacasi(_ c: CGContext, x: CGFloat, y: CGFloat, b: CGFloat, g: CGFloat, sapka: Bool, pus: CGFloat, kapi: Bool) {
            let pusRengi: UInt32 = 0xF2DCCB
            let yol = CGMutablePath()
            yol.move(to: CGPoint(x: x - g / 2, y: y))
            yol.addCurve(to: CGPoint(x: x - g * 0.17, y: y + b * 0.94), control1: CGPoint(x: x - g * 0.34, y: y + b * 0.25),
                         control2: CGPoint(x: x - g * 0.2, y: y + b * 0.6))
            yol.addCurve(to: CGPoint(x: x + g * 0.17, y: y + b * 0.94), control1: CGPoint(x: x - g * 0.15, y: y + b + g * 0.12),
                         control2: CGPoint(x: x + g * 0.15, y: y + b + g * 0.12))
            yol.addCurve(to: CGPoint(x: x + g / 2, y: y), control1: CGPoint(x: x + g * 0.2, y: y + b * 0.6),
                         control2: CGPoint(x: x + g * 0.34, y: y + b * 0.25))
            yol.closeSubpath()
            let acik = karistir(0xF7DFBD, pusRengi, pus), orta = karistir(0xE6BF93, pusRengi, pus), koyu = karistir(0xBF8C60, pusRengi, pus)
            dogrusal(c, yol, [acik, orta, koyu], [0.1, 0.5, 1], CGPoint(x: x - g / 2, y: 0), CGPoint(x: x + g / 2, y: 0))
            // Aşınma çizgileri.
            kirp(c, yol) {
                c.setStrokeColor(renk(karistir(0x9A6A42, pusRengi, pus), 0.22))
                c.setLineWidth(0.35)
                for o in [CGFloat(-0.22), 0.05, 0.28] {
                    c.move(to: CGPoint(x: x + g * o, y: y))
                    c.addQuadCurve(to: CGPoint(x: x + g * o * 0.3, y: y + b * 0.85), control: CGPoint(x: x + g * o * 0.9, y: y + b * 0.5))
                }
                c.strokePath()
            }
            if sapka {
                let sy = y + b + g * 0.02
                let sapkaYolu = CGMutablePath()
                sapkaYolu.addEllipse(in: CGRect(x: x - g * 0.34, y: sy - g * 0.1, width: g * 0.68, height: g * 0.22))
                sapkaYolu.addEllipse(in: CGRect(x: x - g * 0.19, y: sy - g * 0.02, width: g * 0.38, height: g * 0.32))
                dogrusal(c, sapkaYolu, [karistir(0x9A7966, pusRengi, pus), karistir(0x5C4234, pusRengi, pus)], [0, 1],
                         CGPoint(x: x - g * 0.3, y: 0), CGPoint(x: x + g * 0.3, y: 0))
            }
            if kapi {
                let renkKodu = karistir(0x5A3524, pusRengi, pus)
                pencere(c, CGPoint(x: x - g * 0.06, y: y + b * 0.1), max(0.6, g * 0.07), max(1.6, g * 0.2), renkKodu)
                pencere(c, CGPoint(x: x + g * 0.12, y: y + b * 0.42), max(0.45, g * 0.05), max(1, g * 0.12), renkKodu)
            }
        }

        // MARK: - Çay bardağı

        static func cay(_ c: CGContext, _ k: CGRect) {
            let a = k.insetBy(dx: 2.2, dy: 2.2)
            let cx = a.midX
            // Tabak.
            let tabakM = CGPoint(x: cx, y: a.minY + 5)
            let tabak = CGPath(ellipseIn: elips(tabakM, a.width / 2, 4.4), transform: nil)
            let tabakAlt = CGPath(ellipseIn: elips(CGPoint(x: cx, y: tabakM.y - 1.2), a.width / 2 - 1.6, 3.6), transform: nil)
            // Bardak.
            let taban = tabakM.y + 0.6, agizY = a.maxY - 1.6
            let bardak = bardakYolu(cx, taban: taban, agiz: agizY)
            let agizElips = CGPath(ellipseIn: elips(CGPoint(x: cx, y: agizY), bardakAgzi - 0.3, 1.6), transform: nil)
            kesikKenar(c, birlesim([tabak, tabakAlt, bardak, agizElips]), kalinlik: 2.2)
            // Tabak: kalınlığı, üst yüzü, kırmızı kenar şeridi ve yaldız çizgi.
            boya(c, tabakAlt, 0xB9B2A8)
            dogrusal(c, tabak, [0xFFFFFF, 0xEFECE6, 0xD9D4CB], [0, 0.6, 1], CGPoint(x: 0, y: tabakM.y + 4.4), CGPoint(x: 0, y: tabakM.y - 4.4))
            let serit = CGMutablePath()
            serit.addPath(tabak)
            serit.addEllipse(in: elips(tabakM, a.width / 2 - 1.8, 3.4))
            boya(c, serit, 0xC62828, ciftTek: true)
            cizgi(c, CGPath(ellipseIn: elips(tabakM, a.width / 2 - 2.2, 3.2), transform: nil), 0xD9AE45, 0.9, 0.45)
            boya(c, CGPath(ellipseIn: elips(CGPoint(x: cx, y: tabakM.y + 0.3), 8, 2), transform: nil), 0x000000, 0.08)
            // Bardağın içi: kalın cam dip, çay, çayın yüzü, boş kısım.
            let cayUst = agizY - 5.2
            kirp(c, bardak) {
                // Tavşan kanı çay: kenarlarda koyu, ortada ışığı geçiren kırmızı.
                c.drawLinearGradient(gr([0x6A1308, 0xA82A12, 0xD9542A, 0xE8743A, 0xB8361A, 0x5E1006], [0, 0.18, 0.4, 0.52, 0.8, 1]),
                                     start: CGPoint(x: cx - 12, y: 0), end: CGPoint(x: cx + 12, y: 0), options: [])
                // Belde biraz daha koyu, dipte ışık toplanır.
                c.drawLinearGradient(gradyan([renk(0xFFB070, 0.35), renk(0x000000, 0), renk(0x000000, 0.12), renk(0x000000, 0)], [0, 0.25, 0.5, 1]),
                                     start: CGPoint(x: 0, y: taban + 3), end: CGPoint(x: 0, y: cayUst), options: [])
                // Kalın cam dip.
                c.setFillColor(renk(0xF4E3DA, 0.92))
                c.fill(CGRect(x: cx - 12, y: taban - 2, width: 24, height: 5))
                c.setFillColor(renk(0xE07A50, 0.35))
                c.fillEllipse(in: elips(CGPoint(x: cx, y: taban + 2.6), 5.6, 1.1))
                // Çayın üstündeki boş cam.
                c.setFillColor(renk(0xF2F7FA))
                c.fill(CGRect(x: cx - 13, y: cayUst, width: 26, height: agizY - cayUst + 2))
                c.setFillColor(renk(0xBFD3DE, 0.5))
                c.fill(CGRect(x: cx - 13, y: cayUst, width: 26, height: 0.6))
            }
            // Çayın yüzü.
            let yuzG = yariGenislik(bardak, y: cayUst, orta: cx) - 0.6
            let yuz = CGPath(ellipseIn: elips(CGPoint(x: cx, y: cayUst), yuzG, 1.3), transform: nil)
            dogrusal(c, yuz, [0xC8461C, 0xE88A44, 0xB83A16], [0, 0.45, 1], CGPoint(x: cx - yuzG, y: 0), CGPoint(x: cx + yuzG, y: 0))
            egikElips(c, CGPoint(x: cx - yuzG * 0.35, y: cayUst + 0.2), 2.2, 0.45, aci: 0, 0xFFFFFF, 0.55)
            // Ağız: arka iç duvar ve yaldızlı kenar.
            boya(c, agizElips, 0xE4EEF3)
            cizgi(c, agizElips, 0xD9AE45, 1, 0.9)
            kirp(c, bardak) {
                c.setFillColor(renk(0xD9AE45, 0.95))
                c.fill(CGRect(x: cx - 13, y: agizY - 2.3, width: 26, height: 0.7))
            }
            // Cam parlamaları: bardağın duvarına paralel; solda geniş, sağda ince.
            func duvarCizgisi(_ yon: CGFloat, _ iceri: CGFloat, _ bas: CGFloat, _ son: CGFloat) -> CGPath {
                let yol = CGMutablePath()
                var y = bas
                while y <= son {
                    let p = CGPoint(x: cx + yon * (yariGenislik(bardak, y: y, orta: cx) - iceri), y: y)
                    if y == bas { yol.move(to: p) } else { yol.addLine(to: p) }
                    y += 0.5
                }
                return yol
            }
            cizgi(c, duvarCizgisi(-1, 1.9, taban + 2.5, agizY - 3.5), 0xFFFFFF, 0.6, 1.2)
            cizgi(c, duvarCizgisi(1, 1.5, taban + 5, taban + 20), 0xFFFFFF, 0.35, 0.7)
            cizgi(c, bardak, 0x5A2A18, 0.35, 0.5)
        }

        /// Yolun `y` yüksekliğindeki yarım genişliği (ortadan kenara).
        static func yariGenislik(_ yol: CGPath, y: CGFloat, orta: CGFloat) -> CGFloat {
            var x = orta
            let sinir = yol.boundingBoxOfPath.maxX + 1
            while x < sinir, yol.contains(CGPoint(x: x + 0.1, y: y)) { x += 0.1 }
            return x - orta
        }

        static let bardakAgzi: CGFloat = 11.2

        /// İnce belli (lale biçimli) çay bardağı: dipte göbek, ortada bel, ağza doğru açılır.
        static func bardakYolu(_ cx: CGFloat, taban: CGFloat, agiz: CGFloat) -> CGPath {
            let b = agiz - taban
            let tabanG: CGFloat = 5.8, gobekG: CGFloat = 8.4, belG: CGFloat = 5.9, agizG = bardakAgzi
            let gobekY = taban + b * 0.2, belY = taban + b * 0.5
            let yol = CGMutablePath()
            yol.move(to: CGPoint(x: cx - tabanG, y: taban))
            yol.addCurve(to: CGPoint(x: cx - gobekG, y: gobekY), control1: CGPoint(x: cx - tabanG - 1.8, y: taban + 1),
                         control2: CGPoint(x: cx - gobekG, y: gobekY - 4))
            yol.addCurve(to: CGPoint(x: cx - belG, y: belY), control1: CGPoint(x: cx - gobekG, y: gobekY + 4.5),
                         control2: CGPoint(x: cx - belG, y: belY - 5.5))
            yol.addCurve(to: CGPoint(x: cx - agizG, y: agiz), control1: CGPoint(x: cx - belG, y: belY + 8),
                         control2: CGPoint(x: cx - agizG + 0.6, y: agiz - 8))
            yol.addLine(to: CGPoint(x: cx + agizG, y: agiz))
            yol.addCurve(to: CGPoint(x: cx + belG, y: belY), control1: CGPoint(x: cx + agizG - 0.6, y: agiz - 8),
                         control2: CGPoint(x: cx + belG, y: belY + 8))
            yol.addCurve(to: CGPoint(x: cx + gobekG, y: gobekY), control1: CGPoint(x: cx + belG, y: belY - 5.5),
                         control2: CGPoint(x: cx + gobekG, y: gobekY + 4.5))
            yol.addCurve(to: CGPoint(x: cx + tabanG, y: taban), control1: CGPoint(x: cx + gobekG, y: gobekY - 4),
                         control2: CGPoint(x: cx + tabanG + 1.8, y: taban + 1))
            yol.addQuadCurve(to: CGPoint(x: cx - tabanG, y: taban), control: CGPoint(x: cx, y: taban - 1.4))
            yol.closeSubpath()
            return yol
        }

        // MARK: - Simit

        static func simit(_ c: CGContext, _ k: CGRect) {
            let m = CGPoint(x: k.midX, y: k.midY)
            let disR = k.width / 2 - 0.6, icR: CGFloat = 14.2
            /// Burgulu hamurun hafifçe dalgalı kenarı.
            func cember(_ r0: CGFloat, _ genlik: CGFloat, _ faz: CGFloat) -> CGPath {
                let yol = CGMutablePath()
                let n = 200
                for i in 0..<n {
                    let a = CGFloat(i) / CGFloat(n) * 2 * .pi
                    let rr = r0 + genlik * sin(a * 18 + faz) + 0.35 * sin(a * 3 + 1)
                    let p = CGPoint(x: m.x + cos(a) * rr, y: m.y + sin(a) * rr)
                    if i == 0 { yol.move(to: p) } else { yol.addLine(to: p) }
                }
                yol.closeSubpath()
                return yol
            }
            func kutupsal(_ r: CGFloat, _ a: CGFloat) -> CGPoint { CGPoint(x: m.x + cos(a) * r, y: m.y + sin(a) * r) }
            let dis = cember(disR, 0.35, 0)
            let ic = cember(icR, 0.3, 0.6)
            let halka = CGMutablePath()
            halka.addPath(dis)
            halka.addPath(ic)
            cizgi(c, dis, 0x3A1404, 0.6, 1.0)
            kirp(c, halka, ciftTek: true) {
                // Kesit: iç ve dış kenarlar koyu, ortası (tepesi) açık; pekmezli kabuğun kızıl kahvesi.
                c.drawRadialGradient(gr([0x5A2006, 0xA24A1A, 0xD07A38, 0xB0561E, 0x4A1A04], [0, 0.2, 0.47, 0.76, 1]),
                                     startCenter: m, startRadius: icR - 0.6, endCenter: m, endRadius: disR + 0.6,
                                     options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
                // Burgu: iki kol hamur birbirine sarılmış; her turda eğik bir oluk ve aralarında kabarık sırt.
                let sayi = 18
                for i in 0..<sayi {
                    let a0 = CGFloat(i) / CGFloat(sayi) * 2 * .pi
                    let b0 = a0 + .pi / CGFloat(sayi)
                    let sirt = CGMutablePath()
                    sirt.move(to: kutupsal(icR + 1, b0 + 0.03))
                    sirt.addQuadCurve(to: kutupsal(disR - 1.2, b0 + 0.27), control: kutupsal((icR + disR) / 2, b0 + 0.2))
                    cizgi(c, sirt, 0xF5B66C, 0.32, 3)
                    cizgi(c, sirt, 0xFFD9A0, 0.28, 1)
                    let oluk = CGMutablePath()
                    oluk.move(to: kutupsal(icR - 1, a0 - 0.02))
                    oluk.addQuadCurve(to: kutupsal(disR + 1, a0 + 0.3), control: kutupsal((icR + disR) / 2, a0 + 0.2))
                    cizgi(c, oluk, 0x3A1404, 0.55, 0.9)
                }
                // Yönlü ışık: sol üst aydınlık, sağ alt gölgede.
                c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0.18), renk(0xFFFFFF, 0), renk(0x000000, 0.28)], [0, 0.5, 1]),
                                     start: CGPoint(x: k.minX, y: k.maxY), end: CGPoint(x: k.maxX, y: k.minY), options: [])
                // Susamlar: sık, kimi kızarmış.
                var r = MantarRastgele(tohum: 61)
                for _ in 0..<260 {
                    let a = r.sayi(0, 2 * .pi)
                    let t = r.sayi(0.06, 0.94)
                    let p = kutupsal(icR + (disR - icR) * t, a)
                    let kenar = 1 - abs(t - 0.5) * 1.1
                    c.saveGState()
                    c.translateBy(x: p.x, y: p.y)
                    c.rotate(by: r.sayi(0, .pi))
                    let s = CGRect(x: -0.95, y: -0.5 * kenar, width: 1.9, height: 1.0 * kenar)
                    c.setFillColor(renk(0x3A1404, 0.35))
                    c.fillEllipse(in: s.offsetBy(dx: 0.2, dy: -0.25))
                    let ton = r.sayi(0, 1)
                    c.setFillColor(renk(ton < 0.2 ? 0xD9B06A : ton < 0.5 ? 0xEED7A2 : 0xFAEDCB))
                    c.fillEllipse(in: s)
                    c.restoreGState()
                }
            }
            cizgi(c, ic, 0x3A1404, 0.55, 0.7)
            // Fırından çıkmış parlaklık.
            kirp(c, halka, ciftTek: true) {
                parilti(c, CGPoint(x: m.x - disR * 0.55, y: m.y + disR * 0.55), 8, 0.4, basiklik: 0.55, aci: -0.8)
            }
        }

        // MARK: - Lale

        static func lale(_ c: CGContext, _ k: CGRect) {
            let a = k.insetBy(dx: 2.2, dy: 2.2)
            func p(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: a.minX + x, y: a.minY + y) }
            let ortaX = a.minX + 16.8
            // Yapraklar.
            let solYaprak = CGMutablePath()
            solYaprak.move(to: p(15.4, 1.5))
            solYaprak.addCurve(to: p(1.6, 30), control1: p(6, 5), control2: p(0.8, 17))
            solYaprak.addCurve(to: p(16.4, 6.5), control1: p(8.5, 21), control2: p(13.2, 11))
            solYaprak.closeSubpath()
            let sagYaprak = CGMutablePath()
            sagYaprak.move(to: p(18.2, 1.5))
            sagYaprak.addCurve(to: p(32.2, 22), control1: p(27.5, 4), control2: p(32.4, 13))
            sagYaprak.addCurve(to: p(17.2, 6.5), control1: p(26.5, 15), control2: p(20.6, 9.5))
            sagYaprak.closeSubpath()
            // Sap.
            let sap = CGMutablePath()
            sap.move(to: p(16.8, 1))
            sap.addCurve(to: p(16.8, 28), control1: p(15.6, 10), control2: p(17.8, 19))
            let sapAlani = sap.copy(strokingWithWidth: 2.6, lineCap: .round, lineJoin: .round, miterLimit: 2)
            // Çiçek: iki yan taç yaprak, öndeki orta yaprak; uçları sivri (Osmanlı lalesi gibi).
            let solTac = CGMutablePath()
            solTac.move(to: p(16, 27))
            solTac.addCurve(to: p(4.2, 51.5), control1: p(7, 29), control2: p(2.4, 40))
            solTac.addCurve(to: p(15.2, 41), control1: p(9.5, 47.5), control2: p(12.8, 44))
            solTac.closeSubpath()
            let sagTac = aynala(solTac, ortaX)
            let ortaTac = CGMutablePath()
            ortaTac.move(to: p(16.8, 26))
            ortaTac.addCurve(to: p(9.2, 38.5), control1: p(10.8, 27), control2: p(8.8, 32.5))
            ortaTac.addCurve(to: p(16.8, 53.4), control1: p(9.6, 45.5), control2: p(14, 50.5))
            ortaTac.addCurve(to: p(24.4, 38.5), control1: p(19.6, 50.5), control2: p(24, 45.5))
            ortaTac.addCurve(to: p(16.8, 26), control1: p(24.8, 32.5), control2: p(22.8, 27))
            ortaTac.closeSubpath()
            kesikKenar(c, birlesim([solYaprak, sagYaprak, sapAlani, solTac, sagTac, ortaTac]), kalinlik: 2.2)
            // Yapraklar ve sap.
            for (yaprak, bas, son) in [(solYaprak as CGPath, p(14, 3), p(3, 28)), (sagYaprak as CGPath, p(19, 3), p(31, 20))] {
                dogrusal(c, yaprak, [0x1B5E20, 0x388E3C, 0x66BB6A], [0, 0.6, 1], bas, son)
                let damar = CGMutablePath()
                damar.move(to: bas)
                damar.addQuadCurve(to: son, control: CGPoint(x: (bas.x + son.x) / 2 + (son.x > bas.x ? -3 : 3), y: (bas.y + son.y) / 2))
                kirp(c, yaprak) { cizgi(c, damar, 0xA5D6A7, 0.55, 0.6) }
                cizgi(c, yaprak, 0x0F3D14, 0.6, 0.6)
            }
            c.addPath(sap)
            c.setStrokeColor(renk(0x2E7D32))
            c.setLineWidth(2.6)
            c.strokePath()
            cizgi(c, tasi(sap, -0.5, 0), 0x81C784, 0.6, 0.7)
            // Yan taç yaprakları (arkada, biraz koyu).
            for tac in [solTac as CGPath, sagTac] {
                let kutu = tac.boundingBoxOfPath
                dogrusal(c, tac, [0x8E0E0E, 0xC62828, 0xEF5350], [0, 0.55, 1], CGPoint(x: 0, y: kutu.minY), CGPoint(x: 0, y: kutu.maxY))
                cizgi(c, tac, 0x5E0A0A, 0.6, 0.6)
            }
            // Orta taç yaprağı.
            dogrusal(c, ortaTac, [0x9E1414, 0xE53935, 0xFF6F60, 0xE53935, 0xA31515], [0, 0.3, 0.5, 0.72, 1], p(9.2, 0), p(24.4, 0))
            kirp(c, ortaTac) {
                c.drawLinearGradient(gradyan([renk(0x6B0A0A, 0.45), renk(0x6B0A0A, 0)], [0, 1]), start: p(0, 26), end: p(0, 34), options: [])
                let orta = CGMutablePath()
                orta.move(to: p(16.4, 29))
                orta.addQuadCurve(to: p(16.8, 51), control: p(15.6, 41))
                cizgi(c, orta, 0xFFCDD2, 0.55, 0.8)
            }
            cizgi(c, ortaTac, 0x5E0A0A, 0.65, 0.6)
            // Parlak baskı.
            parilti(c, p(13.5, 44), 4.5, 0.3, basiklik: 0.5, aci: 1.2)
        }

        // MARK: - Plaka

        static func plakaFontu(_ boy: CGFloat) -> NSFont {
            NSFont.systemFont(ofSize: boy, weight: .bold, width: .condensed)
        }

        /// Plaka yazısının puntosu: en uzun yazı ("34 İSTANBUL") levhaya sığacak kadar; bütün plakalarda aynı.
        static let plakaPuntosu: CGFloat = {
            let genislik = metinYolu("34 İSTANBUL", plakaFontu(100)).boundingBoxOfPath.width
            return min(24, 100 * 92 / max(1, genislik))
        }()

        static func plaka(_ c: CGContext, _ k: CGRect, _ metin: String) {
            let govde = CGPath(roundedRect: k, cornerWidth: 4.5, cornerHeight: 4.5, transform: nil)
            cizgi(c, govde, 0x000000, 0.38, 1.0)
            dogrusal(c, govde, [0xFFFFFF, 0xF6F6F4, 0xDCDCD8], [0, 0.55, 1], CGPoint(x: 0, y: k.maxY), CGPoint(x: 0, y: k.minY))
            let ic = k.insetBy(dx: 2.3, dy: 2.3)
            let icYol = CGPath(roundedRect: ic, cornerWidth: 2.6, cornerHeight: 2.6, transform: nil)
            // Mavi TR şeridi.
            let serit = CGRect(x: ic.minX, y: ic.minY, width: 13.5, height: ic.height)
            kirp(c, icYol) {
                c.clip(to: serit)
                c.drawLinearGradient(gr([0x2C5BD0, 0x1A3F9E, 0x14327F], [0, 0.6, 1]), start: CGPoint(x: 0, y: serit.maxY),
                                     end: CGPoint(x: 0, y: serit.minY), options: [])
            }
            let tr = metinYolu("TR", NSFont.systemFont(ofSize: 8.5, weight: .bold))
            let trKutu = tr.boundingBoxOfPath
            boya(c, tasi(tr, serit.midX - trKutu.midX, serit.minY + 3.2 - trKutu.minY), 0xFFFFFF)
            // Siyah çerçeve (kabartma).
            c.saveGState()
            golgeKoy(c, dx: 0.3, dy: -0.4, bulaniklik: 0.4, renk: renk(0x000000, 0.3))
            cizgi(c, icYol, 0x121212, 1, 1.3)
            c.restoreGState()
            // Kabartma harfler.
            let f = plakaFontu(plakaPuntosu)
            let yazi = metinYolu(metin, f)
            let yk = yazi.boundingBoxOfPath
            let alan = CGRect(x: serit.maxX, y: ic.minY, width: ic.maxX - serit.maxX, height: ic.height)
            let yer = tasi(yazi, alan.midX - yk.midX, (alan.midY - f.capHeight / 2).rounded(.toNearestOrEven))
            c.saveGState()
            golgeKoy(c, dx: 0.35, dy: -0.5, bulaniklik: 0.5, renk: renk(0x000000, 0.35))
            boya(c, yer, 0x161616)
            c.restoreGState()
            let yb = yer.boundingBoxOfPath
            dogrusal(c, yer, [0x555555, 0x161616, 0x000000], [0, 0.5, 1], CGPoint(x: 0, y: yb.maxY), CGPoint(x: 0, y: yb.minY))
            // Parlama: çapraz geniş bant ve üst kenarda ince ışık.
            kirp(c, govde) {
                c.saveGState()
                c.translateBy(x: k.minX + k.width * 0.62, y: k.midY)
                c.rotate(by: 0.5)
                c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0), renk(0xFFFFFF, 0.28), renk(0xFFFFFF, 0)], [0, 0.5, 1]),
                                     start: CGPoint(x: -14, y: 0), end: CGPoint(x: 14, y: 0), options: [])
                c.restoreGState()
                cizgi(c, CGPath(roundedRect: k.insetBy(dx: 0.5, dy: 0.5).offsetBy(dx: 0, dy: -0.3), cornerWidth: 4, cornerHeight: 4, transform: nil),
                      0xFFFFFF, 0.8, 0.6)
            }
        }

        // MARK: - Harf

        static let alfabe = Array("ABCÇDEFGĞHIİJKLMNOÖPRSŞTUÜVYZ")

        static func yuvarlakFont(_ boy: CGFloat) -> NSFont {
            let duzFont = NSFont.systemFont(ofSize: boy, weight: .black)
            if let d = duzFont.fontDescriptor.withDesign(.rounded), let f = NSFont(descriptor: d, size: boy) { return f }
            return duzFont
        }

        static func harf(_ c: CGContext, _ k: CGRect, renkNo: Int) {
            let n = alfabe.count
            let liste = raptiyeRenkleri
            let ana = liste[((renkNo % liste.count) + liste.count) % liste.count].renk
            let font = yuvarlakFont(100)
            let ham = metinYolu(String(alfabe[((renkNo % n) + n) % n]), font)
            let bb = ham.boundingBoxOfPath
            guard bb.width > 0, bb.height > 0 else { return }
            let derinlik: CGFloat = 2.4, kayma: CGFloat = 0.5
            let alan = CGRect(x: k.minX + 1, y: k.minY + 1 + derinlik, width: k.width - 2 - kayma, height: k.height - 2 - derinlik)
            // Bütün harfler aynı boyda: ölçü büyük harf yüksekliğinden; sığmazsa küçülür.
            let s = min(alan.height * 0.84 / font.capHeight, alan.width / bb.width, alan.height / bb.height)
            var t = CGAffineTransform(translationX: alan.midX - bb.midX * s, y: alan.midY - bb.midY * s).scaledBy(x: s, y: s)
            guard let yuz = ham.copy(using: &t) else { return }
            // Plastik kalıbın yan yüzü: harf alt sağa doğru kaydırılarak.
            var parcalar: [CGPath] = [yuz]
            var adim: CGFloat = 0.4
            while adim <= derinlik + 0.01 {
                parcalar.append(tasi(yuz, kayma * adim / derinlik, -adim))
                adim += 0.4
            }
            let butun = birlesim(parcalar)
            let yan = karistir(ana, 0x000000, ana == 0xF2F2F2 ? 0.3 : 0.38)
            cizgi(c, butun, karistir(ana, 0x000000, 0.7), 0.5, 1.0)
            let bk = butun.boundingBoxOfPath
            dogrusal(c, butun, [yan, karistir(yan, 0x000000, 0.25)], [0, 1], CGPoint(x: 0, y: bk.maxY), CGPoint(x: 0, y: bk.minY))
            // Ön yüz.
            let yk = yuz.boundingBoxOfPath
            dogrusal(c, yuz, [karistir(ana, 0xFFFFFF, 0.3), ana, karistir(ana, 0x000000, 0.06)], [0, 0.55, 1],
                     CGPoint(x: 0, y: yk.maxY), CGPoint(x: 0, y: yk.minY))
            // Yuvarlatılmış kenar: üst kenarlarda ışık, alt kenarlarda gölge.
            kirp(c, yuz) {
                let disari = CGMutablePath()
                disari.addRect(k.insetBy(dx: -20, dy: -20))
                disari.addPath(yuz)
                c.saveGState()
                golgeKoy(c, dx: 0, dy: 1.1, bulaniklik: 1.6, renk: renk(0x000000, 0.4))
                c.addPath(disari)
                c.setFillColor(renk(0x000000))
                c.fillPath(using: .evenOdd)
                c.restoreGState()
                c.saveGState()
                golgeKoy(c, dx: 0, dy: -1.1, bulaniklik: 1.4, renk: renk(0xFFFFFF, 0.7))
                c.addPath(disari)
                c.setFillColor(renk(0x000000))
                c.fillPath(using: .evenOdd)
                c.restoreGState()
                // Üstte parlak plastik yansıma.
                c.drawLinearGradient(gradyan([renk(0xFFFFFF, 0.32), renk(0xFFFFFF, 0)], [0, 1]),
                                     start: CGPoint(x: 0, y: yk.maxY), end: CGPoint(x: 0, y: yk.midY), options: [])
            }
            cizgi(c, yuz, karistir(ana, 0x000000, 0.5), 0.35, 0.5)
        }

        // MARK: - Çilek

        static func cilek(_ c: CGContext, _ k: CGRect) {
            let cx = k.midX
            let govde = CGMutablePath()
            govde.move(to: CGPoint(x: cx, y: k.minY + 1))
            govde.addCurve(to: CGPoint(x: k.maxX - 1.5, y: k.minY + 25), control1: CGPoint(x: cx + 9, y: k.minY + 2.5), control2: CGPoint(x: k.maxX - 1, y: k.minY + 14))
            govde.addCurve(to: CGPoint(x: cx, y: k.minY + 33.5), control1: CGPoint(x: k.maxX - 2, y: k.minY + 31), control2: CGPoint(x: cx + 8, y: k.minY + 34))
            govde.addCurve(to: CGPoint(x: k.minX + 1.5, y: k.minY + 25), control1: CGPoint(x: cx - 8, y: k.minY + 34), control2: CGPoint(x: k.minX + 2, y: k.minY + 31))
            govde.addCurve(to: CGPoint(x: cx, y: k.minY + 1), control1: CGPoint(x: k.minX + 1, y: k.minY + 14), control2: CGPoint(x: cx - 9, y: k.minY + 2.5))
            govde.closeSubpath()
            cizgi(c, govde, 0x5E0610, 0.6, 1.1)
            kirp(c, govde) {
                isinsal(c, CGPoint(x: cx - 5, y: k.minY + 24), 27, [renk(0xFF7A72), renk(0xEC2B33), renk(0xB4101C), renk(0x7C0A14)], [0, 0.35, 0.75, 1])
            }
            // Çekirdekler: çukurcuk ve sarı tohum.
            var r = MantarRastgele(tohum: 5)
            var y: CGFloat = k.minY + 4.5
            var sira = 0
            while y < k.minY + 31 {
                var x: CGFloat = k.minX + (sira % 2 == 0 ? 3 : 5.2)
                while x < k.maxX - 2 {
                    let p = CGPoint(x: x + r.sayi(-0.4, 0.4), y: y + r.sayi(-0.4, 0.4))
                    let pay: CGFloat = 1.6
                    if [CGPoint(x: p.x - pay, y: p.y), CGPoint(x: p.x + pay, y: p.y), CGPoint(x: p.x, y: p.y - pay), CGPoint(x: p.x, y: p.y + pay)]
                        .allSatisfy({ govde.contains($0) }) {
                        c.setFillColor(renk(0x6E0712, 0.4))
                        c.fillEllipse(in: elips(CGPoint(x: p.x + 0.15, y: p.y - 0.2), 0.95, 1.2))
                        egikElips(c, CGPoint(x: p.x, y: p.y + 0.15), 0.55, 0.85, aci: (p.x - cx) * 0.03, 0xF9E27A, 1)
                    }
                    x += 4.4
                }
                y += 3.8
                sira += 1
            }
            // Parlama.
            kirp(c, govde) {
                parilti(c, CGPoint(x: cx - 8, y: k.minY + 22), 6, 0.55, basiklik: 0.55, aci: 1.1)
            }
            egikElips(c, CGPoint(x: cx - 9.5, y: k.minY + 21.5), 1.6, 0.8, aci: 1.1, 0xFFFFFF, 0.8)
            // Yaprak çanağı.
            let merkez = CGPoint(x: cx, y: k.minY + 33)
            for (ux, uy, gen) in [(CGFloat(-15), CGFloat(-4), CGFloat(2.6)), (-9, -7.5, 2.4), (-2.5, -5, 2.2), (4.5, -7, 2.4), (11.5, -6.5, 2.5),
                                  (15.5, -2.5, 2.4), (-11, 2.5, 2.2), (9.5, 3, 2.2)] {
                let uc = CGPoint(x: merkez.x + ux, y: merkez.y + uy)
                let dx = uc.x - merkez.x, dy = uc.y - merkez.y
                let boy = max(0.01, hypot(dx, dy))
                let nx = -dy / boy * gen, ny = dx / boy * gen
                let ortaN = CGPoint(x: merkez.x + dx * 0.45, y: merkez.y + dy * 0.45 + 0.8)
                let yaprak = CGMutablePath()
                yaprak.move(to: merkez)
                yaprak.addQuadCurve(to: uc, control: CGPoint(x: ortaN.x + nx, y: ortaN.y + ny))
                yaprak.addQuadCurve(to: merkez, control: CGPoint(x: ortaN.x - nx, y: ortaN.y - ny))
                yaprak.closeSubpath()
                cizgi(c, yaprak, 0x0F3D14, 0.7, 0.9)
                dogrusal(c, yaprak, [0x66BB6A, 0x2E7D32], [0, 1], merkez, uc)
            }
            // Sap.
            let sap = CGMutablePath()
            sap.move(to: CGPoint(x: cx, y: k.minY + 33))
            sap.addQuadCurve(to: CGPoint(x: cx + 2.5, y: k.maxY - 1.2), control: CGPoint(x: cx - 0.5, y: k.maxY - 4))
            cizgi(c, sap, 0x1B4D1F, 0.8, 3.2)
            cizgi(c, sap, 0x5D9A35, 1, 2.2)
        }

        // MARK: - Kedi

        static func kedi(_ c: CGContext, _ k: CGRect) {
            let a = k.insetBy(dx: 2.2, dy: 2.2)
            let w = a.width, h = a.height
            let mx = a.midX
            // Baş: geniş, yanakları dolgun; üstte iki üçgen kulak.
            let yuzR = CGRect(x: a.minX + 0.4, y: a.minY + 0.3, width: w - 0.8, height: h * 0.76)
            let yuz = CGPath(ellipseIn: yuzR, transform: nil)
            func kulak(_ yon: CGFloat, ic oran: CGFloat) -> CGPath {
                let dis = CGPoint(x: mx + yon * w * 0.45, y: a.minY + h * 0.5)
                let uc = CGPoint(x: mx + yon * w * 0.35, y: a.maxY - 0.3)
                let icNokta = CGPoint(x: mx + yon * w * 0.1, y: a.minY + h * 0.72)
                let orta = CGPoint(x: (dis.x + uc.x + icNokta.x) / 3, y: (dis.y + uc.y + icNokta.y) / 3)
                func kucult(_ p: CGPoint) -> CGPoint { CGPoint(x: orta.x + (p.x - orta.x) * oran, y: orta.y + (p.y - orta.y) * oran) }
                let d = kucult(dis), u = kucult(uc), i = kucult(icNokta)
                let yol = CGMutablePath()
                yol.move(to: d)
                yol.addQuadCurve(to: u, control: CGPoint(x: (d.x + u.x) / 2 + yon * 1.2, y: (d.y + u.y) / 2 + 1))
                yol.addQuadCurve(to: i, control: CGPoint(x: (u.x + i.x) / 2 + yon * 1.6, y: (u.y + i.y) / 2 + 1.6))
                yol.closeSubpath()
                return yol
            }
            let bas = birlesim([yuz, kulak(-1, ic: 1), kulak(1, ic: 1)])
            kesikKenar(c, bas, kalinlik: 2.2)
            // Turuncu tekir kürk.
            dogrusal(c, bas, [0xF9BE6E, 0xF09A45, 0xDA7A2C], [0, 0.55, 1], CGPoint(x: 0, y: a.maxY), CGPoint(x: 0, y: a.minY))
            // Kulakların içi.
            for yon in [CGFloat(-1), 1] {
                let ic = tasi(kulak(yon, ic: 0.55), -yon * 0.4, -0.6)
                let kk = ic.boundingBoxOfPath
                dogrusal(c, ic, [0xF8B8C4, 0xE98BA0], [0, 1], CGPoint(x: 0, y: kk.minY), CGPoint(x: 0, y: kk.maxY))
            }
            kirp(c, bas) {
                // Alın çizgileri ("M") ve yanak çizgileri.
                c.setStrokeColor(renk(0xC2601C, 0.85))
                c.setLineCap(.round)
                for (x0, y0, x1, y1, kalin) in [(mx, a.minY + 30.5, mx, a.minY + 24.5, CGFloat(1.7)), (mx - 4.6, a.minY + 30, mx - 3, a.minY + 25, 1.5),
                                                (mx + 4.6, a.minY + 30, mx + 3, a.minY + 25, 1.5)] {
                    c.setLineWidth(kalin)
                    c.move(to: CGPoint(x: x0, y: y0))
                    c.addLine(to: CGPoint(x: x1, y: y1))
                    c.strokePath()
                }
                c.setLineWidth(1.3)
                for yon in [CGFloat(-1), 1] {
                    for (yy, uz) in [(a.minY + 16.5, CGFloat(5.5)), (a.minY + 12.5, 4.5)] {
                        let x0 = mx + yon * (w / 2 + 0.5)
                        c.move(to: CGPoint(x: x0, y: yy + 0.6))
                        c.addQuadCurve(to: CGPoint(x: x0 - yon * uz, y: yy), control: CGPoint(x: x0 - yon * uz * 0.5, y: yy + 1.1))
                        c.strokePath()
                    }
                }
                // Beyaz ağız ve çene.
                c.setFillColor(renk(0xFFF8EE))
                c.fillEllipse(in: daire(CGPoint(x: mx - 3.7, y: a.minY + 8.4), 5.1))
                c.fillEllipse(in: daire(CGPoint(x: mx + 3.7, y: a.minY + 8.4), 5.1))
                c.fillEllipse(in: elips(CGPoint(x: mx, y: a.minY + 4), 5.2, 3.2))
                c.move(to: CGPoint(x: mx - 2.6, y: a.minY + 11))
                c.addLine(to: CGPoint(x: mx, y: a.minY + 21))
                c.addLine(to: CGPoint(x: mx + 2.6, y: a.minY + 11))
                c.fillPath()
                // Al yanaklar.
                c.setFillColor(renk(0xFF8A9A, 0.35))
                c.fillEllipse(in: elips(CGPoint(x: mx - 13.5, y: a.minY + 9), 3, 1.8))
                c.fillEllipse(in: elips(CGPoint(x: mx + 13.5, y: a.minY + 9), 3, 1.8))
                // Bıyıklar.
                c.setStrokeColor(renk(0xFFFFFF, 0.9))
                c.setLineWidth(0.5)
                for yon in [CGFloat(-1), 1] {
                    for (y0, y1) in [(a.minY + 10.2, a.minY + 12.6), (a.minY + 9.2, a.minY + 9.0), (a.minY + 8.2, a.minY + 5.6)] {
                        c.move(to: CGPoint(x: mx + yon * 7.4, y: y0))
                        c.addQuadCurve(to: CGPoint(x: mx + yon * 21, y: y1), control: CGPoint(x: mx + yon * 14, y: (y0 + y1) / 2 + 0.8))
                        c.strokePath()
                    }
                }
            }
            // Gözler: iri, badem biçimli, yeşil; dikey göz bebeği ve ışıltılar.
            for yon in [CGFloat(-1), 1] {
                let gm = CGPoint(x: mx + yon * 9.6, y: a.minY + 16.8)
                c.saveGState()
                c.translateBy(x: gm.x, y: gm.y)
                c.rotate(by: yon * 0.12)
                c.setFillColor(renk(0x2E1A0E))
                c.fillEllipse(in: CGRect(x: -4.7, y: -3.8, width: 9.4, height: 7.6))
                let iris = CGPath(ellipseIn: CGRect(x: -4.0, y: -3.1, width: 8.0, height: 6.2), transform: nil)
                kirp(c, iris) {
                    isinsal(c, CGPoint(x: 0, y: 1), 4.6, [renk(0xE6F48A), renk(0xA6D13E), renk(0x5E8E1E)], [0, 0.55, 1])
                }
                c.setFillColor(renk(0x120A05))
                c.fillEllipse(in: CGRect(x: -1.05, y: -3, width: 2.1, height: 6))
                c.setFillColor(renk(0xFFFFFF, 0.95))
                c.fillEllipse(in: CGRect(x: -2.9, y: 0.4, width: 2, height: 2))
                c.setFillColor(renk(0xFFFFFF, 0.6))
                c.fillEllipse(in: CGRect(x: 1.4, y: -2.1, width: 0.9, height: 0.9))
                c.restoreGState()
            }
            // Burun ve ağız.
            let burun = CGMutablePath()
            burun.move(to: CGPoint(x: mx - 2.3, y: a.minY + 14))
            burun.addQuadCurve(to: CGPoint(x: mx + 2.3, y: a.minY + 14), control: CGPoint(x: mx, y: a.minY + 14.8))
            burun.addQuadCurve(to: CGPoint(x: mx, y: a.minY + 11.6), control: CGPoint(x: mx + 1.6, y: a.minY + 12.4))
            burun.addQuadCurve(to: CGPoint(x: mx - 2.3, y: a.minY + 14), control: CGPoint(x: mx - 1.6, y: a.minY + 12.4))
            burun.closeSubpath()
            dogrusal(c, burun, [0xF7A1AE, 0xD9667A], [0, 1], CGPoint(x: 0, y: a.minY + 14.6), CGPoint(x: 0, y: a.minY + 11.6))
            cizgi(c, burun, 0x8A3A48, 0.6, 0.4)
            let agiz = CGMutablePath()
            agiz.move(to: CGPoint(x: mx, y: a.minY + 11.6))
            agiz.addLine(to: CGPoint(x: mx, y: a.minY + 10.2))
            agiz.move(to: CGPoint(x: mx - 2.8, y: a.minY + 9.7))
            agiz.addQuadCurve(to: CGPoint(x: mx, y: a.minY + 10.2), control: CGPoint(x: mx - 1.2, y: a.minY + 8.6))
            agiz.addQuadCurve(to: CGPoint(x: mx + 2.8, y: a.minY + 9.7), control: CGPoint(x: mx + 1.2, y: a.minY + 8.6))
            cizgi(c, agiz, 0x5A3020, 0.9, 0.7)
            cizgi(c, bas, 0x7A4418, 0.75, 0.9)
        }
    }
}
