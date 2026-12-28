import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// Each function name in the two C headers.
    func headerFunctions() throws -> [String] {
        var names: [String] = []
        for file in ["ricemath_fluidtwophase.h", "ricemath_fluid_twophase_uncertain.h"] {
            let url = repositoryRoot.appendingPathComponent("capi/include/" + file)
            let text = try readText(url)
            let regex = try NSRegularExpression(
                pattern: "^(?:const char \\*|int32_t )(rm_\\w+)\\(", options: [.anchorsMatchLines])
            let whole = NSRange(text.startIndex..., in: text)
            for match in regex.matches(in: text, range: whole) {
                if let range = Range(match.range(at: 1), in: text) {
                    names.append(String(text[range]))
                }
            }
        }
        return names
    }

    func wrapperText() throws -> String {
        let folder = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathFluidTwophase")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
        return try files.filter { $0.hasSuffix(".swift") }.sorted()
            .map { try readText(folder.appendingPathComponent($0)) }.joined(separator: "\n")
    }

    func reasons() throws -> [String: String] {
        let url = repositoryRoot.appendingPathComponent("swift/not-in-this-package.tsv")
        var out: [String: String] = [:]
        for line in try readText(url).split(separator: "\n") {
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "a line of the list has a function, a tab and a reason")
            if parts.count == 2 && !parts[1].isEmpty { out[parts[0]] = parts[1] }
        }
        return out
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctions()
        XCTAssertFalse(names.isEmpty, "the headers have functions")
        let wrapper = try wrapperText()
        let reasons = try reasons()
        var missing: [String] = []
        for name in names where !wrapper.contains(name + "(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertEqual(missing, [], "functions with no Swift call and no line in not-in-this-package.tsv")
        for name in reasons.keys {
            XCTAssertTrue(names.contains(name), "\(name) in not-in-this-package.tsv is not in the headers")
        }
    }
}
