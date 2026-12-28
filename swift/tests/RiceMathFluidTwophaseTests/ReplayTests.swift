import Foundation
import RiceMathFluidTwophase
import XCTest

/// Replays the native result stream that the Java tests replay. Results must agree bit for bit.
final class ReplayTests: XCTestCase {
    func real(_ bits: Substring) throws -> Double {
        guard let value = UInt64(bits, radix: 16) else {
            throw ReplayError(description: "bad number \(bits)")
        }
        return Double(bitPattern: value)
    }

    /// Returns nil when the row agrees, else the difference.
    func compare(_ c: [Substring]) throws -> String? {
        let single = c[1] == "f32"
        guard let id = Int(c[2]), id < replayNames.count else { return "bad function number" }
        let name = replayNames[id]
        let input = try c[4].split(separator: " ").map(real)
        let status = Int64(c[6]) ?? -1
        let field = c[7] == "-" ? "" : String(c[7])
        var result: Double?
        var resultF32: Float?
        var failure: FluidTwophaseError?
        do {
            if single {
                resultF32 = try replayFloat(name, input)
            } else {
                result = try replayDouble(name, input)
            }
        } catch let error as FluidTwophaseError {
            failure = error
        }
        if single ? resultF32 == nil && failure == nil : result == nil && failure == nil {
            return "no function \(name) in the package"
        }
        if status != 0 {
            guard let error = failure else { return "want an error, got a result" }
            let want = Int(status >> 8) - 1
            if error.kind.rawValue != Int32(status & 0xff) || (error.inputPosition ?? -1) != want
                || error.field != field
            {
                return "want status \(status) field \(field), got \(error.kind) \(String(describing: error.inputPosition)) \(error.field)"
            }
            return nil
        }
        if let error = failure { return "unexpected error \(error)" }
        if c[5] == "-" { return nil }
        let expected = try real(c[5])
        if single {
            return resultF32?.bitPattern == Float(expected).bitPattern ? nil : "f32 result bits differ"
        }
        return result?.bitPattern == expected.bitPattern ? nil : "f64 result bits differ: \(String(describing: result)) vs \(expected)"
    }

    func testReplayAgreesWithTheNativeStream() throws {
        let path = ProcessInfo.processInfo.environment["RICEMATH_FLUID_TWOPHASE_RESULTS"] ?? ""
        XCTAssertFalse(path.isEmpty, "RICEMATH_FLUID_TWOPHASE_RESULTS names the results file")
        let text = try readText(URL(fileURLWithPath: path))
        var rows = 0
        var end = -1
        var differences = 0
        var seen = [[Bool]](repeating: [Bool](repeating: false, count: replayNames.count), count: 2)
        for line in text.split(separator: "\n", omittingEmptySubsequences: true) {
            if line.hasPrefix("END ") {
                end = Int(line.dropFirst(4).trimmingCharacters(in: .whitespaces)) ?? -1
                continue
            }
            let c = line.split(separator: "\t", omittingEmptySubsequences: false)
            guard c.count == 8, c[0] == "R", let id = Int(c[2]) else {
                XCTFail("a result line has eight columns: \(line)")
                continue
            }
            rows += 1
            seen[c[1] == "f32" ? 1 : 0][id] = true
            if let problem = try compare(c) {
                differences += 1
                if differences <= 10 { print("\(c[3]) \(c[1]) \(replayNames[id]): \(problem)") }
            }
        }
        XCTAssertGreaterThan(rows, 0, "the stream has result lines")
        XCTAssertEqual(rows, end, "the row count equals END")
        XCTAssertEqual(differences, 0, "rows differ from the native results")
        for precision in 0..<2 {
            for id in 0..<replayNames.count {
                XCTAssertTrue(seen[precision][id], "precision \(precision) covers \(replayNames[id])")
            }
        }
        print("replayed \(rows) rows")
    }

    /// A function of the package that the stream does not cover is named here, and it is no failure.
    func testFunctionsWithNoReplayDataAreNamed() throws {
        let probe = [Double](repeating: 0.5, count: 12)
        let known = Set(replayNames)
        let candidates = try headerNames().filter { !known.contains($0) }
        for name in candidates {
            _ = probe
            print("no replay data: \(name): the native stream has no function number for it")
        }
    }

    func headerNames() throws -> [String] {
        let url = repositoryRoot.appendingPathComponent("capi/include/ricemath_fluidtwophase.h")
        let text = try readText(url)
        var names: [String] = []
        for line in text.split(separator: "\n") where line.hasPrefix("int32_t rm_fluidtwophase_") {
            var name = line.dropFirst("int32_t rm_fluidtwophase_".count).prefix { $0 != "(" }
            if name.hasSuffix("_f32") { continue }
            if name == "error_kind" || name == "phases_new" { continue }
            name = Substring(name.split(separator: "_").enumerated().map {
                $0.offset == 0 ? String($0.element) : $0.element.prefix(1).uppercased() + $0.element.dropFirst()
            }.joined())
            names.append(String(name))
        }
        return names
    }
}
