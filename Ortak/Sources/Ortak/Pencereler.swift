import AppKit

/// Masaüstü uygulamalarının pencerelerinin durabileceği katmanlar.
public enum PencereKatmani {
    /// Duvar kağıdının yerine geçer; masaüstü ikonları üstte kalır.
    case duvarKagidi
    /// Masaüstü ikonlarının üstünde, normal pencerelerin altında.
    /// `sira` aynı katmandaki pencereleri sıralamak içindir (1, 2, 3...).
    case ikonlarinUstu(sira: Int)
    /// Bütün normal pencerelerin üstünde.
    case herSeyinUstu(sira: Int)

    public var seviye: NSWindow.Level {
        switch self {
        case .duvarKagidi:
            return NSWindow.Level(rawValue: Int(CGWindowLevelForKey(.desktopWindow)))
        case .ikonlarinUstu(let sira):
            return NSWindow.Level(rawValue: Int(CGWindowLevelForKey(.desktopIconWindow)) + max(1, sira))
        case .herSeyinUstu(let sira):
            return NSWindow.Level(rawValue: NSWindow.Level.floating.rawValue + max(0, sira))
        }
    }
}

/// Kenarlıksız, şeffaf, bütün masaüstü alanlarında (Spaces) görünen ve
/// Mission Control'de ayrı pencere olarak çıkmayan pencere.
open class MasaustuPenceresi: NSWindow {
    /// Klavye olayı (ör. Esc) alması gerekiyorsa `true` yapılır.
    public var anahtarOlabilir = false

    public init(cerceve: NSRect, katman: PencereKatmani) {
        super.init(contentRect: cerceve, styleMask: [.borderless], backing: .buffered, defer: false)
        isOpaque = false
        backgroundColor = .clear
        hasShadow = false
        level = katman.seviye
        collectionBehavior = [.canJoinAllSpaces, .stationary, .ignoresCycle]
        isReleasedWhenClosed = false
        ignoresMouseEvents = true
        animationBehavior = .none
        isExcludedFromWindowsMenu = true
        // Başka bir uygulamada "Diğerlerini Gizle" (⌥⌘H) denince masaüstü süsleri (duvar kağıdı, halı,
        // kar) kaybolmasın: Dock simgesi olmayan bir uygulamayı geri getirmenin kolay bir yolu yok.
        canHide = false
        setFrame(cerceve, display: false)
    }

    open override var canBecomeKey: Bool { anahtarOlabilir }
    open override var canBecomeMain: Bool { false }

    /// Kenarlıksız pencerenin menü çubuğu ya da Dock yüzünden kaydırılmasını engeller.
    open override func constrainFrameRect(_ frameRect: NSRect, to screen: NSScreen?) -> NSRect {
        frameRect
    }
}

public extension NSScreen {
    /// Ekranın kimliği (CGDirectDisplayID). Ekran takılıp çıkarılsa da aynı kalır.
    var ekranNumarasi: CGDirectDisplayID {
        (deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber)?.uint32Value ?? 0
    }

    /// Dock alttaysa ve görünürse yüksekliği, değilse 0.
    var dockYuksekligi: CGFloat { max(0, visibleFrame.minY - frame.minY) }

    /// Menü çubuğunun yüksekliği.
    var menuCubuguYuksekligi: CGFloat { max(0, frame.maxY - visibleFrame.maxY) }

    static func ekran(numarasi: CGDirectDisplayID) -> NSScreen? {
        screens.first { $0.ekranNumarasi == numarasi }
    }
}
