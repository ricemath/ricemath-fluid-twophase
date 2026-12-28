import Dispatch
import Foundation
import RiceMathFluidTwophase
import XCTest

private final class Results: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [Double] = []
    private var errors = 0

    func add(_ value: Double) {
        lock.lock()
        values.append(value)
        lock.unlock()
    }

    func fail() {
        lock.lock()
        errors += 1
        lock.unlock()
    }

    var snapshot: ([Double], Int) {
        lock.lock()
        defer { lock.unlock() }
        return (values, errors)
    }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameBits() throws {
        let water = try phasesNew(rhoLiquid: 1000.0, rhoGas: 1.0, muLiquid: 1.0e-3, muGas: 1.0e-5)
        let want = try homogeneousVoidFraction(x: 0.5, phases: water)
        let results = Results()
        let group = DispatchGroup()
        for _ in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                for _ in 0..<2000 {
                    do {
                        results.add(try homogeneousVoidFraction(x: 0.5, phases: water))
                        _ = try homogeneousVoidFraction(x: 2.0, phases: water)
                        results.fail()
                    } catch {
                        continue
                    }
                }
                group.leave()
            }
        }
        group.wait()
        let (values, errors) = results.snapshot
        XCTAssertEqual(values.count, 8000)
        XCTAssertEqual(errors, 0)
        XCTAssertTrue(values.allSatisfy { $0.bitPattern == want.bitPattern })
    }
}
