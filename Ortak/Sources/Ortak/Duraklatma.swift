import AppKit
import Combine
import IOKit.ps

/// Animasyonların ne zaman durması gerektiğine karar verir:
/// ekran kilidi, ekran ya da sistem uykusu, ekran koruyucu, kullanıcı değiştirme,
/// Düşük Güç Modu (ayara bağlı, varsayılan açık) ve pil (ayara bağlı, varsayılan kapalı).
@MainActor
public final class DuraklatmaYoneticisi: ObservableObject {
    public static let paylasilan = DuraklatmaYoneticisi()

    public enum Neden: String, CaseIterable {
        case ekranKilitli, ekranUyuyor, sistemUyuyor, ekranKoruyucu, oturumPasif, pilde, dusukGuc
    }

    @Published public private(set) var nedenler: Set<Neden> = []
    public var duraklatilmali: Bool { !nedenler.isEmpty }

    @Published public var pildeDuraklat: Bool {
        didSet {
            UserDefaults.standard.set(pildeDuraklat, forKey: Anahtar.pilde)
            gucuOku()
        }
    }

    @Published public var dusukGuctaDuraklat: Bool {
        didSet {
            UserDefaults.standard.set(dusukGuctaDuraklat, forKey: Anahtar.dusukGuc)
            gucuOku()
        }
    }

    /// Duraklatma durumu her değiştiğinde `true` (dur) ya da `false` (devam) yayınlar.
    ///
    /// Bir sonraki ana kuyruk turunda iletilir: `@Published` değeri değişmeden hemen önce
    /// (willSet) yayın yapar; abone o anda `duraklatilmali`yı okursa eski değeri görürdü
    /// (ekran kilitlenince devam eder, açılınca dururdu).
    public var yayin: AnyPublisher<Bool, Never> {
        $nedenler.map { !$0.isEmpty }.removeDuplicates().receive(on: DispatchQueue.main).eraseToAnyPublisher()
    }

    /// Pil / adaptör değişince yayınlar (ör. Lapa pille çalışırken kare hızını düşürür).
    /// `yayin` gibi bir sonraki ana kuyruk turunda iletilir.
    public var gucKaynagiYayini: AnyPublisher<Bool, Never> {
        $pildeCalisiyor.removeDuplicates().dropFirst().receive(on: DispatchQueue.main).eraseToAnyPublisher()
    }

    private enum Anahtar {
        static let pilde = "ortak.pildeDuraklat"
        static let dusukGuc = "ortak.dusukGuctaDuraklat"
    }

    private var gozlemciler: [(NotificationCenter, NSObjectProtocol)] = []
    private var gucKaynagi: CFRunLoopSource?

    private init() {
        let varsayilan = UserDefaults.standard
        pildeDuraklat = varsayilan.object(forKey: Anahtar.pilde) as? Bool ?? false
        dusukGuctaDuraklat = varsayilan.object(forKey: Anahtar.dusukGuc) as? Bool ?? true
        izlemeyeBasla()
    }

    private func izlemeyeBasla() {
        let calisma = NSWorkspace.shared.notificationCenter
        ekle(calisma, NSWorkspace.screensDidSleepNotification) { $0.ayarla(.ekranUyuyor, true) }
        ekle(calisma, NSWorkspace.screensDidWakeNotification) { $0.ayarla(.ekranUyuyor, false) }
        ekle(calisma, NSWorkspace.willSleepNotification) { $0.ayarla(.sistemUyuyor, true) }
        ekle(calisma, NSWorkspace.didWakeNotification) { $0.ayarla(.sistemUyuyor, false) }
        ekle(calisma, NSWorkspace.sessionDidResignActiveNotification) { $0.ayarla(.oturumPasif, true) }
        ekle(calisma, NSWorkspace.sessionDidBecomeActiveNotification) { $0.ayarla(.oturumPasif, false) }

        let dagitik = DistributedNotificationCenter.default()
        ekle(dagitik, Notification.Name("com.apple.screenIsLocked")) { $0.ayarla(.ekranKilitli, true) }
        ekle(dagitik, Notification.Name("com.apple.screenIsUnlocked")) { $0.ayarla(.ekranKilitli, false) }
        ekle(dagitik, Notification.Name("com.apple.screensaver.didstart")) { $0.ayarla(.ekranKoruyucu, true) }
        ekle(dagitik, Notification.Name("com.apple.screensaver.didstop")) { $0.ayarla(.ekranKoruyucu, false) }

        ekle(NotificationCenter.default, Notification.Name.NSProcessInfoPowerStateDidChange) { $0.gucuOku() }

        // Güç kaynağı (pil / adaptör) değişince IOKit haber verir.
        let baglam = Unmanaged.passUnretained(self).toOpaque()
        let geriCagir: IOPowerSourceCallbackType = { baglam in
            guard let baglam else { return }
            let yonetici = Unmanaged<DuraklatmaYoneticisi>.fromOpaque(baglam).takeUnretainedValue()
            MainActor.assumeIsolated { yonetici.gucuOku() }
        }
        if let kaynak = IOPSNotificationCreateRunLoopSource(geriCagir, baglam)?.takeRetainedValue() {
            CFRunLoopAddSource(CFRunLoopGetMain(), kaynak, .defaultMode)
            gucKaynagi = kaynak
        }
        // Ekran zaten kilitliyken açıldıysak (ör. başka bir uygulama ya da betik başlattı) "kilitlendi"
        // bildirimi hiç gelmez: şimdiki durumu oku.
        if let oturum = CGSessionCopyCurrentDictionary() as? [String: Any],
           (oturum["CGSSessionScreenIsLocked"] as? NSNumber)?.boolValue == true {
            ayarla(.ekranKilitli, true)
        }
        gucuOku()
    }

    private func ekle(
        _ merkez: NotificationCenter,
        _ ad: Notification.Name,
        _ islem: @escaping (DuraklatmaYoneticisi) -> Void
    ) {
        let gozlemci = merkez.addObserver(forName: ad, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated {
                guard let self else { return }
                islem(self)
            }
        }
        gozlemciler.append((merkez, gozlemci))
    }

    /// Şu an pille mi çalışıyoruz? Güç kaynağı değişince IOKit bildirimiyle güncellenir.
    @Published public private(set) var pildeCalisiyor = false

    private static func pilleMi() -> Bool {
        guard let bilgi = IOPSCopyPowerSourcesInfo()?.takeRetainedValue(),
              let tur = IOPSGetProvidingPowerSourceType(bilgi)?.takeUnretainedValue()
        else { return false }
        return (tur as String) == kIOPSBatteryPowerValue
    }

    private func gucuOku() {
        let pil = Self.pilleMi()
        if pil != pildeCalisiyor { pildeCalisiyor = pil }
        ayarla(.pilde, pildeDuraklat && pil)
        ayarla(.dusukGuc, dusukGuctaDuraklat && ProcessInfo.processInfo.isLowPowerModeEnabled)
    }

    private func ayarla(_ neden: Neden, _ aktif: Bool) {
        guard nedenler.contains(neden) != aktif else { return }
        if aktif { nedenler.insert(neden) } else { nedenler.remove(neden) }
    }
}
