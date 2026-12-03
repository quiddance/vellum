// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "VellumView",
    platforms: [.macOS(.v14), .iOS(.v17)],
    products: [.library(name: "VellumView", targets: ["VellumView"])],
    targets: [.target(name: "VellumView", path: "adapters/swift")]
)
