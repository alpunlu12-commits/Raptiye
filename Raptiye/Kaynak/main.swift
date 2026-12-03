import AppKit

MainActor.assumeIsolated {
    let uygulama = NSApplication.shared
    let delege = UygulamaDelegesi()
    uygulama.delegate = delege
    uygulama.run()
}
