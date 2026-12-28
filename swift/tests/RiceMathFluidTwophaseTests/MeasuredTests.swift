import RiceMathFluidTwophase
import XCTest

final class MeasuredTests: XCTestCase {
    func testMeasuredValueHasThePlainBits() throws {
        let plain = try thomVoidFraction(x: 0.3, gamma: 0.5)
        let measured = try thomVoidFraction(x: Measured(0.3, 0.003), gamma: Measured(0.5, 0.005))
        XCTAssertEqual(measured.value.bitPattern, plain.bitPattern)
        XCTAssertGreaterThan(measured.stdDev, 0)
        XCTAssertEqual(measured.note, 0)
        XCTAssertEqual(measured.noteText, "")
    }

    func testPropagateAgreesWithMeasured() throws {
        let measured = try thomVoidFraction(x: Measured(0.3, 0.003), gamma: Measured(0.5, 0.005))
        let r = try thomVoidFractionPropagate(values: [0.3, 0.5], stdDevs: [0.003, 0.005], gradient: true)
        XCTAssertEqual(r.value.bitPattern, measured.value.bitPattern)
        XCTAssertEqual(r.stdDev.bitPattern, measured.stdDev.bitPattern)
        XCTAssertEqual(r.gradient?.count, 2)
    }

    func testBadStdDevThrows() {
        XCTAssertThrowsError(try thomVoidFraction(x: Measured(0.3, -1), gamma: Measured(0.5, 0.005)))
    }
}
