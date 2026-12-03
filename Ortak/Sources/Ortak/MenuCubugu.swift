import AppKit
import Combine

/// Menü çubuğu simgesi ve standart menü: Aç/Kapat, uygulamaya özel öğeler,
/// ⌥ basılıyken görünen çekim öğeleri, Ayarlar, Girişte Başlat, Çıkış.
@MainActor
public final class MenuCubugu: NSObject, ObservableObject, NSMenuDelegate {
    public struct Tanim {
        public var ad: String
        /// SF Symbols adı.
        public var simge: String
        /// Aç/Kapat öğesinin başlığı, ör. "Kar Yağsın".
        public var acKapatBasligi: String
        /// Çıkış öğesinin başlığı, ör. "Lapa'dan Çık".
        public var cikisBasligi: String

        public init(ad: String, simge: String, acKapatBasligi: String, cikisBasligi: String) {
            self.ad = ad
            self.simge = simge
            self.acKapatBasligi = acKapatBasligi
            self.cikisBasligi = cikisBasligi
        }
    }

    public let tanim: Tanim
    public let durumOgesi: NSStatusItem

    /// Uygulamanın ana özelliği açık mı (kar yağıyor mu, video oynuyor mu...).
    @Published public var acik: Bool {
        didSet {
            UserDefaults.standard.set(acik, forKey: Anahtar.acik)
            gorunumuGuncelle()
            if acik != oldValue { acKapat?(acik) }
        }
    }

    @Published public var simgeGorunur: Bool {
        didSet {
            UserDefaults.standard.set(simgeGorunur, forKey: Anahtar.simge)
            durumOgesi.isVisible = simgeGorunur
        }
    }

    public var acKapat: ((Bool) -> Void)?
    public var ayarlariAc: (() -> Void)?
    /// Menü her açıldığında yeniden kurulan, uygulamaya özel öğeler.
    public var ozelOgeler: (() -> [NSMenuItem])?
    /// Sadece menü ⌥ basılıyken açılınca görünen çekim öğeleri.
    public var cekimOgeleri: (() -> [NSMenuItem])?

    private let menu = NSMenu()

    private enum Anahtar {
        static let acik = "ortak.acik"
        static let simge = "ortak.simgeGorunur"
    }

    public init(tanim: Tanim) {
        self.tanim = tanim
        let varsayilan = UserDefaults.standard
        acik = varsayilan.object(forKey: Anahtar.acik) as? Bool ?? true
        simgeGorunur = varsayilan.object(forKey: Anahtar.simge) as? Bool ?? true
        durumOgesi = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        super.init()

        if let dugme = durumOgesi.button {
            let resim = NSImage(systemSymbolName: tanim.simge, accessibilityDescription: tanim.ad)
            resim?.isTemplate = true
            dugme.image = resim
            dugme.toolTip = tanim.ad
        }
        menu.delegate = self
        menu.autoenablesItems = false
        durumOgesi.menu = menu
        durumOgesi.isVisible = simgeGorunur
        gorunumuGuncelle()
    }

    /// Simgeyi değiştirmek için (ör. hazırlanırken farklı bir simge).
    public func simgeyiAyarla(_ ad: String) {
        let resim = NSImage(systemSymbolName: ad, accessibilityDescription: tanim.ad)
        resim?.isTemplate = true
        durumOgesi.button?.image = resim
    }

    private func gorunumuGuncelle() {
        durumOgesi.button?.appearsDisabled = !acik
    }

    // MARK: - Menü

    public func menuNeedsUpdate(_ menu: NSMenu) {
        menu.removeAllItems()
        let cekimGorunsun = NSEvent.modifierFlags.contains(.option)

        let acKapatOgesi = NSMenuItem(title: tanim.acKapatBasligi, action: #selector(acKapatSecildi), keyEquivalent: "")
        acKapatOgesi.target = self
        acKapatOgesi.state = acik ? .on : .off
        menu.addItem(acKapatOgesi)

        if let ozel = ozelOgeler?(), !ozel.isEmpty {
            menu.addItem(.separator())
            ozel.forEach(menu.addItem)
        }

        if cekimGorunsun, let cekim = cekimOgeleri?(), !cekim.isEmpty {
            menu.addItem(.separator())
            menu.addItem(NSMenuItem.sectionHeader(title: "Çekim"))
            cekim.forEach(menu.addItem)
        }

        menu.addItem(.separator())
        let ayarlar = NSMenuItem(title: "Ayarlar…", action: #selector(ayarlarSecildi), keyEquivalent: ",")
        ayarlar.target = self
        menu.addItem(ayarlar)

        let giris = NSMenuItem(title: "Girişte Başlat", action: #selector(girisSecildi), keyEquivalent: "")
        giris.target = self
        giris.state = GiristeBaslat.etkin ? .on : .off
        menu.addItem(giris)

        menu.addItem(.separator())
        let cikis = NSMenuItem(title: tanim.cikisBasligi, action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        menu.addItem(cikis)
    }

    @objc private func acKapatSecildi() { acik.toggle() }
    @objc private func ayarlarSecildi() { ayarlariAc?() }
    @objc private func girisSecildi() { GiristeBaslat.ayarla(!GiristeBaslat.etkin) }
}

/// Kolayca menü öğesi kurmak için: hedef-eylem yerine kapanış (closure) kullanır.
public final class KapanisliMenuOgesi: NSMenuItem {
    private let islem: () -> Void

    public init(_ baslik: String, durum: NSControl.StateValue = .off, etkin: Bool = true, kisayol: String = "", islem: @escaping () -> Void) {
        self.islem = islem
        super.init(title: baslik, action: #selector(calistir), keyEquivalent: kisayol)
        target = self
        state = durum
        isEnabled = etkin
    }

    @available(*, unavailable)
    required init(coder: NSCoder) { fatalError("init(coder:) kullanılmıyor") }

    @objc private func calistir() { islem() }
}

/// Dock simgesi olmayan uygulamalarda da ⌘W, ⌘Q ve düzenleme kısayolları çalışsın diye ana menü.
public enum AnaMenu {
    @MainActor
    public static func kur(uygulamaAdi: String, cikisBasligi: String) {
        let ana = NSMenu()

        let uygulamaOgesi = NSMenuItem()
        let uygulamaMenusu = NSMenu(title: uygulamaAdi)
        uygulamaMenusu.addItem(withTitle: cikisBasligi, action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        uygulamaOgesi.submenu = uygulamaMenusu
        ana.addItem(uygulamaOgesi)

        let duzenOgesi = NSMenuItem()
        let duzen = NSMenu(title: "Düzen")
        duzen.addItem(withTitle: "Geri Al", action: Selector(("undo:")), keyEquivalent: "z")
        duzen.addItem(withTitle: "Kes", action: #selector(NSText.cut(_:)), keyEquivalent: "x")
        duzen.addItem(withTitle: "Kopyala", action: #selector(NSText.copy(_:)), keyEquivalent: "c")
        duzen.addItem(withTitle: "Yapıştır", action: #selector(NSText.paste(_:)), keyEquivalent: "v")
        duzen.addItem(withTitle: "Tümünü Seç", action: #selector(NSText.selectAll(_:)), keyEquivalent: "a")
        duzenOgesi.submenu = duzen
        ana.addItem(duzenOgesi)

        let pencereOgesi = NSMenuItem()
        let pencere = NSMenu(title: "Pencere")
        pencere.addItem(withTitle: "Kapat", action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w")
        pencereOgesi.submenu = pencere
        ana.addItem(pencereOgesi)

        NSApp.mainMenu = ana
    }
}
