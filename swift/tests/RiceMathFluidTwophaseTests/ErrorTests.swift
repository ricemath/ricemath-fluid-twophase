import RiceMathFluidTwophase
import XCTest

final class ErrorTests: XCTestCase {
    func testBadQualityNamesTheInput() throws {
        let water = try phasesNew(rhoLiquid: 1000.0, rhoGas: 1.0, muLiquid: 1.0e-3, muGas: 1.0e-5)
        XCTAssertThrowsError(try homogeneousVoidFraction(x: 2.0, phases: water)) { error in
            guard let e = error as? FluidTwophaseError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.inputPosition, 0)
            XCTAssertEqual(e.field, "x")
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testBadPhasesNamesTheField() {
        XCTAssertThrowsError(
            try phasesNew(rhoLiquid: 1.0, rhoGas: 1000.0, muLiquid: 1.0e-3, muGas: 1.0e-5)
        ) { error in
            guard let e = error as? FluidTwophaseError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.inputPosition, 1)
            XCTAssertEqual(e.field, "rho_gas")
        }
    }

    func testFloatFormThrowsToo() throws {
        let water = try phasesNew(rhoLiquid: Float(1000), rhoGas: Float(1), muLiquid: Float(0.001), muGas: Float(0.00001))
        XCTAssertThrowsError(try homogeneousVoidFraction(x: Float(2), phases: water))
    }

    func testPropagateCountIsChecked() {
        XCTAssertThrowsError(try homogeneousVoidFractionPropagate(values: [0.5], stdDevs: [0.1])) { error in
            guard let e = error as? FluidTwophaseError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "values")
        }
    }

    func testKindNamesAndVersion() {
        XCTAssertEqual(ErrorKind.invalidInput.name, "invalid_input")
        XCTAssertFalse(version().isEmpty)
    }
}
