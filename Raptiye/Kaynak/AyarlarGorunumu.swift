import Ortak
import SwiftUI

struct AyarlarGorunumu: View {
    @ObservedObject var ayarlar: RaptiyeAyarlari
    let menu: MenuCubugu
    let kartSayisi: () -> Int
    let hepsiniKaldir: () -> Void

    @State private var sayi = 0

    var body: some View {
        Form {
            Section("Pano") {
                Picker("Pano türü", selection: $ayarlar.tur) {
                    ForEach(PanoTuru.allCases) { Text($0.ad).tag($0) }
                }
                .pickerStyle(.segmented)
                Picker("Renk", selection: $ayarlar.ton) {
                    ForEach(MantarTonu.allCases) { Text(ayarlar.tur.tonAdi($0)).tag($0) }
                }
                .pickerStyle(.segmented)
                if ayarlar.tur == .mantar {
                    Picker("Doku", selection: $ayarlar.doku) {
                        ForEach(MantarDokusu.allCases) { Text($0.ad).tag($0) }
                    }
                    .pickerStyle(.segmented)
                }
                Toggle(ayarlar.tur == .mantar ? "Ahşap çerçeve" : "Kapı kenarı ve kulp", isOn: $ayarlar.cerceve)
                Toggle("Sağ altta malzeme kutusu", isOn: $ayarlar.malzemeKutusu)
                Picker("Takvimde güneş saatleri", selection: $ayarlar.takvimSehri) {
                    ForEach(TakvimSehri.allCases) { Text($0.ad).tag($0) }
                }
                Toggle("Açılırken masaüstü panoya dönüşsün", isOn: $ayarlar.donusum)
            }

            Section {
                Toggle(ayarlar.tur == .mantar ? "Masaüstüne bırakılanları iğnele" : "Masaüstüne bırakılanları yapıştır", isOn: $ayarlar.masaustuneIgnele)
                Toggle("Sürüklerken sağ alt köşede cep göster", isOn: $ayarlar.cep)
                Toggle("⌥ basılıyken boş yere çift tıklayınca yeni not", isOn: $ayarlar.secenekliCiftTik)
                Toggle("\(ayarlar.tur.tutucu) sesi", isOn: $ayarlar.ses)
            } header: {
                Text("İğneleme")
            } footer: {
                Text("Bir dosyayı, fotoğrafı, yazıyı ya da bağlantıyı masaüstüne sürükleyip bırakınca \(ayarlar.tur == .mantar ? "raptiyeyle iğnelenir" : "mıknatısla yapışır"). Bırakırken ⌘ basılı tutarsan Finder'a gider (ör. dosyayı Masaüstü klasörüne taşımak için). Masaüstündeki ikonlar her zamanki gibi taşınır; onları iğnelemek için sağ alt köşedeki cebe bırak.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            Section {
                LabeledContent("Panodaki kartlar", value: "\(sayi)")
                Button("Bütün kartları kaldır…") {
                    hepsiniKaldir()
                    DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { sayi = kartSayisi() }
                }
                .disabled(sayi == 0)
            } header: {
                Text("Kartlar")
            } footer: {
                Text("Raptiye dosyalarını taşımaz ya da silmez: dosya kartı dosyanın olduğu yeri gösterir, çift tıklayınca açar. Tarayıcıdan ya da Fotoğraflar'dan sürüklenen resimlerin birer kopyası Raptiye'nin kendi klasöründe saklanır.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            GenelAyarlarBolumu(menu: menu, duraklatmaSecenekleri: false)
        }
        .formStyle(.grouped)
        .frame(width: 520)
        .onAppear { sayi = kartSayisi() }
    }
}
