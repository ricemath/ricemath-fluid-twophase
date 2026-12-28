import Foundation
import RiceMathFluidTwophase

/// The root of the repository, found from this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

struct ReplayError: Error, CustomStringConvertible {
    let description: String
}

func need(_ a: [Double], _ count: Int) throws {
    if a.count != count {
        throw ReplayError(description: "want \(count) arguments, got \(a.count)")
    }
}

func readText(_ url: URL) throws -> String {
    try String(contentsOf: url, encoding: .utf8)
}
