import AppKit
import Ortak
import SwiftUI

@MainActor
final class UygulamaDelegesi: NSObject, NSApplicationDelegate {
    private var menu: MenuCubugu!
    private var ayarlar: RaptiyeAyarlari!
    private var depo: PanoDeposu!
    private var pano: PanoDenetleyici!
    private var ayarPenceresi: AyarlarPenceresi!

    func applicationDidFinishLaunching(_ notification: Notification) {
        AnaMenu.kur(uygulamaAdi: "Raptiye", cikisBasligi: "Raptiye'den Çık")
        ayarlar = RaptiyeAyarlari()
        depo = PanoDeposu()
        pano = PanoDenetleyici(ayarlar: ayarlar, depo: depo)
        menu = MenuCubugu(tanim: .init(
            ad: "Raptiye", simge: "pin",
            acKapatBasligi: "Panoyu Göster", cikisBasligi: "Raptiye'den Çık"
        ))
        ayarPenceresi = AyarlarPenceresi(baslik: "Raptiye") { [unowned self] in
            AyarlarGorunumu(ayarlar: self.ayarlar, menu: self.menu, kartSayisi: { [weak self] in self?.pano.kartSayisi ?? 0 },
                            hepsiniKaldir: { [weak self] in self?.hepsiniKaldirSor() })
        }
        menu.acKapat = { [weak self] acik in
            guard let self else { return }
            // Menüden açılınca dönüşüm farenin olduğu yerden (menü çubuğundan) yayılır.
            if acik {
                self.pano.goster(animasyonlu: true, nokta: NSEvent.mouseLocation)
            } else {
                self.pano.gizle(animasyonlu: true, nokta: NSEvent.mouseLocation)
            }
        }
        menu.ayarlariAc = { [weak self] in self?.ayarPenceresi.goster() }
        menu.ozelOgeler = { [weak self] in self?.menuOgeleri() ?? [] }
        menu.cekimOgeleri = { [weak self] in self?.cekimOgeleri() ?? [] }
        pano.panoyuAc = { [weak self] in self?.menu.acik = true }
        pano.sonMenuOgeleri = { [weak self] in
            [
                KapanisliMenuOgesi("Ayarlar…") { self?.ayarPenceresi.goster() },
                KapanisliMenuOgesi("Panoyu Kapat") { self?.menu.acik = false },
            ]
        }

        if menu.acik { pano.goster(animasyonlu: true, nokta: nil) }
        #if DEBUG
        testKancasiKur()
        #endif
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        ayarPenceresi.goster()
        return true
    }

    func applicationWillTerminate(_ notification: Notification) {
        pano.duzenlemeyiBitir()
        depo.hemenKaydet()
    }

    // MARK: - Menü

    private func menuOgeleri() -> [NSMenuItem] {
        var ogeler: [NSMenuItem] = [
            KapanisliMenuOgesi("Yeni Not") { [weak self] in self?.pano.yeniNot(nokta: nil) },
            KapanisliMenuOgesi("Takvim As") { [weak self] in self?.pano.takvimEkle(nokta: nil) },
        ]
        if pano.kartSayisi > 0 {
            ogeler.append(KapanisliMenuOgesi("Bütün Kartları Kaldır…") { [weak self] in self?.hepsiniKaldirSor() })
        }
        return ogeler
    }

    private func cekimOgeleri() -> [NSMenuItem] {
        [
            KapanisliMenuOgesi("Örnek Pano Kur") { [weak self] in self?.pano.ornekPanoKur() },
            KapanisliMenuOgesi("Örnek Kartları Kaldır") { [weak self] in self?.pano.hepsiniKaldir(sadeceOrnekler: true) },
            KapanisliMenuOgesi("Takvim Yaprağını Kopar") { [weak self] in self?.pano.takvimYaprakKopar() },
        ]
    }

    private func hepsiniKaldirSor() {
        guard pano.kartSayisi > 0 else { return }
        let yanit = Uyari.sor(
            baslik: "Panodaki bütün kartlar kaldırılsın mı?",
            mesaj: "Notlar silinir. Dosyalarına dokunulmaz; sadece panodaki kartları kalkar.",
            dugmeler: ["Hepsini Kaldır", "Vazgeç"],
            stil: .warning
        )
        if yanit.secim == 0 {
            if !menu.acik { menu.acik = true }
            pano.hepsiniKaldir(sadeceOrnekler: false)
        }
    }

    #if DEBUG
    /// Sadece Debug derlemesinde: testler menüye tıklamadan uygulamayı sürebilsin diye. Ayırıcı "|".
    /// Örnekler: ac, kapat, tur|buzdolabi, malzeme|ip|x|y, tutucu|no|ip, stil|no|baski, boyut|no|1.4, oran|no|en|boy, doku|ince,
    /// not|metin|x|y, birak|/yol ya da https://… ya da yazı|x|y[|cep], tasi|no|dx|dy,
    /// sok|no, duzenle|no, yaz|metin, bitir, ornek, ornekKaldir, temizle, ton|koyu, cep, durum
    private func testKancasiKur() {
        DistributedNotificationCenter.default().addObserver(
            forName: Notification.Name("com.eglencelimasaustu.raptiye.test"), object: nil, queue: .main
        ) { [weak self] bildirim in
            MainActor.assumeIsolated {
                guard let self, let komut = bildirim.object as? String else { return }
                let p = komut.components(separatedBy: "|")
                func sayi(_ i: Int) -> CGFloat { i < p.count ? CGFloat(Double(p[i]) ?? 0) : 0 }
                switch p.first {
                case "ac": self.menu.acik = true
                case "kapat": self.menu.acik = false
                case "not":
                    var o = PanoOgesi(tur: .not, x: sayi(2), y: sayi(3))
                    o.metin = p.count > 1 ? p[1].replacingOccurrences(of: "\\n", with: "\n") : ""
                    self.pano.ekle(o)
                case "birak":
                    let pb = NSPasteboard(name: NSPasteboard.Name("raptiye.test"))
                    pb.clearContents()
                    let deger = p.count > 1 ? p[1] : ""
                    if deger.hasPrefix("/") {
                        pb.writeObjects([URL(fileURLWithPath: deger) as NSURL])
                    } else if deger.hasPrefix("http"), let url = URL(string: deger) {
                        pb.writeObjects([url as NSURL])
                    } else {
                        pb.setString(deger, forType: .string)
                    }
                    self.pano.iceriAl(pb, nokta: CGPoint(x: sayi(2), y: sayi(3)), cep: p.count > 4)
                case "tasi": self.pano.testKart(Int(sayi(1)))?.testSurukle(dx: sayi(2), dy: sayi(3))
                case "sok": if let k = self.pano.testKart(Int(sayi(1))) { self.pano.kaldir(k, animasyonlu: true) }
                case "duzenle": self.pano.testKart(Int(sayi(1)))?.duzenlemeyeBasla()
                case "yaz": self.pano.kartlar.first(where: \.duzenleniyor)?.testYaz(p.count > 1 ? p[1].replacingOccurrences(of: "\\n", with: "\n") : "")
                case "bitir": self.pano.duzenlemeyiBitir()
                case "yeniNot": self.pano.yeniNot(nokta: p.count > 2 ? CGPoint(x: sayi(1), y: sayi(2)) : nil)
                case "ornek": self.pano.ornekPanoKur()
                case "ornekKaldir": self.pano.hepsiniKaldir(sadeceOrnekler: true)
                case "temizle": self.pano.hepsiniKaldir(sadeceOrnekler: false)
                case "ton": self.ayarlar.ton = MantarTonu(rawValue: p.count > 1 ? p[1] : "") ?? .dogal
                case "tur": self.ayarlar.tur = PanoTuru(rawValue: p.count > 1 ? p[1] : "") ?? .mantar
                case "cerceve": self.ayarlar.cerceve.toggle()
                case "cep": self.pano.yakalayici.testCepGoster()
                case "malzeme":
                    if let m = Malzeme(rawValue: p.count > 1 ? p[1] : ""), p.count > 3 {
                        let nokta = CGPoint(x: sayi(2), y: sayi(3))
                        if let k = self.pano.kartlar.last(where: { $0.panel.frame.contains(nokta) && $0.gorunum.icerde($0.gorunum.convert($0.panel.convertPoint(fromScreen: nokta), from: nil)) }) {
                            _ = self.pano.malzemeKarta(k, m, nokta: nokta)
                        } else {
                            self.pano.malzemeBirak(m, nokta: nokta)
                        }
                    } else if let m = Malzeme(rawValue: p.count > 1 ? p[1] : "") {
                        self.pano.malzemeTiklandi(m)
                    }
                case "tutucu":
                    if let t = PanoOgesi.Tutucu(rawValue: p.count > 2 ? p[2] : "") { self.pano.testKart(Int(sayi(1)))?.tutucuyuDegistir(t) }
                case "stil":
                    if let st = PanoOgesi.Stil(rawValue: p.count > 2 ? p[2] : ""), let k = self.pano.testKart(Int(sayi(1))) {
                        k.degistir { $0.stil = st; $0.en = nil; $0.boy = nil }
                        k.icerigiYenile()
                    }
                case "boyut": self.pano.testKart(Int(sayi(1)))?.boyutuAyarla(Double(sayi(2)))
                case "kutucuk": self.pano.testKart(Int(sayi(1)))?.testKutucuk(Int(sayi(2)))
                case "ip": self.pano.testIp(Int(sayi(1)), Int(sayi(2)))
                case "takvim": self.pano.takvimEkle(nokta: p.count > 2 ? CGPoint(x: sayi(1), y: sayi(2)) : nil)
                case "kopar": self.pano.takvimYaprakKopar()
                case "oran":
                    if let k = self.pano.testKart(Int(sayi(1))) {
                        k.degistir { $0.en = Double(sayi(2)); $0.boy = Double(sayi(3)) }
                        k.icerigiYenile()
                    }
                case "doku": self.ayarlar.doku = MantarDokusu(rawValue: p.count > 1 ? p[1] : "") ?? .iri
                case "sesler": RaptiyeSesleri.dosyalaraYaz(self.depo.klasor)
                case "ses": self.pano.sesCal(.batma)
                case "ayarlar": self.ayarPenceresi.goster()
                case "durum": self.pano.durumuYaz()
                default: break
                }
            }
        }
    }
    #endif
}
