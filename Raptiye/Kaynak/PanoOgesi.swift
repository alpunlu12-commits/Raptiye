import AppKit
import Combine
import UniformTypeIdentifiers

/// Panoya iğnelenmiş tek bir şey: not, fotoğraf, dosya, bağlantı ya da tek başına bir raptiye.
struct PanoOgesi: Codable, Identifiable, Equatable {
    enum Tur: String, Codable { case not, foto, dosya, baglanti, raptiye, takvim }

    /// Kartın panoya nasıl tutturulduğu.
    enum Tutucu: String, Codable, CaseIterable {
        /// Raptiyeyle (buzdolabında mıknatısla).
        case raptiye
        /// Raptiyeden sarkan bir iple: sarkaç gibi sallanır.
        case ip
        /// Raptiyeye asılı bir kıskaçla.
        case kiskac
        /// Raptiyesiz, panoya yapışık (çıkartma gibi).
        case yok
    }

    /// Fotoğrafın görünümü.
    enum Stil: String, Codable, CaseIterable {
        case polaroid, baski, kenarsiz, yakaKarti, cikartma, nesne

        var ad: String {
            switch self {
            case .polaroid: "Polaroid"
            case .baski: "Baskı"
            case .kenarsiz: "Kenarsız"
            case .yakaKarti: "Yaka Kartı"
            case .cikartma: "Çıkartma"
            case .nesne: "Nesne (kesik resim)"
            }
        }
        /// ⌥ ile en-boy oranı değiştirilebilir mi (fotoğraf kırpılır)?
        var oranDegisir: Bool { self == .polaroid || self == .baski || self == .kenarsiz }
    }

    var id = UUID()
    var tur: Tur
    /// Raptiyenin ekrandaki yeri (bütün ekranları kapsayan genel koordinat, sol alt köşeden).
    var x: Double
    var y: Double
    /// Kartın raptiyeden sarkarken durduğu açı (radyan).
    var aci: Double = 0
    var raptiyeRengi = 0
    var notRengi = 0
    /// Notun yazısı, fotoğrafın başlığı, dosyanın adı ya da bağlantının başlığı.
    var metin = ""
    var adres: String?
    var dosyaYolu: String?
    var yerImi: Data?
    /// Raptiye'nin kendi klasöründeki resim (fotoğrafın kopyası ya da dosyanın önizlemesi).
    var resim: String?
    /// Çekim için eklenen örnek kart.
    var ornek = false
    /// Büyütme (1 = normal). ⌘ ile köşeden sürükleyerek ya da sağ tıkla değişir.
    var olcek: Double = 1
    /// Kağıdın ya da fotoğraf alanının kendi en ve boyu (büyütmeden önce). ⌥ ile köşeden sürükleyerek değişir.
    var en: Double?
    var boy: Double?
    var tutucu: Tutucu = .raptiye
    /// Fotoğrafın görünümü (yoksa polaroid).
    var stil: Stil?
    /// Not: yapışkan not yerine çizgili defter yaprağı.
    var cizgili = false
    /// Raptiyenin boyu (yoksa kartın boyuna göre).
    var raptiyeOlcek: Double?
    /// Yapılacaklar listesi: her satırın durumu (-1 başlık, 0 yapılacak, 1 yapıldı). nil ise düz not.
    var liste: [Int]?
    /// Buzdolabında kartı tutan mıknatısın tasarımı (MiknatisTuru'nun adı). nil ise karta göre seçilir.
    var miknatis: String?

    init(tur: Tur, x: CGFloat, y: CGFloat) {
        self.tur = tur
        self.x = Double(x)
        self.y = Double(y)
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decodeIfPresent(UUID.self, forKey: .id) ?? UUID()
        tur = try c.decode(Tur.self, forKey: .tur)
        x = try c.decode(Double.self, forKey: .x)
        y = try c.decode(Double.self, forKey: .y)
        aci = try c.decodeIfPresent(Double.self, forKey: .aci) ?? 0
        raptiyeRengi = try c.decodeIfPresent(Int.self, forKey: .raptiyeRengi) ?? 0
        notRengi = try c.decodeIfPresent(Int.self, forKey: .notRengi) ?? 0
        metin = try c.decodeIfPresent(String.self, forKey: .metin) ?? ""
        adres = try c.decodeIfPresent(String.self, forKey: .adres)
        dosyaYolu = try c.decodeIfPresent(String.self, forKey: .dosyaYolu)
        yerImi = try c.decodeIfPresent(Data.self, forKey: .yerImi)
        resim = try c.decodeIfPresent(String.self, forKey: .resim)
        ornek = try c.decodeIfPresent(Bool.self, forKey: .ornek) ?? false
        olcek = try c.decodeIfPresent(Double.self, forKey: .olcek) ?? 1
        en = try c.decodeIfPresent(Double.self, forKey: .en)
        boy = try c.decodeIfPresent(Double.self, forKey: .boy)
        tutucu = try c.decodeIfPresent(Tutucu.self, forKey: .tutucu) ?? .raptiye
        stil = try c.decodeIfPresent(Stil.self, forKey: .stil)
        cizgili = try c.decodeIfPresent(Bool.self, forKey: .cizgili) ?? false
        raptiyeOlcek = try c.decodeIfPresent(Double.self, forKey: .raptiyeOlcek)
        liste = try c.decodeIfPresent([Int].self, forKey: .liste)
        miknatis = try c.decodeIfPresent(String.self, forKey: .miknatis)
    }

    /// Kağıdın ya da fotoğraf alanının özel boyu (⌥ ile değiştirildiyse).
    var ozelBoyut: CGSize? {
        guard let en, let boy else { return nil }
        return CGSize(width: en, height: boy)
    }

    var raptiye: CGPoint {
        get { CGPoint(x: x, y: y) }
        set { x = Double(newValue.x); y = Double(newValue.y) }
    }
}

/// Panonun türü: mantar pano (raptiyeler) ya da buzdolabı kapağı (mıknatıslar).
enum PanoTuru: String, CaseIterable, Identifiable {
    case mantar, buzdolabi
    var id: String { rawValue }
    var ad: String {
        switch self {
        case .mantar: "Mantar pano"
        case .buzdolabi: "Buzdolabı"
        }
    }
    /// Renk seçeneklerinin bu türdeki adları (açık / doğal / koyu sırasıyla).
    func tonAdi(_ ton: MantarTonu) -> String {
        switch self {
        case .mantar: ton.ad
        case .buzdolabi: ["Beyaz", "Krem", "Nane"][ton.no]
        }
    }
    var tutucu: String {
        switch self {
        case .mantar: "Raptiye"
        case .buzdolabi: "Mıknatıs"
        }
    }
}

/// İki raptiye arasına gerilmiş ip (dedektif panosu gibi). Uçlar kartların (ya da tek raptiyelerin) kimlikleri.
struct IpBaglantisi: Codable, Identifiable, Equatable {
    var id = UUID()
    var a: UUID
    var b: UUID
    var renk = 0

    static let renkler: [(ad: String, renk: UInt32)] = [("Kırmızı", 0xD32F2F), ("Kendir", 0xD8C49A), ("Beyaz", 0xF4F1EA), ("Siyah", 0x2B2B2B), ("Mavi", 0x1E5BB8)]
}

/// Sağ alttaki malzeme kutusundan sürüklenebilenler.
enum Malzeme: String, CaseIterable {
    case raptiye, kucukNot, not, cizgili, polaroid, ip, kiskac

    static let suruklemeTuru = NSPasteboard.PasteboardType("com.eglencelimasaustu.raptiye.malzeme")

    func ipucu(_ tur: PanoTuru) -> String {
        switch self {
        case .raptiye: tur == .buzdolabi ? "Mıknatıs: panoya ya da bir kartın üstüne sürükle" : "Raptiye: panoya ya da bir kartın üstüne sürükle"
        case .kucukNot: "Küçük not: panoya sürükle ya da tıkla"
        case .not: "Not: panoya sürükle ya da tıkla"
        case .cizgili: "Çizgili yaprak: panoya sürükle ya da tıkla"
        case .polaroid: "Polaroid: tıkla ya da sürükle, fotoğrafı seç"
        case .ip: "İp: bir kartın üstüne sürükle, kart iple asılsın"
        case .kiskac: "Kıskaç: bir kartın üstüne sürükle"
        }
    }
}

/// Mantar dokusunun tanesi.
enum MantarDokusu: String, CaseIterable, Identifiable {
    case ince, iri
    var id: String { rawValue }
    var ad: String {
        switch self {
        case .ince: "İnce taneli"
        case .iri: "İri taneli"
        }
    }
}

enum MantarTonu: String, CaseIterable, Identifiable {
    case acik, dogal, koyu
    var id: String { rawValue }
    var ad: String {
        switch self {
        case .acik: "Açık"
        case .dogal: "Doğal"
        case .koyu: "Koyu"
        }
    }
    var no: Int {
        switch self {
        case .acik: 0
        case .dogal: 1
        case .koyu: 2
        }
    }
}

@MainActor
final class RaptiyeAyarlari: ObservableObject {
    private let d = UserDefaults.standard

    @Published var tur: PanoTuru { didSet { d.set(tur.rawValue, forKey: "tur") } }
    @Published var ton: MantarTonu { didSet { d.set(ton.rawValue, forKey: "ton") } }
    @Published var cerceve: Bool { didSet { d.set(cerceve, forKey: "cerceve") } }
    /// Açılırken masaüstünün mantara dönüşme animasyonu.
    @Published var donusum: Bool { didSet { d.set(donusum, forKey: "donusum") } }
    /// Masaüstüne bırakılan şeyler iğnelenir (kapalıyken sadece cep çalışır).
    @Published var masaustuneIgnele: Bool { didSet { d.set(masaustuneIgnele, forKey: "masaustuneIgnele") } }
    /// Bir şey sürüklenirken sağ alt köşede cep belirir.
    @Published var cep: Bool { didSet { d.set(cep, forKey: "cep") } }
    /// ⌥ basılıyken masaüstünde boş bir yere çift tıklayınca yeni not.
    @Published var secenekliCiftTik: Bool { didSet { d.set(secenekliCiftTik, forKey: "secenekliCiftTik") } }
    @Published var ses: Bool { didSet { d.set(ses, forKey: "ses") } }
    @Published var doku: MantarDokusu { didSet { d.set(doku.rawValue, forKey: "doku") } }
    /// Yaprak takvimdeki güneş saatleri için şehir.
    @Published var takvimSehri: TakvimSehri { didSet { d.set(takvimSehri.rawValue, forKey: "takvimSehri") } }
    /// Sağ altta raptiye, not kağıtları, ip ve kıskaç kutusu.
    @Published var malzemeKutusu: Bool { didSet { d.set(malzemeKutusu, forKey: "malzemeKutusu") } }

    init() {
        tur = PanoTuru(rawValue: d.string(forKey: "tur") ?? "") ?? .mantar
        ton = MantarTonu(rawValue: d.string(forKey: "ton") ?? "") ?? .dogal
        cerceve = d.object(forKey: "cerceve") as? Bool ?? true
        donusum = d.object(forKey: "donusum") as? Bool ?? true
        masaustuneIgnele = d.object(forKey: "masaustuneIgnele") as? Bool ?? true
        cep = d.object(forKey: "cep") as? Bool ?? true
        secenekliCiftTik = d.object(forKey: "secenekliCiftTik") as? Bool ?? true
        ses = d.object(forKey: "ses") as? Bool ?? true
        doku = MantarDokusu(rawValue: d.string(forKey: "doku") ?? "") ?? .iri
        takvimSehri = TakvimSehri(rawValue: d.string(forKey: "takvimSehri") ?? "") ?? .istanbul
        malzemeKutusu = d.object(forKey: "malzemeKutusu") as? Bool ?? true
    }
}

/// Panodakileri `~/Library/Application Support/Raptiye/pano.json` dosyasında tutar.
/// Dizideki sıra, kartların üst üste binme sırasıdır (sondaki en üstte).
@MainActor
final class PanoDeposu {
    let klasor: URL
    let resimKlasoru: URL
    /// Fotoğraflar uygulaması gibi yerlerden "dosya sözü" ile gelenlerin kopyaları.
    let gelenKlasoru: URL
    private(set) var ogeler: [PanoOgesi] = []
    private(set) var baglantilar: [IpBaglantisi] = []
    private var bekleyen: DispatchWorkItem?

    init() {
        let fm = FileManager.default
        if let test = ProcessInfo.processInfo.environment["RAPTIYE_KLASOR"] {
            klasor = URL(fileURLWithPath: test, isDirectory: true)
        } else {
            klasor = fm.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent("Raptiye", isDirectory: true)
        }
        resimKlasoru = klasor.appendingPathComponent("Resimler", isDirectory: true)
        gelenKlasoru = klasor.appendingPathComponent("Gelen", isDirectory: true)
        for k in [klasor, resimKlasoru, gelenKlasoru] { try? fm.createDirectory(at: k, withIntermediateDirectories: true) }
        if let veri = try? Data(contentsOf: iplerDosyasi), let ipler = try? JSONDecoder().decode([IpBaglantisi].self, from: veri) {
            baglantilar = ipler
        }
        guard let veri = try? Data(contentsOf: dosya) else { return }
        do {
            ogeler = try JSONDecoder().decode([PanoOgesi].self, from: veri)
        } catch {
            // Okunamayan dosyanın üstüne yazılmasın: kenara al.
            let yedek = klasor.appendingPathComponent("pano-okunamayan-\(Int(Date().timeIntervalSince1970)).json")
            try? fm.moveItem(at: dosya, to: yedek)
            NSLog("Raptiye: pano.json okunamadı, \(yedek.lastPathComponent) olarak saklandı: \(error)")
        }
    }

    var dosya: URL { klasor.appendingPathComponent("pano.json") }
    var iplerDosyasi: URL { klasor.appendingPathComponent("ipler.json") }

    func baglantiEkle(_ ip: IpBaglantisi) {
        baglantilar.append(ip)
        kaydet()
    }

    func baglantiGuncelle(_ ip: IpBaglantisi) {
        guard let i = baglantilar.firstIndex(where: { $0.id == ip.id }) else { return }
        baglantilar[i] = ip
        kaydet()
    }

    func baglantiKaldir(_ id: UUID) {
        baglantilar.removeAll { $0.id == id }
        kaydet()
    }

    func ekle(_ oge: PanoOgesi) {
        ogeler.append(oge)
        kaydet()
    }

    func guncelle(_ oge: PanoOgesi) {
        guard let i = ogeler.firstIndex(where: { $0.id == oge.id }) else { return }
        ogeler[i] = oge
        kaydet()
    }

    /// Kartı kaldırır. Raptiye'nin kendi klasöründeki kopyaları da siler; kullanıcının dosyalarına dokunmaz.
    func kaldir(_ id: UUID) {
        guard let i = ogeler.firstIndex(where: { $0.id == id }) else { return }
        let oge = ogeler.remove(at: i)
        // Raptiyesi sökülen kartın ipleri de çözülür.
        baglantilar.removeAll { $0.a == id || $0.b == id }
        if let ad = oge.resim { resmiSil(ad) }
        if let yol = oge.dosyaYolu, yol.hasPrefix(gelenKlasoru.path + "/") {
            try? FileManager.default.removeItem(at: URL(fileURLWithPath: yol).deletingLastPathComponent())
        }
        kaydet()
    }

    func enUste(_ id: UUID) {
        guard let i = ogeler.firstIndex(where: { $0.id == id }), i != ogeler.count - 1 else { return }
        ogeler.append(ogeler.remove(at: i))
        kaydet()
    }

    func kaydet() {
        bekleyen?.cancel()
        let gorev = DispatchWorkItem { [weak self] in
            MainActor.assumeIsolated { self?.hemenKaydet() }
        }
        bekleyen = gorev
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.4, execute: gorev)
    }

    func hemenKaydet() {
        bekleyen?.cancel()
        bekleyen = nil
        let kodlayici = JSONEncoder()
        kodlayici.outputFormatting = [.prettyPrinted, .sortedKeys]
        guard let veri = try? kodlayici.encode(ogeler) else { return }
        try? veri.write(to: dosya, options: .atomic)
        if let ipler = try? kodlayici.encode(baglantilar) { try? ipler.write(to: iplerDosyasi, options: .atomic) }
    }

    // MARK: - Resimler

    func resimYaz(_ resim: CGImage, jpeg: Bool) -> String? {
        let ad = UUID().uuidString + (jpeg ? ".jpg" : ".png")
        let url = resimKlasoru.appendingPathComponent(ad)
        let tur = (jpeg ? UTType.jpeg : UTType.png).identifier as CFString
        guard let hedef = CGImageDestinationCreateWithURL(url as CFURL, tur, 1, nil) else { return nil }
        CGImageDestinationAddImage(hedef, resim, jpeg ? [kCGImageDestinationLossyCompressionQuality: 0.86] as CFDictionary : nil)
        return CGImageDestinationFinalize(hedef) ? ad : nil
    }

    func resimOku(_ ad: String) -> CGImage? {
        guard !ad.contains("/"), let kaynak = CGImageSourceCreateWithURL(resimKlasoru.appendingPathComponent(ad) as CFURL, nil) else { return nil }
        return CGImageSourceCreateImageAtIndex(kaynak, 0, nil)
    }

    func resimYolu(_ ad: String) -> URL { resimKlasoru.appendingPathComponent(ad) }

    func resmiSil(_ ad: String) {
        guard !ad.isEmpty, !ad.contains("/") else { return }
        try? FileManager.default.removeItem(at: resimKlasoru.appendingPathComponent(ad))
    }

    /// Bir resim dosyasından en uzun kenarı `enFazla` piksel olan küçük bir kopya (yönü düzeltilmiş).
    nonisolated static func kucukResim(_ url: URL, enFazla: Int) -> CGImage? {
        guard let kaynak = CGImageSourceCreateWithURL(url as CFURL, nil) else { return nil }
        let secenekler: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: enFazla,
        ]
        return CGImageSourceCreateThumbnailAtIndex(kaynak, 0, secenekler as CFDictionary)
    }
}
