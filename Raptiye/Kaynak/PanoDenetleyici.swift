import AppKit
import Combine
import Ortak
import QuickLookThumbnailing
import UniformTypeIdentifiers

/// Mantar panoyu yönetir: arka plan, kartlar, iğneleme, kaldırma ve kayıt.
@MainActor
final class PanoDenetleyici: NSObject {
    let ayarlar: RaptiyeAyarlari
    let depo: PanoDeposu
    let yakalayici = SurukleYakalayici()
    private let arkaPlan: MantarArkaPlan
    private(set) var kartlar: [Kart] = []
    private(set) var acik = false
    /// Pano kapalıyken bir şey iğnelenmek istenirse panoyu açar (menüdeki durumu da günceller).
    var panoyuAc: (() -> Void)?
    /// Sağ tık menüsünün sonuna eklenen öğeler (Ayarlar…, panoyu kapat).
    var sonMenuOgeleri: (() -> [NSMenuItem])?

    let sesler = RaptiyeSesleri()
    private(set) var kutu: MalzemeKutusu?
    private(set) var ipler: IpKatmani!
    /// İpi olan kartlar (raptiyeleri oynayınca ipleri güncellenir).
    private var ipliKartlar = Set<UUID>()
    /// ⌥ ile raptiyeden çekilen ipin kaynağı.
    private var cekilenIp: UUID?
    /// Elde tutulan ip (kutudan bir raptiyeye ip bırakınca ya da menüden): bir sonraki tıklanan raptiyeye bağlanır.
    private var eldekiIp: (kaynak: UUID, izleyiciler: [Any])?
    private var sonIpRengi = 0
    /// Çekim için takvim bir gün ileri alınabilir (pano yeniden açılınca sıfırlanır).
    private var takvimKaydirma = 0
    private var takvimSaati: Timer?
    private var gunGozlemcileri: [NSObjectProtocol] = []

    /// Yaprak takvimde gösterilecek gün.
    var takvimTarihi: Date { Calendar.current.date(byAdding: .day, value: takvimKaydirma, to: Date()) ?? Date() }
    private var resimler: [String: CGImage] = [:]
    private var cikartmalar: [String: CGImage] = [:]
    private var golgeler: [String: CGImage] = [:]
    private var raptiyeler: [String: CGImage] = [:]
    private var miknatislar: [String: (resim: CGImage, golge: CGImage, boyut: CGSize)] = [:]
    private var ikonlar: [String: CGImage] = [:]
    private var abonelikler = Set<AnyCancellable>()
    private var ekranGozlemcisi: NSObjectProtocol?
    private var sonNotRengi = -1
    private let sozKuyrugu: OperationQueue = {
        let k = OperationQueue()
        k.qualityOfService = .userInitiated
        return k
    }()

    init(ayarlar: RaptiyeAyarlari, depo: PanoDeposu) {
        self.ayarlar = ayarlar
        self.depo = depo
        arkaPlan = MantarArkaPlan(ayarlar: ayarlar)
        super.init()
        yakalayici.ayarlar = ayarlar
        yakalayici.birakildi = { [weak self] pano, nokta, cep in self?.iceriAl(pano, nokta: nokta, cep: cep) ?? false }
        yakalayici.ciftTik = { [weak self] nokta in self?.yeniNot(nokta: nokta) }
        yakalayici.raptiyeResmi = { [weak self] in
            let olcek = NSScreen.screens.map(\.backingScaleFactor).max() ?? 2
            return (self?.raptiyeResmi(0, olcek: olcek) ?? MantarCizici.raptiye(renkNo: 0, olcek: olcek), olcek)
        }
        Publishers.Merge4(ayarlar.$ton.dropFirst().map { _ in () }, ayarlar.$cerceve.dropFirst().map { _ in () },
                          ayarlar.$tur.dropFirst().map { _ in () }, ayarlar.$doku.dropFirst().map { _ in () })
            .debounce(for: .milliseconds(100), scheduler: RunLoop.main)
            .sink { [weak self] in self?.arkaPlan.yenidenCiz() }
            .store(in: &abonelikler)
        // Mantar pano ↔ buzdolabı: raptiyeler mıknatısa (ya da tersi) döner.
        ayarlar.$tur.dropFirst()
            .debounce(for: .milliseconds(100), scheduler: RunLoop.main)
            .sink { [weak self] _ in
                guard let self else { return }
                self.raptiyeler.removeAll()
                self.golgeler.removeAll()
                self.kartlar.forEach { $0.icerigiYenile() }
                self.yakalayici.yenile()
                self.kutu?.yenidenCiz()
            }
            .store(in: &abonelikler)
        ayarlar.$malzemeKutusu.dropFirst()
            .sink { [weak self] goster in
                guard let self, self.acik else { return }
                DispatchQueue.main.async { goster ? self.kutuyuGoster(animasyonlu: true) : self.kutu?.gizle() }
            }
            .store(in: &abonelikler)
        ekranGozlemcisi = NotificationCenter.default.addObserver(
            forName: NSApplication.didChangeScreenParametersNotification, object: nil, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated {
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { self?.kartlariEkranaSigdir() }
            }
        }
        ipler = IpKatmani(pano: self)
        // Gece yarısı, bilgisayar uyanınca ve gün değişince takvim yaprakları koparılır.
        gunGozlemcileri.append(NotificationCenter.default.addObserver(forName: .NSCalendarDayChanged, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.takvimleriGuncelle(animasyonlu: true) }
        })
        gunGozlemcileri.append(NSWorkspace.shared.notificationCenter.addObserver(forName: NSWorkspace.didWakeNotification, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated {
                DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { self?.takvimleriGuncelle(animasyonlu: true) }
            }
        })
        ayarlar.$takvimSehri.dropFirst()
            .sink { [weak self] _ in
                DispatchQueue.main.async { self?.kartlar.filter { $0.oge.tur == .takvim }.forEach { $0.icerigiYenile() } }
            }
            .store(in: &abonelikler)
        kartlar = depo.ogeler.map { Kart(oge: $0, pano: self) }
        ipliKartlariGuncelle()
    }

    var kartSayisi: Int { kartlar.count }

    // MARK: - Aç / kapat

    func goster(animasyonlu: Bool, nokta: CGPoint?) {
        guard !acik else { return }
        acik = true
        kartlariEkranaSigdir()
        yakalayici.etkin = true
        let animasyon = animasyonlu && ayarlar.donusum
        arkaPlan.goster(animasyonlu: animasyon, nokta: nokta) { [weak self] in
            guard let self, self.acik else { return }
            let aralik = self.kartlar.isEmpty ? 0 : min(0.06, 0.9 / Double(self.kartlar.count))
            for (i, kart) in self.kartlar.enumerated() {
                kart.belir(gecikme: animasyon ? Double(i) * aralik : 0, animasyonlu: animasyon)
            }
            if self.ayarlar.malzemeKutusu { self.kutuyuGoster(animasyonlu: animasyon) }
            self.ipler.goster()
            self.takvimKaydirma = 0
            self.takvimleriGuncelle(animasyonlu: false)
            // Takvim panoda hep dursun: ilk açılışta bir tane kendiliğinden asılır.
            if !UserDefaults.standard.bool(forKey: "takvimEklendi") {
                UserDefaults.standard.set(true, forKey: "takvimEklendi")
                if !self.kartlar.contains(where: { $0.oge.tur == .takvim }) {
                    DispatchQueue.main.asyncAfter(deadline: .now() + 0.4) { self.takvimEkle(nokta: nil) }
                }
            }
        }
    }

    private func kutuyuGoster(animasyonlu: Bool) {
        if kutu == nil { kutu = MalzemeKutusu(pano: self) }
        kutu?.goster(animasyonlu: animasyonlu)
    }

    func gizle(animasyonlu: Bool, nokta: CGPoint?) {
        guard acik else { return }
        acik = false
        yakalayici.etkin = false
        ipiBirak()
        ipler.gizle()
        kutu?.gizle()
        kartlar.forEach { $0.kaybol(animasyonlu: animasyonlu) }
        arkaPlan.gizle(animasyonlu: animasyonlu && ayarlar.donusum, nokta: nokta)
    }

    func duzenlemeyiBitir() {
        kartlar.filter(\.duzenleniyor).forEach { $0.duzenlemeyiBitir() }
    }

    // MARK: - Kartlar

    @discardableResult
    func ekle(_ yeni: PanoOgesi, sesli: Bool = true) -> Kart {
        var oge = yeni
        oge.raptiye = ekrandaTut(oge.raptiye)
        depo.ekle(oge)
        let kart = Kart(oge: oge, pano: self)
        kartlar.append(kart)
        if acik { kart.belir(gecikme: 0, animasyonlu: true, sesli: sesli) }
        return kart
    }

    func kaldir(_ kart: Kart, animasyonlu: Bool, sesli: Bool = true) {
        guard let i = kartlar.firstIndex(where: { $0 === kart }) else { return }
        kartlar.remove(at: i)
        let kopanlar = depo.baglantilar.filter { $0.a == kart.oge.id || $0.b == kart.oge.id }
        depo.kaldir(kart.oge.id)
        kopanlar.forEach { ipler.kaldir($0.id) }
        ipliKartlariGuncelle()
        if animasyonlu && acik && kart.panel.isVisible {
            if sesli {
                let raptiyeli = kart.oge.tur == .raptiye || kart.oge.tutucu != .yok
                sesCal(!raptiyeli ? .kalkma : (ayarlar.tur == .buzdolabi ? .miknatisCekme : .sokme))
            }
            kart.sok { kart.kapat() }
        } else {
            kart.kapat()
        }
    }

    func hepsiniKaldir(sadeceOrnekler: Bool) {
        let hedefler = kartlar.filter { !sadeceOrnekler || $0.oge.ornek }
        for (i, kart) in hedefler.enumerated() {
            DispatchQueue.main.asyncAfter(deadline: .now() + Double(i) * 0.04) { [weak self] in
                self?.kaldir(kart, animasyonlu: true, sesli: i % 3 == 0)
            }
        }
    }

    func kaydet(_ oge: PanoOgesi) { depo.guncelle(oge) }

    func onaGetir(_ kart: Kart) {
        if let i = kartlar.firstIndex(where: { $0 === kart }), i != kartlar.count - 1 {
            kartlar.append(kartlar.remove(at: i))
            depo.enUste(kart.oge.id)
        }
        kart.panel.orderFront(nil)
    }

    private func kart(_ id: UUID) -> Kart? { kartlar.first { $0.oge.id == id } }

    /// Raptiye bağlı ekranlardan birinin üstünde kalsın; değilse en yakın ekranın içine alınır.
    func ekrandaTut(_ p: CGPoint) -> CGPoint {
        if NSScreen.screens.contains(where: { $0.frame.insetBy(dx: 4, dy: 4).contains(p) }) { return p }
        guard let ekran = NSScreen.screens.min(by: { uzaklik(p, $0.frame) < uzaklik(p, $1.frame) }) else { return p }
        let alan = ekran.visibleFrame.insetBy(dx: 60, dy: 40)
        return CGPoint(x: min(max(p.x, alan.minX), alan.maxX), y: min(max(p.y, alan.minY + 160), alan.maxY))
    }

    private func uzaklik(_ p: CGPoint, _ r: CGRect) -> CGFloat {
        hypot(max(r.minX - p.x, 0, p.x - r.maxX), max(r.minY - p.y, 0, p.y - r.maxY))
    }

    /// Bağlı olmayan bir ekranda kalan kartlar (ör. dış monitör çıkarılınca ya da Raptiye monitörsüz açılınca)
    /// kalan ekranda, başka kartların üstüne binmeyen boş yerlere taşınır.
    private func kartlariEkranaSigdir() {
        ipler.ekranlarDegisti()
        let disarida = kartlar.filter { k in
            !NSScreen.screens.contains(where: { $0.frame.insetBy(dx: 4, dy: 4).contains(k.raptiyeKonumu) })
        }
        guard !disarida.isEmpty, let ekran = NSScreen.main ?? NSScreen.screens.first else { return }
        let alan = ekran.visibleFrame.insetBy(dx: 12, dy: 12)
        for kart in disarida {
            let p = bosYer(yakin: ekrandaTut(kart.raptiyeKonumu), boyut: kart.kutu.size, alan: alan)
            kart.tasi(p)
            kaydet(kart.oge)
        }
    }

    /// `hedef`e en yakın, başka kartlarla çakışmayan raptiye yeri.
    func bosYer(yakin hedef: CGPoint, boyut: CGSize, alan: CGRect) -> CGPoint {
        func kutu(_ p: CGPoint) -> CGRect {
            CGRect(x: p.x - boyut.width / 2, y: p.y - boyut.height + 14, width: boyut.width, height: boyut.height)
        }
        let digerleri = kartlar.map { $0.kutu.insetBy(dx: -10, dy: -10) }
        var adaylar: [CGPoint] = []
        let adim: CGFloat = 26
        for i in -32...32 {
            for j in -32...32 {
                adaylar.append(CGPoint(x: hedef.x + CGFloat(i) * adim, y: hedef.y + CGFloat(j) * adim))
            }
        }
        adaylar.sort { hypot($0.x - hedef.x, $0.y - hedef.y) < hypot($1.x - hedef.x, $1.y - hedef.y) }
        for p in adaylar where alan.contains(kutu(p)) && !digerleri.contains(where: { $0.intersects(kutu(p)) }) {
            return p
        }
        return ekrandaTut(hedef)
    }

    private static func tahminiBoyut(_ tur: PanoOgesi.Tur) -> CGSize {
        switch tur {
        case .not: MantarCizici.notBoyutu
        case .foto: CGSize(width: 198, height: 220)
        case .dosya: CGSize(width: 172, height: 156)
        case .baglanti: CGSize(width: 204, height: 126)
        case .raptiye: CGSize(width: 24, height: 24)
        case .takvim: MantarCizici.takvimBoyutu
        }
    }

    private static func rastgeleAci() -> Double { Double.random(in: -0.075...0.075) }

    private func siradakiRaptiyeRengi() -> Int {
        // Beyaz (sonuncu) dışındaki renklerden, son kullanılanı tekrarlamadan.
        let son = kartlar.last?.oge.raptiyeRengi ?? -1
        var r = Int.random(in: 0..<(MantarCizici.raptiyeRenkleri.count - 1))
        if r == son { r = (r + 1) % (MantarCizici.raptiyeRenkleri.count - 1) }
        return r
    }

    // MARK: - Not

    /// Yeni not açar ve yazmaya başlatır. `malzeme`: kutudan gelen boy (küçük, kare, çizgili).
    func yeniNot(nokta: CGPoint?, malzeme: Malzeme = .not) {
        guard acik else {
            panoyuAc?()
            DispatchQueue.main.asyncAfter(deadline: .now() + (ayarlar.donusum ? 1.2 : 0.4)) { [weak self] in
                guard let self, self.acik else { return }
                self.yeniNot(nokta: nokta, malzeme: malzeme)
            }
            return
        }
        kartlar.filter(\.duzenleniyor).forEach { $0.duzenlemeyiBitir() }
        var oge = PanoOgesi(tur: .not, x: 0, y: 0)
        switch malzeme {
        case .kucukNot: oge.olcek = 0.72
        case .cizgili: oge.cizgili = true
        default: break
        }
        let boyut = tabanBoyutu(oge)
        if let nokta {
            oge.raptiye = nokta
        } else {
            let ekran = NSScreen.screens.first(where: { $0.frame.contains(NSEvent.mouseLocation) }) ?? NSScreen.main ?? NSScreen.screens[0]
            let v = ekran.visibleFrame
            oge.raptiye = bosYer(yakin: CGPoint(x: v.midX, y: v.midY + 140),
                                 boyut: CGSize(width: boyut.width * CGFloat(oge.olcek), height: boyut.height * CGFloat(oge.olcek)),
                                 alan: v.insetBy(dx: 20, dy: 20))
        }
        sonNotRengi = (sonNotRengi + 1) % (MantarCizici.notRenkleri.count - 1)
        oge.notRengi = malzeme == .kucukNot ? 0 : sonNotRengi
        oge.aci = oge.cizgili ? Self.rastgeleAci() * 0.5 : Self.rastgeleAci()
        oge.raptiyeRengi = siradakiRaptiyeRengi()
        let kart = ekle(oge)
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.35) { [weak kart] in kart?.duzenlemeyeBasla() }
    }

    // MARK: - Bırakılanlar

    /// Sürükleyip bırakılan şeyleri iğneler. `cep` ise sağ alt köşedeki cebe bırakılmıştır:
    /// kartlar o köşenin yakınında boş bir yere konur.
    @discardableResult
    func iceriAl(_ pano: NSPasteboard, nokta: CGPoint, cep: Bool) -> Bool {
        guard acik else { return false }
        // Malzeme kutusundan sürüklenen (raptiye, not, polaroid...).
        if let malzeme = pano.string(forType: Malzeme.suruklemeTuru).flatMap(Malzeme.init(rawValue:)) {
            return malzemeBirak(malzeme, nokta: nokta)
        }
        let ekran = NSScreen.screens.first(where: { $0.frame.contains(nokta) }) ?? NSScreen.main ?? NSScreen.screens[0]
        let cepHedefi = CGPoint(x: ekran.visibleFrame.maxX - 300, y: ekran.visibleFrame.minY + 340)
        var sayac = 0
        func yer(_ tur: PanoOgesi.Tur) -> CGPoint {
            defer { sayac += 1 }
            if cep {
                return bosYer(yakin: cepHedefi, boyut: Self.tahminiBoyut(tur), alan: ekran.visibleFrame.insetBy(dx: 16, dy: 16))
            }
            return CGPoint(x: nokta.x + CGFloat(sayac) * 30, y: nokta.y - CGFloat(sayac) * 24)
        }

        // 1. Dosyalar (Finder, ekran görüntüsü küçük resmi...).
        if let urller = pano.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL], !urller.isEmpty {
            for url in urller.prefix(12) {
                let tur: PanoOgesi.Tur = Self.resimMi(url) ? .foto : .dosya
                ekle(dosyadan(url, yer: yer(tur)), sesli: sayac == 1)
            }
            return true
        }

        // 2. Dosya sözleri (Fotoğraflar uygulaması, bazı tarayıcılardaki resimler).
        if let sozler = pano.readObjects(forClasses: [NSFilePromiseReceiver.self], options: nil) as? [NSFilePromiseReceiver], !sozler.isEmpty {
            for soz in sozler.prefix(12) {
                let hedef = depo.gelenKlasoru.appendingPathComponent(UUID().uuidString, isDirectory: true)
                try? FileManager.default.createDirectory(at: hedef, withIntermediateDirectories: true)
                let konum = yer(.foto)
                soz.receivePromisedFiles(atDestination: hedef, options: [:], operationQueue: sozKuyrugu) { [weak self] url, hata in
                    DispatchQueue.main.async {
                        MainActor.assumeIsolated {
                            guard let self else { return }
                            if hata == nil {
                                self.ekle(self.dosyadan(url, yer: konum))
                            } else {
                                try? FileManager.default.removeItem(at: hedef)
                            }
                        }
                    }
                }
            }
            return true
        }

        // 3. Resim verisi (tarayıcıdan sürüklenen resim).
        if let resim = NSImage(pasteboard: pano), let cg = resim.cgImage(forProposedRect: nil, context: nil, hints: nil) {
            var oge = PanoOgesi(tur: .foto, x: 0, y: 0)
            oge.raptiye = yer(.foto)
            resmiYerlestir(Self.kucult(cg, enFazla: 2400), &oge)
            oge.aci = Self.rastgeleAci()
            oge.raptiyeRengi = siradakiRaptiyeRengi()
            if let adres = (pano.readObjects(forClasses: [NSURL.self]) as? [URL])?.first, adres.scheme?.hasPrefix("http") == true {
                oge.adres = adres.absoluteString
            }
            ekle(oge)
            return true
        }

        // 4. Bağlantı.
        if let adres = (pano.readObjects(forClasses: [NSURL.self]) as? [URL])?.first, ["http", "https"].contains(adres.scheme?.lowercased() ?? "") {
            let baslik = pano.string(forType: NSPasteboard.PasteboardType("public.url-name"))?.trimmingCharacters(in: .whitespacesAndNewlines)
            ekle(baglanti(adres, baslik: baslik, yer: yer(.baglanti)))
            return true
        }

        // 5. Yazı: bağlantıya benziyorsa bağlantı, değilse not.
        if let yazi = pano.string(forType: .string)?.trimmingCharacters(in: .whitespacesAndNewlines), !yazi.isEmpty {
            if !yazi.contains(" "), !yazi.contains("\n"), let adres = URL(string: yazi), ["http", "https"].contains(adres.scheme?.lowercased() ?? "") {
                ekle(baglanti(adres, baslik: nil, yer: yer(.baglanti)))
                return true
            }
            var oge = PanoOgesi(tur: .not, x: 0, y: 0)
            oge.raptiye = yer(.not)
            oge.metin = String(yazi.prefix(400))
            oge.notRengi = MantarCizici.notRenkleri.count - 1
            oge.aci = Self.rastgeleAci()
            oge.raptiyeRengi = siradakiRaptiyeRengi()
            ekle(oge)
            return true
        }
        return false
    }

    private func baglanti(_ adres: URL, baslik: String?, yer: CGPoint) -> PanoOgesi {
        var oge = PanoOgesi(tur: .baglanti, x: yer.x, y: yer.y)
        oge.adres = adres.absoluteString
        let alanAdi = Self.alanAdi(adres.absoluteString)
        oge.metin = (baslik?.isEmpty == false ? baslik! : alanAdi)
        oge.aci = Self.rastgeleAci()
        oge.raptiyeRengi = siradakiRaptiyeRengi()
        return oge
    }

    static func alanAdi(_ adres: String?) -> String {
        guard let adres, let host = URL(string: adres)?.host else { return adres ?? "" }
        return host.hasPrefix("www.") ? String(host.dropFirst(4)) : host
    }

    static func resimMi(_ url: URL) -> Bool {
        guard let tur = (try? url.resourceValues(forKeys: [.contentTypeKey]))?.contentType ?? UTType(filenameExtension: url.pathExtension) else { return false }
        return tur.conforms(to: .image)
    }

    /// Fotoğraf makinesinin verdiği adlar (IMG_1234) başlık olarak yazılmaz.
    private static func baslikIcin(_ ad: String) -> String {
        let govde = (ad as NSString).deletingPathExtension
        if govde.range(of: #"^(IMG|DSC|DSCN|DSCF|PXL|MVIMG|GOPR|P)[_-]?\d+"#, options: [.regularExpression, .caseInsensitive]) != nil { return "" }
        return govde
    }

    /// Dosya kartı ya da fotoğraf kartı. Dosyanın kendisine dokunulmaz; yeri ve yer imi saklanır.
    private func dosyadan(_ url: URL, yer: CGPoint) -> PanoOgesi {
        var oge = PanoOgesi(tur: .dosya, x: yer.x, y: yer.y)
        oge.dosyaYolu = url.path
        oge.yerImi = try? url.bookmarkData(options: [], includingResourceValuesForKeys: nil, relativeTo: nil)
        oge.metin = FileManager.default.displayName(atPath: url.path)
        oge.aci = Self.rastgeleAci()
        oge.raptiyeRengi = siradakiRaptiyeRengi()
        if Self.resimMi(url), let kucuk = PanoDeposu.kucukResim(url, enFazla: 2400) {
            oge.tur = .foto
            oge.metin = Self.baslikIcin(url.lastPathComponent)
            resmiYerlestir(kucuk, &oge)
        } else {
            onizlemeIste(url, id: oge.id)
        }
        return oge
    }

    /// Resmi Raptiye'nin klasörüne kaydeder. Arka planı şeffafsa (PNG çıkartma, kesik nesne) polaroid olmaz:
    /// çıkartma olarak, raptiyesiz yapışır (sağ tıkla nesne yapılıp asılabilir).
    private func resmiYerlestir(_ resim: CGImage, _ oge: inout PanoOgesi) {
        if MantarCizici.seffafMi(resim) {
            oge.resim = depo.resimYaz(resim, jpeg: false)
            oge.stil = .cikartma
            oge.tutucu = .yok
            oge.metin = ""
        } else {
            oge.resim = depo.resimYaz(resim, jpeg: true)
        }
    }

    /// Dosyanın Quick Look önizlemesini arka planda üretir; gelince kart yeniden çizilir.
    private func onizlemeIste(_ url: URL, id: UUID) {
        let istek = QLThumbnailGenerator.Request(fileAt: url, size: CGSize(width: 200, height: 144), scale: 2, representationTypes: .thumbnail)
        QLThumbnailGenerator.shared.generateBestRepresentation(for: istek) { [weak self] temsil, _ in
            guard let cg = temsil?.cgImage else { return }
            DispatchQueue.main.async {
                MainActor.assumeIsolated {
                    guard let self, let kart = self.kart(id), let ad = self.depo.resimYaz(cg, jpeg: false) else { return }
                    kart.degistir { $0.resim = ad }
                    kart.icerigiYenile()
                }
            }
        }
    }

    private static func kucult(_ resim: CGImage, enFazla: Int) -> CGImage {
        let uzun = max(resim.width, resim.height)
        guard uzun > enFazla else { return resim }
        let oran = CGFloat(enFazla) / CGFloat(uzun)
        let w = Int(CGFloat(resim.width) * oran), h = Int(CGFloat(resim.height) * oran)
        guard let c = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: 0,
                                space: MantarCizici.renkUzayi, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return resim }
        c.interpolationQuality = .high
        c.draw(resim, in: CGRect(x: 0, y: 0, width: w, height: h))
        return c.makeImage() ?? resim
    }

    // MARK: - Çizim

    private func resim(_ ad: String) -> CGImage? {
        if let r = resimler[ad] { return r }
        guard let r = depo.resimOku(ad) else { return nil }
        resimler[ad] = r
        return r
    }

    private func ikon(_ oge: PanoOgesi) -> CGImage? {
        let yol = oge.dosyaYolu ?? ""
        if let r = ikonlar[yol] { return r }
        let resim = FileManager.default.fileExists(atPath: yol)
            ? NSWorkspace.shared.icon(forFile: yol)
            : NSWorkspace.shared.icon(for: UTType(filenameExtension: (yol as NSString).pathExtension) ?? .data)
        var kutu = CGRect(x: 0, y: 0, width: 256, height: 256)
        let cg = resim.cgImage(forProposedRect: &kutu, context: nil, hints: nil)
        ikonlar[yol] = cg
        return cg
    }

    /// Kağıdın ya da fotoğraf alanının büyütmeden önceki boyu.
    func tabanBoyutu(_ oge: PanoOgesi) -> CGSize {
        if let ozel = oge.ozelBoyut { return ozel }
        switch oge.tur {
        case .not: return oge.cizgili ? MantarCizici.cizgiliBoyutu : MantarCizici.notBoyutu
        case .foto: return MantarCizici.varsayilanFotoKutusu(oge.resim.flatMap(resim(_:)), stil: oge.stil ?? .polaroid)
        default: return Self.tahminiBoyut(oge.tur)
        }
    }

    /// Raptiyenin boyu: tek başına raptiyede kendi büyütmesi, kartlarda kartın boyuyla hafifçe büyür.
    func raptiyeTabani(_ oge: PanoOgesi) -> CGFloat {
        if let r = oge.raptiyeOlcek { return CGFloat(r) }
        if oge.tur == .raptiye { return CGFloat(oge.olcek) }
        return min(max(0.72 + 0.28 * CGFloat(oge.olcek), 0.8), 1.7)
    }

    /// Kartı tutan şeyin resmi (gölgesiz), gölgesi, boyu ve başının yarıçapı.
    /// Buzdolabında kartı tutan mıknatısın tasarımı: kartta seçildiyse o, yoksa karta göre (her kartta başka bir hediyelik).
    func miknatisTuru(_ oge: PanoOgesi) -> MiknatisTuru {
        if let ad = oge.miknatis, let tur = MiknatisTuru(rawValue: ad) { return tur }
        let hediyelikler = MiknatisTuru.allCases.filter { $0 != .duz }
        return hediyelikler[Int(oge.id.uuid.3) % hediyelikler.count]
    }

    func tutucuResmi(_ oge: PanoOgesi, olcek: CGFloat) -> (resim: CGImage, golge: CGImage, boyut: CGSize, yaricap: CGFloat) {
        let buzdolabi = ayarlar.tur == .buzdolabi
        if buzdolabi {
            let tur = miknatisTuru(oge)
            // Yuvarlak mıknatısın rengi seçilir; renkli harfin harfi ve rengi karta göre.
            let renkNo = tur == .duz ? oge.raptiyeRengi : (tur == .harf ? Int(oge.id.uuid.4) : 0)
            let anahtar = "\(tur.rawValue)#\(renkNo)@\(olcek)"
            let m: (resim: CGImage, golge: CGImage, boyut: CGSize)
            if let hazir = miknatislar[anahtar] {
                m = hazir
            } else {
                m = MantarCizici.miknatisCiz(tur, renkNo: renkNo, olcek: olcek)
                miknatislar[anahtar] = m
            }
            let govde = tur.govdeBoyutu
            return (m.resim, m.golge, m.boyut, min(govde.width, govde.height) / 2)
        }
        let anahtar = "\(buzdolabi ? "m" : "r")\(oge.raptiyeRengi)@\(olcek)-golgesiz"
        let resim: CGImage
        if let r = raptiyeler[anahtar] {
            resim = r
        } else {
            resim = buzdolabi ? MantarCizici.miknatis(renkNo: oge.raptiyeRengi, olcek: olcek, golgeli: false)
                : MantarCizici.raptiye(renkNo: oge.raptiyeRengi, olcek: olcek, golgeli: false)
            raptiyeler[anahtar] = resim
        }
        return (resim, tutucuGolgesi(olcek: olcek), MantarCizici.raptiyeBoyutu, buzdolabi ? 12.5 : 9)
    }

    func tutucuGolgesi(olcek: CGFloat) -> CGImage {
        let buzdolabi = ayarlar.tur == .buzdolabi
        let anahtar = "\(buzdolabi)@\(olcek)"
        if let g = golgeler[anahtar] { return g }
        let g = MantarCizici.tutucuGolgesi(olcek: olcek, buzdolabi: buzdolabi)
        golgeler[anahtar] = g
        return g
    }

    /// Çıkartma kenarı eklenmiş resim (kenarı zaten beyazsa olduğu gibi).
    private func cikartma(_ ad: String) -> CGImage? {
        if let r = cikartmalar[ad] { return r }
        guard let ham = resim(ad) else { return nil }
        let r = MantarCizici.kenariAcikMi(ham) ? ham : MantarCizici.cikartmaKenari(ham)
        cikartmalar[ad] = r
        return r
    }

    /// Kartın resmi: içerik, tutturma (ip, kıskaç), büyütme. Büyütülen kart o çözünürlükte yeniden çizilir, bulanıklaşmaz.
    func kartResmi(_ oge: PanoOgesi, metinsiz: Bool, canliMetin: String? = nil, ekranOlcek: CGFloat) -> MantarCizici.Kart {
        if oge.tur == .raptiye { return MantarCizici.tekRaptiye() }
        let s = CGFloat(max(0.2, oge.olcek))
        let olcek = ekranOlcek * s
        var k: MantarCizici.Kart
        switch oge.tur {
        case .not:
            // Düzenlenirken kağıt yazısız çizilir ama yazılan metne göre uzar.
            k = MantarCizici.notKarti(metin: metinsiz ? nil : oge.metin, renkNo: oge.notRengi, olcek: olcek,
                                      boyut: tabanBoyutu(oge), cizgili: oge.cizgili, liste: metinsiz ? nil : oge.liste,
                                      olcuMetni: metinsiz ? (canliMetin ?? oge.metin) : nil)
        case .foto:
            let stil = oge.stil ?? .polaroid
            let foto = stil == .cikartma ? oge.resim.flatMap(cikartma(_:)) : oge.resim.flatMap(resim(_:))
            // Başlık düzenlenirken yazısız (boşluk: yaka kartında "Misafir" de yazılmasın).
            k = MantarCizici.fotoKarti(foto, baslik: metinsiz ? " " : oge.metin, stil: stil, kutu: oge.ozelBoyut, olcek: olcek, renkNo: oge.raptiyeRengi)
        case .dosya:
            k = MantarCizici.dosyaKarti(onizleme: oge.resim.flatMap(resim(_:)) ?? ikon(oge), ad: oge.metin, olcek: olcek)
        case .baglanti:
            // Başlık zaten alan adıysa alt satırda adresin devamı görünsün (apple.com / apple.com/tr).
            let alanAdi = Self.alanAdi(oge.adres)
            var altSatir = alanAdi
            if oge.metin == alanAdi, let adres = oge.adres.flatMap(URL.init(string:)), adres.path.count > 1 {
                altSatir = alanAdi + (adres.path.hasSuffix("/") ? String(adres.path.dropLast()) : adres.path)
            }
            k = MantarCizici.baglantiKarti(baslik: oge.metin, alanAdi: altSatir, olcek: olcek)
        case .raptiye:
            k = MantarCizici.tekRaptiye()
        case .takvim:
            k = MantarCizici.takvimKarti(TakvimGunu(takvimTarihi, sehir: ayarlar.takvimSehri), olcek: olcek)
        }
        k = MantarCizici.tuttur(k, tutucu: oge.tutucu, olcek: olcek)
        return k.olceklendi(s)
    }

    /// Kartı tutan şey: mantar panoda raptiye, buzdolabında mıknatıs.
    func raptiyeResmi(_ no: Int, olcek: CGFloat) -> CGImage {
        let buzdolabi = ayarlar.tur == .buzdolabi
        let anahtar = "\(buzdolabi ? "m" : "r")\(no)@\(olcek)"
        if let r = raptiyeler[anahtar] { return r }
        let r = buzdolabi ? MantarCizici.miknatis(renkNo: no, olcek: olcek) : MantarCizici.raptiye(renkNo: no, olcek: olcek)
        raptiyeler[anahtar] = r
        return r
    }

    func sesCal(_ ses: RaptiyeSesleri.Tur) {
        guard ayarlar.ses else { return }
        sesler.cal(ses)
    }

    // MARK: - Açma ve sağ tık

    private func dosyaURL(_ oge: PanoOgesi) -> URL? {
        if let yol = oge.dosyaYolu, FileManager.default.fileExists(atPath: yol) { return URL(fileURLWithPath: yol) }
        guard let yerImi = oge.yerImi else { return nil }
        var eski = false
        guard let url = try? URL(resolvingBookmarkData: yerImi, options: [.withoutUI], relativeTo: nil, bookmarkDataIsStale: &eski),
              FileManager.default.fileExists(atPath: url.path) else { return nil }
        // Dosya taşınmış: yeni yerini hatırla.
        if let kart = kart(oge.id) { kart.degistir { $0.dosyaYolu = url.path } }
        return url
    }

    func ciftTiklandi(_ kart: Kart) {
        let oge = kart.oge
        switch oge.tur {
        case .not:
            kart.duzenlemeyeBasla()
        case .baglanti:
            if let adres = oge.adres.flatMap(URL.init(string:)) { NSWorkspace.shared.open(adres) }
        case .foto, .dosya:
            if let url = dosyaURL(oge) {
                NSWorkspace.shared.open(url)
            } else if oge.tur == .foto, let ad = oge.resim {
                NSWorkspace.shared.open(depo.resimYolu(ad))
            } else {
                let yanit = Uyari.sor(
                    baslik: "Dosya bulunamadı",
                    mesaj: "“\(oge.metin)” silinmiş ya da bulunamayan bir yere taşınmış olabilir. Kartı panodan kaldırayım mı?",
                    dugmeler: ["Kartı Kaldır", "Kalsın"]
                )
                if yanit.secim == 0 { kaldir(kart, animasyonlu: true) }
            }
        case .raptiye:
            // Tek raptiyeye çift tık: sökülür.
            kaldir(kart, animasyonlu: true)
        case .takvim:
            NSWorkspace.shared.open(URL(fileURLWithPath: "/System/Applications/Calendar.app"))
        }
    }

    private func altMenu(_ baslik: String, _ ogeler: [NSMenuItem]) -> NSMenuItem {
        let oge = NSMenuItem(title: baslik, action: nil, keyEquivalent: "")
        let menu = NSMenu()
        ogeler.forEach(menu.addItem)
        oge.submenu = menu
        return oge
    }

    func sagTikMenusu(_ kart: Kart, olay: NSEvent) {
        if kart.duzenleniyor { return }
        onaGetir(kart)
        let oge = kart.oge
        let tutucuAdi = ayarlar.tur.tutucu
        let menu = NSMenu()
        menu.autoenablesItems = false
        switch oge.tur {
        case .not:
            menu.addItem(KapanisliMenuOgesi("Düzenle") { kart.duzenlemeyeBasla() })
            menu.addItem(altMenu("Kâğıt", [
                KapanisliMenuOgesi("Yapışkan Not", durum: oge.cizgili ? .off : .on) {
                    kart.degistir { $0.cizgili = false; $0.en = nil; $0.boy = nil }
                    kart.icerigiYenile()
                },
                KapanisliMenuOgesi("Çizgili Yaprak", durum: oge.cizgili ? .on : .off) {
                    kart.degistir { $0.cizgili = true; $0.en = nil; $0.boy = nil }
                    kart.icerigiYenile()
                },
            ]))
            menu.addItem(KapanisliMenuOgesi("Yapılacaklar Listesi", durum: oge.liste != nil ? .on : .off) {
                kart.degistir {
                    $0.liste = $0.liste == nil ? $0.metin.components(separatedBy: "\n").map { _ in 0 } : nil
                }
                kart.icerigiYenile()
            })
            if oge.liste?.contains(1) == true {
                menu.addItem(KapanisliMenuOgesi("Bitenleri Sil") {
                    kart.degistir { o in
                        guard let liste = o.liste else { return }
                        let satirlar = o.metin.components(separatedBy: "\n")
                        let kalanlar = satirlar.indices.filter { $0 >= liste.count || liste[$0] != 1 }
                        o.metin = kalanlar.map { satirlar[$0] }.joined(separator: "\n")
                        o.liste = kalanlar.map { $0 < liste.count ? liste[$0] : 0 }
                    }
                    kart.icerigiYenile()
                })
            }
            if !oge.cizgili {
                menu.addItem(altMenu("Kâğıt Rengi", MantarCizici.notRenkleri.enumerated().map { i, renk in
                    KapanisliMenuOgesi(renk.ad, durum: oge.notRengi == i ? .on : .off) {
                        kart.degistir { $0.notRengi = i }
                        kart.icerigiYenile()
                    }
                }))
            }
        case .baglanti:
            menu.addItem(KapanisliMenuOgesi("Bağlantıyı Aç") { [weak self] in self?.ciftTiklandi(kart) })
            menu.addItem(KapanisliMenuOgesi("Bağlantıyı Kopyala") {
                NSPasteboard.general.clearContents()
                NSPasteboard.general.setString(oge.adres ?? "", forType: .string)
            })
        case .foto, .dosya:
            menu.addItem(KapanisliMenuOgesi("Aç") { [weak self] in self?.ciftTiklandi(kart) })
            if let url = dosyaURL(oge), !url.path.hasPrefix(depo.klasor.path + "/") {
                menu.addItem(KapanisliMenuOgesi("Finder'da Göster") { NSWorkspace.shared.activateFileViewerSelecting([url]) })
            }
            if oge.tur == .foto, let adres = oge.adres {
                menu.addItem(KapanisliMenuOgesi("Geldiği Sayfayı Aç") {
                    if let u = URL(string: adres) { NSWorkspace.shared.open(u) }
                })
            }
            if oge.tur == .foto, [PanoOgesi.Stil.polaroid, .yakaKarti].contains(oge.stil ?? .polaroid) {
                menu.addItem(KapanisliMenuOgesi(oge.stil == .yakaKarti ? "İsmi Düzenle" : "Yazıyı Düzenle") { kart.duzenlemeyeBasla() })
            }
            if oge.tur == .foto {
                let simdiki = oge.stil ?? .polaroid
                menu.addItem(altMenu("Görünüm", PanoOgesi.Stil.allCases.map { stil in
                    KapanisliMenuOgesi(stil.ad, durum: simdiki == stil ? .on : .off) {
                        kart.degistir {
                            $0.stil = stil
                            $0.en = nil
                            $0.boy = nil
                            // Yaka kartı iple, çıkartma yapışık durur; nesne raptiyeye asılır.
                            if stil == .yakaKarti { $0.tutucu = .ip }
                            if stil == .cikartma { $0.tutucu = .yok }
                            if stil == .nesne, $0.tutucu == .yok { $0.tutucu = .raptiye }
                        }
                        kart.icerigiYenile()
                    }
                }))
            }
        case .raptiye:
            break
        case .takvim:
            menu.addItem(KapanisliMenuOgesi("Takvim Uygulamasını Aç") { [weak self] in self?.ciftTiklandi(kart) })
        }
        if oge.tur != .raptiye {
            menu.addItem(altMenu("Tutturma", [
                (PanoOgesi.Tutucu.raptiye, tutucuAdi), (.ip, "İple Asılı"), (.kiskac, "Kıskaçlı"), (.yok, "Yapışık (\(tutucuAdi.lowercased())sız)"),
            ].map { tutucu, ad in
                KapanisliMenuOgesi(ad, durum: oge.tutucu == tutucu ? .on : .off) { kart.tutucuyuDegistir(tutucu) }
            }))
        }
        let boylar: [(String, Double)] = oge.tur == .raptiye
            ? [("Küçük", 0.75), ("Normal", 1), ("Büyük", 1.4), ("Kocaman", 2)]
            : [("Küçük", 0.72), ("Normal", 1), ("Büyük", 1.4), ("Çok Büyük", 1.9)]
        var boyOgeleri: [NSMenuItem] = boylar.map { ad, deger in
            KapanisliMenuOgesi(ad, durum: abs(oge.olcek - deger) < 0.01 ? .on : .off) { kart.boyutuAyarla(deger) }
        }
        if oge.ozelBoyut != nil {
            boyOgeleri.append(.separator())
            boyOgeleri.append(KapanisliMenuOgesi("Oranı Sıfırla") {
                kart.degistir { $0.en = nil; $0.boy = nil }
                kart.icerigiYenile()
            })
        }
        boyOgeleri.append(.separator())
        let ipucu = NSMenuItem(title: "İpucu: ⌘ köşeden sürükle, ⌥ en-boy", action: nil, keyEquivalent: "")
        ipucu.isEnabled = false
        boyOgeleri.append(ipucu)
        menu.addItem(altMenu("Boyut", boyOgeleri))
        let buzdolabi = ayarlar.tur == .buzdolabi
        if buzdolabi, oge.tur == .raptiye || oge.tutucu != .yok {
            let simdiki = miknatisTuru(oge)
            menu.addItem(altMenu("Mıknatıs", MiknatisTuru.allCases.map { tur in
                KapanisliMenuOgesi(tur.ad, durum: simdiki == tur ? .on : .off) {
                    kart.degistir { $0.miknatis = tur.rawValue }
                    kart.icerigiYenile()
                }
            }))
        }
        if oge.tur == .raptiye || oge.tutucu != .yok, !buzdolabi || miknatisTuru(oge) == .duz {
            menu.addItem(altMenu("\(tutucuAdi) Rengi", MantarCizici.raptiyeRenkleri.enumerated().map { i, renk in
                KapanisliMenuOgesi(renk.ad, durum: oge.raptiyeRengi == i ? .on : .off) {
                    kart.degistir { $0.raptiyeRengi = i }
                    kart.icerigiYenile()
                }
            }))
        }
        if oge.tur == .raptiye || oge.tutucu != .yok {
            menu.addItem(KapanisliMenuOgesi("İp Bağla…") { [weak self] in self?.ipiEleAl(kart) })
            let bagli = depo.baglantilar.filter { $0.a == oge.id || $0.b == oge.id }
            if !bagli.isEmpty {
                menu.addItem(altMenu(bagli.count == 1 ? "İpin Rengi" : "İplerin Rengi", IpBaglantisi.renkler.enumerated().map { i, r in
                    KapanisliMenuOgesi(r.ad, durum: bagli.allSatisfy { $0.renk == i } ? .on : .off) { [weak self] in
                        for var ip in bagli {
                            ip.renk = i
                            self?.depo.baglantiGuncelle(ip)
                            self?.ipler.renkDegisti(ip)
                        }
                        self?.sonIpRengi = i
                    }
                }))
                menu.addItem(KapanisliMenuOgesi(bagli.count == 1 ? "İpi Çöz" : "İpleri Çöz (\(bagli.count))") { [weak self] in
                    bagli.forEach { self?.ipKaldir($0.id) }
                })
            }
        }
        menu.addItem(.separator())
        menu.addItem(KapanisliMenuOgesi("Yeni Not") { [weak self] in self?.yeniNot(nokta: nil) })
        menu.addItem(.separator())
        let sokBasligi = oge.tutucu == .yok && oge.tur != .raptiye ? "Panodan Kaldır"
            : (ayarlar.tur == .buzdolabi ? "Mıknatısı Çek" : "Raptiyeyi Sök")
        menu.addItem(KapanisliMenuOgesi(sokBasligi) { [weak self] in self?.kaldir(kart, animasyonlu: true) })
        if let son = sonMenuOgeleri?(), !son.isEmpty {
            menu.addItem(.separator())
            son.forEach(menu.addItem)
        }
        NSMenu.popUpContextMenu(menu, with: olay, for: kart.gorunum)
    }

    // MARK: - Takvim

    /// Panoya yaprak takvim asar (yer verilmezse ana ekranın sağ üstüne yakın boş bir yere).
    func takvimEkle(nokta: CGPoint?) {
        guard acik else {
            panoyuAc?()
            DispatchQueue.main.asyncAfter(deadline: .now() + (ayarlar.donusum ? 1.2 : 0.4)) { [weak self] in
                guard let self, self.acik else { return }
                self.takvimEkle(nokta: nokta)
            }
            return
        }
        let ekran = NSScreen.main ?? NSScreen.screens[0]
        let v = ekran.visibleFrame
        var oge = PanoOgesi(tur: .takvim, x: 0, y: 0)
        oge.raptiye = nokta ?? bosYer(yakin: CGPoint(x: v.maxX - 360, y: v.maxY - 40), boyut: MantarCizici.takvimBoyutu,
                                      alan: v.insetBy(dx: 20, dy: 20))
        oge.aci = Self.rastgeleAci() * 0.5
        oge.raptiyeRengi = siradakiRaptiyeRengi()
        ekle(oge)
    }

    /// Gün değiştiyse takvimlerin yaprağını koparır; bir sonraki gece yarısı için saati kurar.
    func takvimleriGuncelle(animasyonlu: Bool) {
        if acik { kartlar.filter { $0.oge.tur == .takvim }.forEach { $0.takvimiYenile(animasyonlu: animasyonlu) } }
        takvimSaati?.invalidate()
        let takvim = Calendar.current
        guard let yarin = takvim.date(byAdding: .day, value: 1, to: takvim.startOfDay(for: Date())) else { return }
        let saat = Timer(fire: yarin.addingTimeInterval(2), interval: 0, repeats: false) { [weak self] _ in
            MainActor.assumeIsolated { self?.takvimleriGuncelle(animasyonlu: true) }
        }
        RunLoop.main.add(saat, forMode: .common)
        takvimSaati = saat
    }

    /// Çekim için: takvimin yaprağı koparılır, altından ertesi gün çıkar (pano yeniden açılınca bugüne döner).
    func takvimYaprakKopar() {
        takvimKaydirma += 1
        kartlar.filter { $0.oge.tur == .takvim }.forEach { $0.takvimiYenile(animasyonlu: true) }
    }

    // MARK: - İpler

    private func ipliKartlariGuncelle() {
        ipliKartlar = Set(depo.baglantilar.flatMap { [$0.a, $0.b] })
    }

    /// Bir kartın (ya da tek raptiyenin) raptiyesinin şu anki yeri; kart görünmüyorsa nil.
    func raptiyeYeri(_ id: UUID) -> (nokta: CGPoint, yaricap: CGFloat)? {
        guard let k = kart(id), k.gorunum.raptiyeli else { return nil }
        return k.raptiyeYeri
    }

    func raptiyeOynadi(_ kart: Kart) {
        if ipliKartlar.contains(kart.oge.id) { ipler.kartOynadi(kart.oge.id) }
    }

    var ipEldeMi: Bool { eldekiIp != nil }

    /// ⌥ ile raptiyeden ip çekilmeye başlandı.
    func ipCekmeyeBasla(_ kart: Kart) {
        cekilenIp = kart.oge.id
        ipler.geciciIp(bas: kart.raptiyeYeri, uc: NSEvent.mouseLocation)
    }

    func ipCekiliyor(_ nokta: CGPoint) {
        guard let id = cekilenIp, let k = kart(id) else { return }
        ipler.geciciIp(bas: k.raptiyeYeri, uc: nokta)
    }

    func ipCekmeyiBitir(_ nokta: CGPoint) {
        guard let id = cekilenIp else { return }
        cekilenIp = nil
        ipler.geciciIp(bas: nil, uc: nil)
        if let hedef = raptiyeBul(nokta, haric: id) { baglantiKur(id, hedef.oge.id) }
    }

    /// Noktanın yakınındaki raptiye; yoksa üstüne bırakılan kartın raptiyesi.
    private func raptiyeBul(_ nokta: CGPoint, haric: UUID) -> Kart? {
        var enYakin: (Kart, CGFloat)?
        for k in kartlar where k.oge.id != haric && k.gorunum.raptiyeli && k.panel.isVisible {
            let r = k.raptiyeYeri
            let d = hypot(r.nokta.x - nokta.x, r.nokta.y - nokta.y)
            if d < max(24, r.yaricap + 10), enYakin == nil || d < enYakin!.1 { enYakin = (k, d) }
        }
        if let enYakin { return enYakin.0 }
        for k in kartlar.reversed() where k.oge.id != haric && k.gorunum.raptiyeli && k.panel.isVisible {
            if k.gorunum.icerde(k.gorunum.convert(k.panel.convertPoint(fromScreen: nokta), from: nil)) { return k }
        }
        return nil
    }

    private func baglantiKur(_ a: UUID, _ b: UUID) {
        guard a != b, !depo.baglantilar.contains(where: { ($0.a == a && $0.b == b) || ($0.a == b && $0.b == a) }) else { return }
        let ip = IpBaglantisi(a: a, b: b, renk: sonIpRengi)
        depo.baglantiEkle(ip)
        ipliKartlariGuncelle()
        ipler.ekle(ip)
        sesCal(.kalkma)
    }

    /// Elde ip: kartın raptiyesinden çıkan ip fareyi izler; tıklanan bir sonraki raptiyeye bağlanır,
    /// başka bir yere tıklanırsa (ya da Esc) bırakılır.
    func ipiEleAl(_ kart: Kart) {
        ipiBirak()
        let id = kart.oge.id
        let izle: () -> Void = { [weak self] in
            guard let self, let k = self.kart(id) else { return }
            self.ipler.geciciIp(bas: k.raptiyeYeri, uc: NSEvent.mouseLocation)
        }
        var izleyiciler: [Any] = []
        if let g = NSEvent.addGlobalMonitorForEvents(matching: [.mouseMoved, .leftMouseDragged], handler: { _ in
            MainActor.assumeIsolated { izle() }
        }) { izleyiciler.append(g) }
        if let y = NSEvent.addLocalMonitorForEvents(matching: [.mouseMoved, .leftMouseDragged], handler: { olay in
            MainActor.assumeIsolated { izle() }
            return olay
        }) { izleyiciler.append(y) }
        if let g = NSEvent.addGlobalMonitorForEvents(matching: [.leftMouseDown, .rightMouseDown], handler: { [weak self] _ in
            MainActor.assumeIsolated { self?.ipiBirak() }
        }) { izleyiciler.append(g) }
        if let y = NSEvent.addLocalMonitorForEvents(matching: .keyDown, handler: { [weak self] olay in
            guard olay.keyCode == 53 else { return olay }
            MainActor.assumeIsolated { self?.ipiBirak() }
            return nil
        }) { izleyiciler.append(y) }
        eldekiIp = (id, izleyiciler)
        izle()
        kutu?.ipucuGoster("İpi bağlamak için başka bir raptiyeye tıkla")
    }

    func ipiBagla(_ hedef: Kart) {
        guard let kaynak = eldekiIp?.kaynak else { return }
        ipiBirak()
        if hedef.oge.id != kaynak, hedef.gorunum.raptiyeli { baglantiKur(kaynak, hedef.oge.id) }
    }

    func ipiBirak() {
        guard let elde = eldekiIp else { return }
        elde.izleyiciler.forEach(NSEvent.removeMonitor)
        eldekiIp = nil
        ipler.geciciIp(bas: nil, uc: nil)
    }

    func ipKaldir(_ id: UUID) {
        depo.baglantiKaldir(id)
        ipler.kaldir(id)
        ipliKartlariGuncelle()
        sesCal(.sokme)
    }

    func ipMenusu(_ ip: IpBaglantisi, olay: NSEvent, gorunum: NSView) {
        let menu = NSMenu()
        menu.autoenablesItems = false
        menu.addItem(altMenu("İp Rengi", IpBaglantisi.renkler.enumerated().map { i, r in
            KapanisliMenuOgesi(r.ad, durum: ip.renk == i ? .on : .off) { [weak self] in
                var yeni = ip
                yeni.renk = i
                self?.depo.baglantiGuncelle(yeni)
                self?.ipler.renkDegisti(yeni)
                self?.sonIpRengi = i
            }
        }))
        menu.addItem(.separator())
        menu.addItem(KapanisliMenuOgesi("İpi Kaldır") { [weak self] in self?.ipKaldir(ip.id) })
        NSMenu.popUpContextMenu(menu, with: olay, for: gorunum)
    }

    // MARK: - Malzeme kutusu

    /// Kutudan panoya bırakılan malzeme.
    @discardableResult
    func malzemeBirak(_ malzeme: Malzeme, nokta: CGPoint) -> Bool {
        guard acik else { return false }
        switch malzeme {
        case .raptiye:
            var oge = PanoOgesi(tur: .raptiye, x: nokta.x, y: nokta.y)
            oge.raptiyeRengi = siradakiRaptiyeRengi()
            ekle(oge)
        case .kucukNot, .not, .cizgili:
            yeniNot(nokta: nokta, malzeme: malzeme)
        case .polaroid:
            fotografSec(nokta: nokta)
        case .ip, .kiskac:
            kutu?.ipucuGoster(malzeme.ipucu(ayarlar.tur))
            return false
        }
        return true
    }

    /// Bir kartın üstüne bırakılan malzeme: raptiye, ip ve kıskaç kartın tutturmasını değiştirir; diğerleri yeni kart açar.
    func malzemeKarta(_ kart: Kart, _ malzeme: Malzeme, nokta: CGPoint) -> Bool {
        switch malzeme {
        case .raptiye where kart.oge.tur != .raptiye: kart.tutucuyuDegistir(.raptiye)
        case .ip:
            // Raptiyenin başına (ya da tek raptiyeye) bırakılan ip: oradan başka bir raptiyeye gerilir. Kartın üstüne: kart iple asılır.
            let r = kart.raptiyeYeri
            if kart.oge.tur == .raptiye || (kart.gorunum.raptiyeli && hypot(r.nokta.x - nokta.x, r.nokta.y - nokta.y) <= r.yaricap + 10) {
                ipiEleAl(kart)
            } else {
                kart.tutucuyuDegistir(.ip)
            }
        case .kiskac where kart.oge.tur != .raptiye: kart.tutucuyuDegistir(.kiskac)
        default: return malzemeBirak(malzeme, nokta: nokta)
        }
        return true
    }

    /// Kutudaki malzemeye tıklandı (sürüklemeden): kutunun yakınında boş bir yere konur.
    func malzemeTiklandi(_ malzeme: Malzeme) {
        guard acik, let ekran = kutu?.ekran ?? NSScreen.main else { return }
        let v = ekran.visibleFrame
        let yakin = CGPoint(x: v.maxX - 330, y: v.minY + 360)
        switch malzeme {
        case .raptiye:
            malzemeBirak(.raptiye, nokta: bosYer(yakin: yakin, boyut: CGSize(width: 30, height: 30), alan: v.insetBy(dx: 30, dy: 30)))
        case .kucukNot, .not, .cizgili:
            var ornek = PanoOgesi(tur: .not, x: 0, y: 0)
            ornek.cizgili = malzeme == .cizgili
            ornek.olcek = malzeme == .kucukNot ? 0.72 : 1
            let b = tabanBoyutu(ornek)
            yeniNot(nokta: bosYer(yakin: yakin, boyut: CGSize(width: b.width * CGFloat(ornek.olcek), height: b.height * CGFloat(ornek.olcek)),
                                  alan: v.insetBy(dx: 20, dy: 20)), malzeme: malzeme)
        case .polaroid:
            fotografSec(nokta: nil)
        case .ip, .kiskac:
            kutu?.ipucuGoster(malzeme.ipucu(ayarlar.tur))
        }
    }

    /// Boş polaroid: fotoğraf seçtirir, seçilenleri polaroid olarak iğneler.
    private func fotografSec(nokta: CGPoint?) {
        NSApp.activate(ignoringOtherApps: true)
        let panel = NSOpenPanel()
        panel.title = "Polaroide konacak fotoğrafı seç"
        panel.prompt = "İğnele"
        panel.allowedContentTypes = [.image]
        panel.allowsMultipleSelection = true
        guard panel.runModal() == .OK else { return }
        let ekran = kutu?.ekran ?? NSScreen.main ?? NSScreen.screens[0]
        for (i, url) in panel.urls.prefix(12).enumerated() {
            let p = nokta.map { CGPoint(x: $0.x + CGFloat(i) * 30, y: $0.y - CGFloat(i) * 24) }
                ?? bosYer(yakin: CGPoint(x: ekran.visibleFrame.maxX - 330, y: ekran.visibleFrame.minY + 380),
                          boyut: Self.tahminiBoyut(.foto), alan: ekran.visibleFrame.insetBy(dx: 16, dy: 16))
            var oge = dosyadan(url, yer: p)
            if oge.tur == .foto, oge.stil == nil { oge.stil = .polaroid }
            ekle(oge, sesli: i == 0)
        }
    }

    // MARK: - Çekim

    /// Çekim için örnek pano: notlar, bir bağlantı ve bir fotoğraf (kişisel hiçbir şey kameraya girmez).
    func ornekPanoKur() {
        guard acik else {
            panoyuAc?()
            DispatchQueue.main.asyncAfter(deadline: .now() + (ayarlar.donusum ? 1.3 : 0.4)) { [weak self] in
                guard let self, self.acik else { return }
                self.ornekPanoKur()
            }
            return
        }
        guard let ekran = NSScreen.main ?? NSScreen.screens.first else { return }
        let v = ekran.visibleFrame
        func nokta(_ fx: CGFloat, _ fy: CGFloat) -> CGPoint { CGPoint(x: v.minX + v.width * fx, y: v.minY + v.height * fy) }
        var ogeler: [PanoOgesi] = []
        let notlar: [(String, Int, CGFloat, CGFloat, Double)] = [
            ("Abacus videosu 🎬\nCuma 14:00", 0, 0.16, 0.86, -0.06),
            ("Süt, yumurta,\nbir de kar küreği ❄️", 1, 0.31, 0.9, 0.05),
            ("Masaüstünü halının altına süpür 🧹", 2, 0.21, 0.5, 0.04),
            ("Fikirler:\n• mantar pano ✓\n• kardan adam ✓\n• canlı duvar ✓", 3, 0.47, 0.82, -0.04),
        ]
        for (metin, renk, fx, fy, aci) in notlar {
            var o = PanoOgesi(tur: .not, x: 0, y: 0)
            o.raptiye = nokta(fx, fy)
            o.metin = metin
            o.notRengi = renk
            o.aci = aci
            ogeler.append(o)
        }
        var foto = PanoOgesi(tur: .foto, x: 0, y: 0)
        foto.raptiye = nokta(0.62, 0.62)
        foto.metin = "İstanbul 🌇"
        foto.resim = depo.resimYaz(MantarCizici.ornekFoto(), jpeg: true)
        foto.aci = 0.06
        ogeler.append(foto)
        var bag = PanoOgesi(tur: .baglanti, x: 0, y: 0)
        bag.raptiye = nokta(0.4, 0.45)
        bag.adres = "https://abacus.ai"
        bag.metin = "Abacus AI ile 4 uygulama yaptım"
        bag.aci = -0.05
        ogeler.append(bag)
        // İple asılı yaka kartı (aynı fotoğrafla), kıskaçlı çizgili yaprak, çıkartma ve tek raptiyeler.
        var yaka = PanoOgesi(tur: .foto, x: 0, y: 0)
        yaka.raptiye = nokta(0.76, 0.84)
        yaka.metin = "Raptiye Ekibi"
        yaka.resim = depo.resimYaz(MantarCizici.ornekFoto(), jpeg: true)
        yaka.stil = .yakaKarti
        yaka.tutucu = .ip
        ogeler.append(yaka)
        var yaprak = PanoOgesi(tur: .not, x: 0, y: 0)
        yaprak.raptiye = nokta(0.58, 0.36)
        yaprak.cizgili = true
        yaprak.tutucu = .kiskac
        yaprak.metin = "Çekim listesi:\n– kar yağsın\n– halıyı süpür\n– panoya iğnele\n– duvar canlansın"
        yaprak.aci = 0.02
        ogeler.append(yaprak)
        var cikartma = PanoOgesi(tur: .foto, x: 0, y: 0)
        cikartma.raptiye = nokta(0.3, 0.66)
        cikartma.resim = depo.resimYaz(MantarCizici.ornekCikartma(), jpeg: false)
        cikartma.stil = .cikartma
        cikartma.tutucu = .yok
        cikartma.aci = -0.12
        ogeler.append(cikartma)
        for (fx, fy) in [(CGFloat(0.09), CGFloat(0.34)), (0.115, 0.3), (0.86, 0.5)] {
            var r = PanoOgesi(tur: .raptiye, x: 0, y: 0)
            r.raptiye = nokta(fx, fy)
            ogeler.append(r)
        }
        for (i, var o) in ogeler.enumerated() {
            o.ornek = true
            o.raptiyeRengi = i % (MantarCizici.raptiyeRenkleri.count - 1)
            DispatchQueue.main.asyncAfter(deadline: .now() + Double(i) * 0.18) { [weak self] in self?.ekle(o) }
        }
    }

    // MARK: - Test

    #if DEBUG
    func testKart(_ no: Int) -> Kart? { no >= 0 && no < kartlar.count ? kartlar[no] : nil }

    func testIp(_ a: Int, _ b: Int) {
        guard let ka = testKart(a), let kb = testKart(b) else { return }
        baglantiKur(ka.oge.id, kb.oge.id)
    }

    func durumuYaz() {
        var satirlar = ["acik=\(acik) kart=\(kartlar.count) depo=\(depo.ogeler.count)"]
        for (i, k) in kartlar.enumerated() {
            let o = k.oge
            satirlar.append("\(i) \(o.tur.rawValue) x=\(Int(o.x)) y=\(Int(o.y)) gorunur=\(k.panel.isVisible) pencere=\(k.panel.windowNumber) tutucu=\(o.tutucu.rawValue) stil=\(o.stil?.rawValue ?? "-") olcek=\(o.olcek) \(k.testDurum) metin=\(o.metin.replacingOccurrences(of: "\n", with: "⏎")) resim=\(o.resim ?? "-")")
        }
        try? satirlar.joined(separator: "\n").write(to: depo.klasor.appendingPathComponent("durum.txt"), atomically: true, encoding: .utf8)
    }
    #endif
}
