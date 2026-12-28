// swift-tools-version: 6.0
import PackageDescription

let package = Package(
    name: "RiceMathFluidTwophase",
    products: [
        .library(name: "RiceMathFluidTwophase", targets: ["RiceMathFluidTwophase"]),
        .executable(name: "RiceMathFluidTwophaseExample", targets: ["RiceMathFluidTwophaseExample"]),
    ],
    targets: [
        .systemLibrary(name: "CRiceMathFluidTwophase", path: "Sources/CRiceMathFluidTwophase"),
        .target(name: "RiceMathFluidTwophase", dependencies: ["CRiceMathFluidTwophase"]),
        .executableTarget(
            name: "RiceMathFluidTwophaseExample",
            dependencies: ["RiceMathFluidTwophase"]
        ),
        .testTarget(
            name: "RiceMathFluidTwophaseTests",
            dependencies: ["RiceMathFluidTwophase"],
            path: "tests/RiceMathFluidTwophaseTests"
        ),
    ],
    swiftLanguageModes: [.v6]
)
