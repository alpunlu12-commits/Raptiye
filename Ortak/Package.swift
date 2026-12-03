// swift-tools-version: 5.9
import PackageDescription

// Dört macOS uygulamasının paylaştığı küçük çekirdek:
// pencere katmanları, ekran yönetimi, duraklatma, menü çubuğu, ayarlar penceresi.
let package = Package(
    name: "Ortak",
    platforms: [.macOS(.v14)],
    products: [
        .library(name: "Ortak", targets: ["Ortak"])
    ],
    targets: [
        .target(name: "Ortak", path: "Sources/Ortak")
    ]
)
