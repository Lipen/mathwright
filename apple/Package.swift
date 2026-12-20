// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "Mathwright",
    platforms: [
        .macOS(.v12),
        .iOS(.v15),
    ],
    products: [
        .library(name: "Mathwright", targets: ["Mathwright"]),
    ],
    targets: [
        .binaryTarget(
            name: "CMathwrightFFI",
            path: "Artifacts/MathwrightFFI.xcframework"
        ),
        .target(
            name: "Mathwright",
            dependencies: ["CMathwrightFFI"],
            path: "Sources/Mathwright"
        ),
        .testTarget(
            name: "MathwrightTests",
            dependencies: ["Mathwright"],
            path: "Tests/MathwrightTests"
        ),
    ]
)
