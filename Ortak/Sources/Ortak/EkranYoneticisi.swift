import AppKit

/// Her ekran için bir pencere tutar. Ekran takılıp çıkarıldığında ya da çözünürlük
/// değiştiğinde (`didChangeScreenParametersNotification`) pencereleri eşitler:
/// yeni ekrana pencere açar, çıkarılan ekranın penceresini kapatır, kalanların boyutunu günceller.
@MainActor
public final class EkranYoneticisi<Pencere: NSWindow> {
    public private(set) var pencereler: [CGDirectDisplayID: Pencere] = [:]

    /// Sadece bazı ekranlarda pencere açılacaksa (ör. yalnızca ana ekran).
    public var ekranSec: ([NSScreen]) -> [NSScreen] = { $0 }
    /// Ekranlar eşitlendikten sonra çağrılır.
    public var esitlendi: (() -> Void)?

    private let olustur: @MainActor (NSScreen) -> Pencere
    private let guncelle: @MainActor (Pencere, NSScreen) -> Void
    private let kaldir: @MainActor (Pencere) -> Void
    private var gozlemci: NSObjectProtocol?
    private var bekleyen: DispatchWorkItem?

    public init(
        olustur: @escaping @MainActor (NSScreen) -> Pencere,
        guncelle: @escaping @MainActor (Pencere, NSScreen) -> Void = { pencere, ekran in
            pencere.setFrame(ekran.frame, display: true)
        },
        kaldir: @escaping @MainActor (Pencere) -> Void = { pencere in
            pencere.orderOut(nil)
            pencere.close()
        }
    ) {
        self.olustur = olustur
        self.guncelle = guncelle
        self.kaldir = kaldir
    }

    public var calisiyor: Bool { gozlemci != nil }

    public func baslat() {
        guard gozlemci == nil else { return }
        gozlemci = NotificationCenter.default.addObserver(
            forName: NSApplication.didChangeScreenParametersNotification,
            object: nil,
            queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.ertele() }
        }
        esitle()
    }

    public func durdur() {
        if let gozlemci { NotificationCenter.default.removeObserver(gozlemci) }
        gozlemci = nil
        bekleyen?.cancel()
        for pencere in pencereler.values { kaldir(pencere) }
        pencereler.removeAll()
    }

    /// Bütün pencereleri kapatıp baştan kurar (ör. katman değiştiğinde).
    public func yenidenKur() {
        for pencere in pencereler.values { kaldir(pencere) }
        pencereler.removeAll()
        esitle()
    }

    public func esitle() {
        let ekranlar = ekranSec(NSScreen.screens)
        let numaralar = Set(ekranlar.map(\.ekranNumarasi))
        for (numara, pencere) in pencereler where !numaralar.contains(numara) {
            kaldir(pencere)
            pencereler[numara] = nil
        }
        for ekran in ekranlar {
            if let pencere = pencereler[ekran.ekranNumarasi] {
                guncelle(pencere, ekran)
            } else {
                pencereler[ekran.ekranNumarasi] = olustur(ekran)
            }
        }
        esitlendi?()
    }

    public func ekran(icin pencere: Pencere) -> NSScreen? {
        guard let numara = pencereler.first(where: { $0.value === pencere })?.key else { return nil }
        return NSScreen.ekran(numarasi: numara)
    }

    /// Ekran değişiklikleri art arda gelir; kısa bir süre bekleyip bir kez eşitler.
    private func ertele() {
        bekleyen?.cancel()
        let gorev = DispatchWorkItem { [weak self] in
            MainActor.assumeIsolated { self?.esitle() }
        }
        bekleyen = gorev
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.4, execute: gorev)
    }
}
