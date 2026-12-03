import AppKit
import ServiceManagement
import SwiftUI

/// Girişte başlatma (`SMAppService`).
@MainActor
public enum GiristeBaslat {
    public static var etkin: Bool { SMAppService.mainApp.status == .enabled }

    @discardableResult
    public static func ayarla(_ ac: Bool) -> Bool {
        do {
            if ac {
                try SMAppService.mainApp.register()
            } else {
                try SMAppService.mainApp.unregister()
            }
        } catch {
            NSLog("Girişte başlat ayarlanamadı: \(error.localizedDescription)")
        }
        // Kullanıcı daha önce Sistem Ayarları'nda kapattıysa kayıt "onay bekliyor"da kalır;
        // sessizce başarısız olmasın, nereden açılacağını söyle.
        if ac && SMAppService.mainApp.status == .requiresApproval {
            let ad = Bundle.main.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String ?? "Uygulama"
            let yanit = Uyari.sor(
                baslik: "Girişte başlatmak için onay gerekiyor",
                mesaj: "\(ad), Sistem Ayarları > Genel > Giriş Öğeleri ve Uzantılar bölümünde kapalı görünüyor. Oradan açınca Mac açılırken kendiliğinden başlar.",
                dugmeler: ["Sistem Ayarları'nı Aç", "Vazgeç"]
            )
            if yanit.secim == 0 { SMAppService.openSystemSettingsLoginItems() }
        }
        return ac == etkin
    }
}

/// SwiftUI içeriğini gösteren, Dock simgesi olmayan uygulamada da öne gelen ayarlar penceresi.
///
/// Uygulama etkinken (ayarlarla uğraşılırken) pencere, uygulamaların her şeyin üstündeki kendi
/// pencerelerinin (Lapa'nın yağan karı, Fırlat'ın fotoğraf kartları) de üstüne çıkar; başka bir
/// uygulamaya geçilince normal pencere seviyesine döner, yani "hep üstte" kalmaz.
@MainActor
public final class AyarlarPenceresi {
    private var pencere: NSWindow?
    private let baslik: String
    private let icerik: () -> AnyView
    private var gozlemciler: [NSObjectProtocol] = []
    private static let etkinSeviye = NSWindow.Level(rawValue: NSWindow.Level.floating.rawValue + 4)

    public init<Icerik: View>(baslik: String, @ViewBuilder icerik: @escaping () -> Icerik) {
        self.baslik = baslik
        self.icerik = { AnyView(icerik()) }
        let merkez = NotificationCenter.default
        for ad in [NSApplication.didBecomeActiveNotification, NSApplication.didResignActiveNotification] {
            gozlemciler.append(merkez.addObserver(forName: ad, object: nil, queue: .main) { [weak self] _ in
                MainActor.assumeIsolated { self?.seviyeyiAyarla(etkin: NSApp.isActive) }
            })
        }
    }

    private func seviyeyiAyarla(etkin: Bool) {
        pencere?.level = etkin ? Self.etkinSeviye : .normal
    }

    public var acik: Bool { pencere?.isVisible ?? false }

    public func goster() {
        if pencere == nil {
            let denetleyici = NSHostingController(rootView: icerik())
            denetleyici.sizingOptions = [.preferredContentSize]
            let yeni = NSWindow(contentViewController: denetleyici)
            yeni.title = baslik
            yeni.styleMask = [.titled, .closable, .miniaturizable]
            yeni.isReleasedWhenClosed = false
            yeni.center()
            pencere = yeni
        }
        NSApp.activate(ignoringOtherApps: true)
        seviyeyiAyarla(etkin: true)
        pencere?.makeKeyAndOrderFront(nil)
    }

    public func kapat() { pencere?.close() }
}

/// Bütün uygulamaların ayarlarında bulunan "Genel" bölümü.
public struct GenelAyarlarBolumu: View {
    @ObservedObject private var menu: MenuCubugu
    @ObservedObject private var duraklatma = DuraklatmaYoneticisi.paylasilan
    @State private var giristeBaslat = GiristeBaslat.etkin
    private let duraklatmaSecenekleri: Bool

    public init(menu: MenuCubugu, duraklatmaSecenekleri: Bool = true) {
        _menu = ObservedObject(wrappedValue: menu)
        self.duraklatmaSecenekleri = duraklatmaSecenekleri
    }

    public var body: some View {
        Section {
            Toggle("Girişte başlat", isOn: $giristeBaslat)
                .onChange(of: giristeBaslat) { _, yeni in
                    if !GiristeBaslat.ayarla(yeni) { giristeBaslat = GiristeBaslat.etkin }
                }
            Toggle("Menü çubuğunda simgeyi göster", isOn: $menu.simgeGorunur)
            if duraklatmaSecenekleri {
                Toggle("Pilde çalışırken duraklat", isOn: $duraklatma.pildeDuraklat)
                Toggle("Düşük Güç Modu'nda duraklat", isOn: $duraklatma.dusukGuctaDuraklat)
            }
        } header: {
            Text("Genel")
        } footer: {
            if !menu.simgeGorunur {
                Text("Simge gizliyken ayarlara ulaşmak için uygulamayı Uygulamalar klasöründen yeniden aç.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
        }
        .onAppear { giristeBaslat = GiristeBaslat.etkin }
    }
}

/// Basit onay ve bilgi pencereleri.
@MainActor
public enum Uyari {
    public struct Sonuc {
        /// Basılan düğmenin sırası (0'dan başlar).
        public let secim: Int
        /// "Tekrar sorma" kutusu işaretlendi mi?
        public let bastir: Bool
    }

    @discardableResult
    public static func sor(
        baslik: String,
        mesaj: String,
        dugmeler: [String],
        stil: NSAlert.Style = .informational,
        bastirmaMetni: String? = nil
    ) -> Sonuc {
        NSApp.activate(ignoringOtherApps: true)
        let uyari = NSAlert()
        uyari.alertStyle = stil
        uyari.messageText = baslik
        uyari.informativeText = mesaj
        for dugme in dugmeler { uyari.addButton(withTitle: dugme) }
        if let bastirmaMetni {
            uyari.showsSuppressionButton = true
            uyari.suppressionButton?.title = bastirmaMetni
        }
        let yanit = uyari.runModal()
        let secim = yanit.rawValue - NSApplication.ModalResponse.alertFirstButtonReturn.rawValue
        return Sonuc(secim: secim, bastir: uyari.suppressionButton?.state == .on)
    }

    public static func bilgi(baslik: String, mesaj: String) {
        sor(baslik: baslik, mesaj: mesaj, dugmeler: ["Tamam"])
    }
}
