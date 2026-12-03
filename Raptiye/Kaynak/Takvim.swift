import AppKit

/// Güneş doğuşu ve batışı hesaplanırken kullanılan şehir.
enum TakvimSehri: String, CaseIterable, Identifiable {
    case istanbul, ankara, izmir, bursa, antalya, adana, konya, trabzon, diyarbakir, erzurum

    var id: String { rawValue }

    var ad: String {
        switch self {
        case .istanbul: "İstanbul"
        case .ankara: "Ankara"
        case .izmir: "İzmir"
        case .bursa: "Bursa"
        case .antalya: "Antalya"
        case .adana: "Adana"
        case .konya: "Konya"
        case .trabzon: "Trabzon"
        case .diyarbakir: "Diyarbakır"
        case .erzurum: "Erzurum"
        }
    }

    /// Enlem ve boylam (derece).
    var konum: (enlem: Double, boylam: Double) {
        switch self {
        case .istanbul: (41.008, 28.978)
        case .ankara: (39.933, 32.860)
        case .izmir: (38.423, 27.143)
        case .bursa: (40.188, 29.061)
        case .antalya: (36.897, 30.713)
        case .adana: (37.000, 35.321)
        case .konya: (37.871, 32.485)
        case .trabzon: (41.003, 39.717)
        case .diyarbakir: (37.914, 40.230)
        case .erzurum: (39.904, 41.267)
        }
    }
}

/// Yaprak takvimin bir günü: tarih, Hicri tarih, tatil, günün sözü, güneş saatleri.
struct TakvimGunu {
    let gun: Int
    let ay: Int
    let yil: Int
    let ayAdi: String
    let haftaGunu: String
    /// Pazar ya da resmî tatil: gün kırmızı basılır.
    let kirmizi: Bool
    /// Resmî tatil ya da anma/kutlama günü.
    let ozelGun: String?
    let hicri: String
    let yilinGunu: Int
    let kalanGun: Int
    let soz: String
    let gunes: (dogus: String, batis: String)?
    let sehir: String

    private static let aylar = ["OCAK", "ŞUBAT", "MART", "NİSAN", "MAYIS", "HAZİRAN", "TEMMUZ", "AĞUSTOS", "EYLÜL", "EKİM", "KASIM", "ARALIK"]
    private static let gunler = ["PAZAR", "PAZARTESİ", "SALI", "ÇARŞAMBA", "PERŞEMBE", "CUMA", "CUMARTESİ"]
    private static let hicriAylar = ["Muharrem", "Safer", "Rebiülevvel", "Rebiülahir", "Cemaziyelevvel", "Cemaziyelahir",
                                     "Recep", "Şaban", "Ramazan", "Şevval", "Zilkade", "Zilhicce"]

    init(_ tarih: Date, sehir: TakvimSehri) {
        var takvim = Calendar(identifier: .gregorian)
        takvim.timeZone = .current
        let b = takvim.dateComponents([.day, .month, .year, .weekday], from: tarih)
        gun = b.day ?? 1
        ay = b.month ?? 1
        yil = b.year ?? 2026
        ayAdi = Self.aylar[(ay - 1 + 12) % 12]
        let haftaNo = (b.weekday ?? 1) - 1
        haftaGunu = Self.gunler[haftaNo]
        yilinGunu = takvim.ordinality(of: .day, in: .year, for: tarih) ?? 1
        let yilGunSayisi = takvim.range(of: .day, in: .year, for: tarih)?.count ?? 365
        kalanGun = yilGunSayisi - yilinGunu

        var hicriTakvim = Calendar(identifier: .islamicUmmAlQura)
        hicriTakvim.timeZone = .current
        let h = hicriTakvim.dateComponents([.day, .month, .year], from: tarih)
        let hAy = h.month ?? 1, hGun = h.day ?? 1
        hicri = "Hicrî \(hGun) \(Self.hicriAylar[(hAy - 1 + 12) % 12]) \(h.year ?? 1448)"
        let yarin = takvim.date(byAdding: .day, value: 1, to: tarih) ?? tarih
        let hy = hicriTakvim.dateComponents([.day, .month], from: yarin)

        let tatil = Self.resmiTatil(gun: gun, ay: ay, hicriGun: hGun, hicriAy: hAy)
        ozelGun = tatil ?? Self.ozel(gun: gun, ay: ay, haftaNo: haftaNo, hicriGun: hGun, hicriAy: hAy,
                                     yarinHicriGun: hy.day ?? 0, yarinHicriAy: hy.month ?? 0)
        kirmizi = haftaNo == 0 || tatil != nil
        soz = Self.sozler[(yil * 367 + yilinGunu) % Self.sozler.count]
        gunes = Self.gunesSaatleri(tarih, sehir: sehir)
        self.sehir = sehir.ad
    }

    private static func resmiTatil(gun: Int, ay: Int, hicriGun: Int, hicriAy: Int) -> String? {
        switch (ay, gun) {
        case (1, 1): return "Yılbaşı"
        case (4, 23): return "Ulusal Egemenlik ve Çocuk Bayramı"
        case (5, 1): return "Emek ve Dayanışma Günü"
        case (5, 19): return "Atatürk'ü Anma, Gençlik ve Spor Bayramı"
        case (7, 15): return "Demokrasi ve Millî Birlik Günü"
        case (8, 30): return "Zafer Bayramı"
        case (10, 29): return "Cumhuriyet Bayramı"
        default: break
        }
        if hicriAy == 10, (1...3).contains(hicriGun) { return "Ramazan Bayramı \(hicriGun). gün" }
        if hicriAy == 12, (10...13).contains(hicriGun) { return "Kurban Bayramı \(hicriGun - 9). gün" }
        return nil
    }

    private static func ozel(gun: Int, ay: Int, haftaNo: Int, hicriGun: Int, hicriAy: Int, yarinHicriGun: Int, yarinHicriAy: Int) -> String? {
        switch (ay, gun) {
        case (3, 8): return "Dünya Kadınlar Günü"
        case (3, 18): return "Çanakkale Zaferi"
        case (11, 10): return "Atatürk'ü Anma Günü"
        case (11, 24): return "Öğretmenler Günü"
        case (10, 28): return "Cumhuriyet Bayramı arifesi"
        default: break
        }
        if ay == 5, haftaNo == 0, (8...14).contains(gun) { return "Anneler Günü" }
        if ay == 6, haftaNo == 0, (15...21).contains(gun) { return "Babalar Günü" }
        if yarinHicriAy == 10, yarinHicriGun == 1 { return "Ramazan Bayramı arifesi" }
        if hicriAy == 12, hicriGun == 9 { return "Kurban Bayramı arifesi" }
        if hicriAy == 9, hicriGun == 1 { return "Ramazan'ın ilk günü" }
        return nil
    }

    /// Gün doğumu ve batımı (NOAA'nın yaklaşık formülü, birkaç dakika hassasiyetle).
    private static func gunesSaatleri(_ tarih: Date, sehir: TakvimSehri) -> (dogus: String, batis: String)? {
        var takvim = Calendar(identifier: .gregorian)
        takvim.timeZone = .current
        guard let n = takvim.ordinality(of: .day, in: .year, for: tarih) else { return nil }
        let (enlem, boylam) = sehir.konum
        let g = 2 * Double.pi / 365 * Double(n - 1)
        let zamanDenklemi = 229.18 * (0.000075 + 0.001868 * cos(g) - 0.032077 * sin(g) - 0.014615 * cos(2 * g) - 0.040849 * sin(2 * g))
        let egim = 0.006918 - 0.399912 * cos(g) + 0.070257 * sin(g) - 0.006758 * cos(2 * g) + 0.000907 * sin(2 * g)
            - 0.002697 * cos(3 * g) + 0.00148 * sin(3 * g)
        let e = enlem * .pi / 180
        let x = cos(90.833 * .pi / 180) / (cos(e) * cos(egim)) - tan(e) * tan(egim)
        guard abs(x) <= 1 else { return nil }
        let saatAcisi = acos(x) * 180 / .pi
        let fark = Double(TimeZone.current.secondsFromGMT(for: tarih)) / 60
        func yaz(_ dakikaUTC: Double) -> String {
            let d = Int((dakikaUTC + fark).rounded())
            let gunDakika = ((d % 1440) + 1440) % 1440
            return String(format: "%02d.%02d", gunDakika / 60, gunDakika % 60)
        }
        return (yaz(720 - 4 * (boylam + saatAcisi) - zamanDenklemi), yaz(720 - 4 * (boylam - saatAcisi) - zamanDenklemi))
    }

    /// Günün sözü: halk atasözleri (her gün bir başkası).
    static let sozler = [
        "Damlaya damlaya göl olur.", "Sakla samanı, gelir zamanı.", "Ak akçe kara gün içindir.",
        "Bugünün işini yarına bırakma.", "Acele işe şeytan karışır.", "Bin ölç, bir biç.",
        "Söz gümüşse sükût altındır.", "Ağaç yaşken eğilir.", "Komşu komşunun külüne muhtaçtır.",
        "Tatlı dil yılanı deliğinden çıkarır.", "Yuvayı dişi kuş yapar.", "Ayağını yorganına göre uzat.",
        "Az veren candan, çok veren maldan.", "Bir elin nesi var, iki elin sesi var.", "Birlikten kuvvet doğar.",
        "Dost acı söyler.", "Emek olmadan yemek olmaz.", "Gülme komşuna, gelir başına.",
        "İşleyen demir ışıldar.", "Keskin sirke küpüne zarardır.", "Meyve veren ağacı taşlarlar.",
        "Rüzgâr eken fırtına biçer.", "Sabır acıdır, meyvesi tatlıdır.", "Su testisi su yolunda kırılır.",
        "Üzüm üzüme baka baka kararır.", "Yalancının mumu yatsıya kadar yanar.", "Akıl akıldan üstündür.",
        "Aç ayı oynamaz.", "Ağlamayan çocuğa meme vermezler.", "Ateş düştüğü yeri yakar.",
        "Az olsun, öz olsun.", "Balık baştan kokar.", "Bal tutan parmağını yalar.",
        "Bilmemek ayıp değil, öğrenmemek ayıp.", "Bir musibet bin nasihatten yeğdir.", "Boş çuval dik durmaz.",
        "Çok bilen çok yanılır.", "Dağ dağa kavuşmaz, insan insana kavuşur.", "Davulun sesi uzaktan hoş gelir.",
        "Denize düşen yılana sarılır.", "Derdini söylemeyen derman bulamaz.", "Eğri otur, doğru söyle.",
        "El elden üstündür.", "Eski dost düşman olmaz.", "Görünen köy kılavuz istemez.",
        "Güneş balçıkla sıvanmaz.", "Hatasız kul olmaz.", "Her işte bir hayır vardır.",
        "Her yiğidin bir yoğurt yiyişi vardır.", "İki gönül bir olunca samanlık seyran olur.", "İyilik eden iyilik bulur.",
        "Kervan yolda düzülür.", "Kaz gelecek yerden tavuk esirgenmez.", "Lafla peynir gemisi yürümez.",
        "Mum dibine ışık vermez.", "Nerede birlik, orada dirlik.", "Ne ekersen onu biçersin.",
        "Öfkeyle kalkan zararla oturur.", "Perşembenin gelişi çarşambadan bellidir.", "Sabreden derviş muradına ermiş.",
        "Sağlık varlıktan iyidir.", "Tok, açın hâlinden bilmez.", "Üzümünü ye, bağını sorma.",
        "Yol yürümekle, borç ödemekle biter.", "Zararın neresinden dönülse kârdır.", "Bir fincan kahvenin kırk yıl hatırı vardır.",
        "Çocuktan al haberi.", "Dereyi görmeden paçaları sıvama.", "Ateş olmayan yerden duman çıkmaz.",
        "Kul sıkışmayınca Hızır yetişmez.", "Her şeyin yenisi, dostun eskisi.", "Su uyur, düşman uyumaz.",
        "Gün doğmadan neler doğar.", "Bugün bana ise yarın sana.", "Yerin kulağı vardır.",
        "Gülü seven dikenine katlanır.", "Ne doğrarsan aşına, o çıkar kaşığına.", "Ummadık taş baş yarar.",
        "Kendi düşen ağlamaz.", "Bin bilsen de bir bilene danış.", "Dost başa, düşman ayağa bakar.",
        "Gönül ne kahve ister ne kahvehane; gönül sohbet ister, kahve bahane.", "Komşunun tavuğu komşuya kaz görünür.",
        "Ak koyunun kara kuzusu da olur.", "Ağır kazan geç kaynar.", "Atın ölümü arpadan olsun.",
        "Kimse ayranım ekşi demez.", "Bakarsan bağ olur, bakmazsan dağ olur.", "Elden gelen öğün olmaz, o da vaktinde bulunmaz.",
        "Her kuşun eti yenmez.", "İnsan yedisinde neyse yetmişinde de odur.", "Kazın ayağı öyle değil.",
        "Kırk yıllık Kâni olur mu Yani?", "Koyun bulunmayan yerde keçiye Abdurrahman Çelebi derler.",
        "Mart kapıdan baktırır, kazma kürek yaktırır.", "Misafir umduğunu değil, bulduğunu yer.",
        "Sütten ağzı yanan yoğurdu üfleyerek yer.", "Tavşan dağa küsmüş, dağın haberi olmamış.",
        "Yağmur yağarken küpleri doldur.", "Zaman her şeyin ilacıdır.",
    ]
}

extension MantarCizici {
    static let takvimBoyutu = CGSize(width: 204, height: 300)
    /// En üstteki yaprağın arkalık üzerindeki yeri.
    static let takvimSayfaAlani = CGRect(x: 13, y: 12, width: 178, height: 214)

    private static let murekkepKoyu: UInt32 = 0x221D18
    private static let takvimKirmizisi: UInt32 = 0xB3261E

    /// Gazete kâğıdına basılmış gibi: hafif kayık baskı (renk ayrımı) ve mürekkep.
    private static func basili(_ metin: String, _ c: CGContext, alan: CGRect, font: NSFont, renk r: UInt32, hizalama: NSTextAlignment = .center,
                               dikeyOrtala: Bool = true) {
        yaz(metin, c, alan: alan.offsetBy(dx: 0.5, dy: -0.4), font: font, renk: r, alfa: 0.22, hizalama: hizalama, dikeyOrtala: dikeyOrtala)
        yaz(metin, c, alan: alan, font: font, renk: r, alfa: 0.9, hizalama: hizalama, dikeyOrtala: dikeyOrtala)
    }

    /// Takvimin tek yaprağı: eski gazete kâğıdı gibi sarımsı, büyük gün numarası, hafta günü, günün sözü.
    static func takvimSayfasi(_ g: TakvimGunu, olcek: CGFloat) -> CGImage {
        let b = takvimSayfaAlani.size
        let c = baglam(b, olcek)
        let tum = CGRect(origin: .zero, size: b)
        // Gazete kâğıdı: sarımsı, kenarlara doğru biraz daha eskimiş, lifli.
        c.drawLinearGradient(gradyan([renk(0xF4EDD9), renk(0xEDE3C9)], [0, 1]), start: CGPoint(x: 0, y: b.height), end: CGPoint(x: b.width, y: 0), options: [])
        greniUygula(c, tum, alfa: 0.16)
        var r = MantarRastgele(tohum: UInt64(g.yil * 400 + g.yilinGunu))
        for _ in 0..<26 {
            c.setStrokeColor(renk(0x9C8B6A, r.sayi(0.08, 0.2)))
            c.setLineWidth(r.sayi(0.3, 0.6))
            let p = CGPoint(x: r.sayi(0, b.width), y: r.sayi(0, b.height))
            c.move(to: p)
            c.addLine(to: CGPoint(x: p.x + r.sayi(-6, 6), y: p.y + r.sayi(-3, 3)))
            c.strokePath()
        }
        let m = CGPoint(x: b.width / 2, y: b.height / 2)
        c.drawRadialGradient(gradyan([renk(0x8C6A2E, 0), renk(0x8C6A2E, 0.14)], [0.6, 1]),
                             startCenter: m, startRadius: 0, endCenter: m, endRadius: hypot(b.width, b.height) / 2, options: [])

        let anaRenk = g.kirmizi ? takvimKirmizisi : murekkepKoyu
        let h = b.height
        // Yerleşim üstten aşağı: başlık, çizgiler, küçük bilgi, büyük gün, hafta günü, özel gün, Hicrî, söz, güneş.
        basili("\(g.ayAdi) \(g.yil)", c, alan: CGRect(x: 6, y: h - 25, width: b.width - 12, height: 19),
               font: font("Copperplate-Bold", 14.5), renk: murekkepKoyu)
        c.setFillColor(renk(murekkepKoyu, 0.75))
        c.fill(CGRect(x: 10, y: h - 29, width: b.width - 20, height: 0.9))
        c.fill(CGRect(x: 10, y: h - 31.5, width: b.width - 20, height: 0.4))
        let kucuk = font("BodoniSvtyTwoITCTT-Book", 8)
        yaz("Yılın \(g.yilinGunu). günü", c, alan: CGRect(x: 11, y: h - 43, width: 80, height: 10), font: kucuk, renk: murekkepKoyu, alfa: 0.8, hizalama: .left)
        yaz("Kalan \(g.kalanGun) gün", c, alan: CGRect(x: b.width - 91, y: h - 43, width: 80, height: 10), font: kucuk, renk: murekkepKoyu, alfa: 0.8, hizalama: .right)
        // Büyük gün numarası
        basili("\(g.gun)", c, alan: CGRect(x: 0, y: 94, width: b.width, height: 80), font: font("BodoniSvtyTwoITCTT-Bold", 76), renk: anaRenk)
        // Hafta günü
        basili(g.haftaGunu, c, alan: CGRect(x: 6, y: 78, width: b.width - 12, height: 17), font: font("BodoniSvtyTwoITCTT-Bold", 13.5), renk: anaRenk)
        var y: CGFloat = 78
        if let ozel = g.ozelGun {
            y -= 11
            yaz(ozel, c, alan: CGRect(x: 8, y: y, width: b.width - 16, height: 11),
                font: sigan(ozel, fontAdi: "BodoniSvtyTwoITCTT-BookIta", alan: CGSize(width: b.width - 16, height: 11), enBuyuk: 9, enKucuk: 6.5, hizalama: .center),
                renk: g.kirmizi ? takvimKirmizisi : murekkepKoyu, alfa: 0.9, hizalama: .center, dikeyOrtala: true)
        }
        y -= 10
        yaz(g.hicri, c, alan: CGRect(x: 8, y: y, width: b.width - 16, height: 10), font: font("BodoniSvtyTwoITCTT-Book", 7.5), renk: murekkepKoyu,
            alfa: 0.75, hizalama: .center, dikeyOrtala: true)
        // Günün sözü
        let cizgi = min(y - 3, 55)
        c.setFillColor(renk(murekkepKoyu, 0.6))
        c.fill(CGRect(x: 30, y: cizgi, width: b.width - 60, height: 0.6))
        yaz("✦ GÜNÜN SÖZÜ ✦", c, alan: CGRect(x: 8, y: cizgi - 10, width: b.width - 16, height: 9), font: font("Copperplate", 6.5), renk: murekkepKoyu,
            alfa: 0.8, hizalama: .center, dikeyOrtala: true)
        let sozAlani = CGRect(x: 10, y: 14, width: b.width - 20, height: cizgi - 10 - 14 - 1)
        yaz(g.soz, c, alan: sozAlani,
            font: sigan(g.soz, fontAdi: "BodoniSvtyTwoITCTT-BookIta", alan: sozAlani.size, enBuyuk: 11, enKucuk: 7, hizalama: .center),
            renk: murekkepKoyu, alfa: 0.9, hizalama: .center, dikeyOrtala: true)
        // Güneş saatleri
        if let gunes = g.gunes {
            yaz("Güneş doğuşu \(gunes.dogus)  ·  batışı \(gunes.batis)  (\(g.sehir))", c, alan: CGRect(x: 6, y: 3, width: b.width - 12, height: 10),
                font: font("BodoniSvtyTwoITCTT-Book", 6.8), renk: murekkepKoyu, alfa: 0.7, hizalama: .center, dikeyOrtala: true)
        }
        return c.makeImage()!
    }

    /// Yaprak takvim: bordo mukavva arkalık, altın yaldızlı başlık, üstte asma deliği; altında yaprak destesi ve en üst yaprak.
    static func takvimKarti(_ g: TakvimGunu, olcek: CGFloat) -> Kart {
        let b = takvimBoyutu
        let c = baglam(b, olcek)
        let tum = CGRect(origin: .zero, size: b)
        let yol = CGPath(roundedRect: tum, cornerWidth: 6, cornerHeight: 6, transform: nil)
        c.saveGState()
        c.addPath(yol)
        c.clip()
        c.drawLinearGradient(gradyan([renk(0x8E2629), renk(0x6A1719)], [0, 1]), start: CGPoint(x: 0, y: b.height), end: CGPoint(x: b.width, y: 0), options: [])
        // Mukavva dokusu: ince çapraz çizgiler
        c.setStrokeColor(renk(0x000000, 0.06))
        c.setLineWidth(0.5)
        var x: CGFloat = -b.height
        while x < b.width {
            c.move(to: CGPoint(x: x, y: 0))
            c.addLine(to: CGPoint(x: x + b.height, y: b.height))
            x += 3
        }
        c.strokePath()
        greniUygula(c, tum, alfa: 0.12)
        c.restoreGState()
        // Altın yaldızlı çift çerçeve ve başlık
        let altin: UInt32 = 0xD4AF5A
        c.setStrokeColor(renk(altin, 0.9))
        c.setLineWidth(1.2)
        c.addPath(CGPath(roundedRect: tum.insetBy(dx: 5, dy: 5), cornerWidth: 4, cornerHeight: 4, transform: nil))
        c.strokePath()
        c.setLineWidth(0.5)
        c.addPath(CGPath(roundedRect: tum.insetBy(dx: 7.5, dy: 7.5), cornerWidth: 3, cornerHeight: 3, transform: nil))
        c.strokePath()
        yaz("✦  YAPRAK TAKVİM  ✦", c, alan: CGRect(x: 10, y: b.height - 54, width: b.width - 20, height: 16), font: font("Copperplate-Bold", 11.5),
            renk: altin, alfa: 0.95, hizalama: .center, dikeyOrtala: true)
        yaz("\(g.yil)", c, alan: CGRect(x: 10, y: b.height - 70, width: b.width - 20, height: 15), font: font("Copperplate-Bold", 12),
            renk: altin, alfa: 0.95, hizalama: .center, dikeyOrtala: true)
        // Asma deliği: yaldızlı kuşgözü
        let delik = CGPoint(x: b.width / 2, y: b.height - 16)
        c.setFillColor(renk(altin))
        c.fillEllipse(in: CGRect(x: delik.x - 6, y: delik.y - 6, width: 12, height: 12))
        c.setFillColor(renk(0x2A0D0E))
        c.fillEllipse(in: CGRect(x: delik.x - 3.2, y: delik.y - 3.2, width: 6.4, height: 6.4))

        // Yaprak destesi: alt ve sağ kenarlarda yaprakların kalınlığı görünür.
        let sayfa = takvimSayfaAlani
        c.saveGState()
        c.setShadow(offset: CGSize(width: 1, height: -2), blur: 3, color: renk(0x000000, 0.45))
        c.setFillColor(renk(0xE2D6B8))
        c.fill(sayfa.offsetBy(dx: 1.6, dy: -2.4))
        c.restoreGState()
        for k in stride(from: 5, through: 1, by: -1) {
            c.setFillColor(renk(karistir(0xEFE6CE, 0x000000, CGFloat(k) * 0.035)))
            c.fill(sayfa.offsetBy(dx: CGFloat(k) * 0.32, dy: -CGFloat(k) * 0.48))
        }
        c.draw(takvimSayfasi(g, olcek: olcek), in: sayfa)
        // Üstte yaprakların tutturulduğu siyah şerit ve önceki günlerden kalan yırtık kâğıt parçaları.
        let serit = CGRect(x: sayfa.minX - 1, y: sayfa.maxY - 1, width: sayfa.width + 2, height: 9)
        var r = MantarRastgele(tohum: UInt64(g.yilinGunu * 13 + 5))
        let parcalar = CGMutablePath()
        parcalar.move(to: CGPoint(x: serit.minX, y: serit.minY + 1))
        var px = serit.minX
        while px < serit.maxX {
            px += r.sayi(2, 7)
            parcalar.addLine(to: CGPoint(x: min(px, serit.maxX), y: serit.minY - r.sayi(0, 3.5)))
        }
        parcalar.addLine(to: CGPoint(x: serit.maxX, y: serit.minY + 1))
        parcalar.closeSubpath()
        c.addPath(parcalar)
        c.setFillColor(renk(0xF1E9D4))
        c.fillPath()
        c.saveGState()
        c.setShadow(offset: CGSize(width: 0, height: -1), blur: 1.5, color: renk(0x000000, 0.5))
        c.setFillColor(renk(0x1C1716))
        c.fill(serit)
        c.restoreGState()
        c.setFillColor(renk(0xFFFFFF, 0.12))
        c.fill(CGRect(x: serit.minX, y: serit.maxY - 1.5, width: serit.width, height: 1.5))
        return Kart(resim: c.makeImage()!, boyut: b, raptiye: delik)
    }
}
