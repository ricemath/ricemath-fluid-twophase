import CRiceMathFluidTwophase

/// The kind of an error that the C library reports.
public enum ErrorKind: Int32, Sendable, Equatable, CaseIterable {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
    case unavailable = 6

    /// The name of the kind in the C library, for example `invalid_input`.
    public var name: String {
        String(cString: rm_fluidtwophase_error_kind_name(rawValue))
    }
}

/// An error from the C library.
public struct FluidTwophaseError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The status number of the C call.
    public let status: Int32
    /// The zero-based place of the bad input, or nil when no input is named.
    public let inputPosition: Int?
    /// The name of the bad value, or an empty text.
    public let field: String
    /// A short text from the library.
    public let reason: String
    /// The expected number, when the library gives one.
    public let expected: UInt64?
    /// The number that was found, when the library gives one.
    public let found: UInt64?
    /// The index of the bad item, when the library gives one.
    public let index: UInt64?
    /// The expected real value, when the library gives one.
    public let expectedValue: Double?
    /// The real value that was found, when the library gives one.
    public let foundValue: Double?

    public var description: String {
        "\(kind.name) at input \(inputPosition.map(String.init) ?? "none") (\(field)): \(reason)"
    }

    init(status: Int32, detail: rm_fluidtwophase_error_detail) {
        let code = rm_fluidtwophase_error_kind(status)
        kind = ErrorKind(rawValue: code) ?? .unknownError
        self.status = status
        let place = Int(status >> 8)
        inputPosition = place > 0 ? place - 1 : nil
        field = text(of: detail.field)
        reason = text(of: detail.reason)
        let set = detail.set
        expected = set & 1 != 0 ? detail.expected : nil
        found = set & 2 != 0 ? detail.found : nil
        index = set & 4 != 0 ? detail.index : nil
        expectedValue = set & 8 != 0 ? detail.expected_value : nil
        foundValue = set & 16 != 0 ? detail.found_value : nil
    }

    init(badArgument field: String, position: Int, reason: String) {
        kind = .invalidInput
        status = ErrorKind.invalidInput.rawValue + 256 * Int32(position + 1)
        inputPosition = position
        self.field = field
        self.reason = reason
        expected = nil
        found = nil
        index = nil
        expectedValue = nil
        foundValue = nil
    }
}

private func text<T>(of bytes: T) -> String {
    withUnsafeBytes(of: bytes) { raw in
        String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
    }
}

func check(_ status: Int32, _ detail: rm_fluidtwophase_error_detail) throws {
    if status != 0 {
        throw FluidTwophaseError(status: status, detail: detail)
    }
}

/// The version of the C library.
public func version() -> String {
    String(cString: rm_fluidtwophase_version())
}

/// The text that explains a note number of a result with a standard deviation.
public func noteText(_ note: Int32) -> String {
    String(cString: rm_fluidtwophase_note_text(note))
}

/// The density and viscosity of the liquid and of the gas, in `Double`.
public struct Phases: Sendable, Equatable {
    public var rhoLiquid: Double
    public var rhoGas: Double
    public var muLiquid: Double
    public var muGas: Double

    public init(rhoLiquid: Double, rhoGas: Double, muLiquid: Double, muGas: Double) {
        self.rhoLiquid = rhoLiquid
        self.rhoGas = rhoGas
        self.muLiquid = muLiquid
        self.muGas = muGas
    }

    var c: rm_fluidtwophase_phases {
        rm_fluidtwophase_phases(
            rho_liquid: rhoLiquid, rho_gas: rhoGas, mu_liquid: muLiquid, mu_gas: muGas)
    }

    init(_ c: rm_fluidtwophase_phases) {
        self.init(
            rhoLiquid: c.rho_liquid, rhoGas: c.rho_gas, muLiquid: c.mu_liquid, muGas: c.mu_gas)
    }
}

/// The density and viscosity of the liquid and of the gas, in `Float`.
public struct PhasesF32: Sendable, Equatable {
    public var rhoLiquid: Float
    public var rhoGas: Float
    public var muLiquid: Float
    public var muGas: Float

    public init(rhoLiquid: Float, rhoGas: Float, muLiquid: Float, muGas: Float) {
        self.rhoLiquid = rhoLiquid
        self.rhoGas = rhoGas
        self.muLiquid = muLiquid
        self.muGas = muGas
    }

    var c: rm_fluidtwophase_phases_f32 {
        rm_fluidtwophase_phases_f32(
            rho_liquid: rhoLiquid, rho_gas: rhoGas, mu_liquid: muLiquid, mu_gas: muGas)
    }

    init(_ c: rm_fluidtwophase_phases_f32) {
        self.init(
            rhoLiquid: c.rho_liquid, rhoGas: c.rho_gas, muLiquid: c.mu_liquid, muGas: c.mu_gas)
    }
}

/// A number and its standard deviation, in `Double`.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double

    public init(_ value: Double, _ stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A number and its standard deviation, in `Float`.
public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float

    public init(_ value: Float, _ stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }

    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// The four phase properties, each with a standard deviation, in `Double`.
public struct MeasuredPhases: Sendable, Equatable {
    public var rhoLiquid: Measured
    public var rhoGas: Measured
    public var muLiquid: Measured
    public var muGas: Measured

    public init(rhoLiquid: Measured, rhoGas: Measured, muLiquid: Measured, muGas: Measured) {
        self.rhoLiquid = rhoLiquid
        self.rhoGas = rhoGas
        self.muLiquid = muLiquid
        self.muGas = muGas
    }

    var c: rm_fluid_twophase_phases_u {
        rm_fluid_twophase_phases_u(
            rho_liquid: rhoLiquid.c, rho_gas: rhoGas.c, mu_liquid: muLiquid.c, mu_gas: muGas.c)
    }
}

/// The four phase properties, each with a standard deviation, in `Float`.
public struct MeasuredPhasesF32: Sendable, Equatable {
    public var rhoLiquid: MeasuredF32
    public var rhoGas: MeasuredF32
    public var muLiquid: MeasuredF32
    public var muGas: MeasuredF32

    public init(
        rhoLiquid: MeasuredF32, rhoGas: MeasuredF32, muLiquid: MeasuredF32, muGas: MeasuredF32
    ) {
        self.rhoLiquid = rhoLiquid
        self.rhoGas = rhoGas
        self.muLiquid = muLiquid
        self.muGas = muGas
    }

    var c: rm_fluid_twophase_phases_f32_u {
        rm_fluid_twophase_phases_f32_u(
            rho_liquid: rhoLiquid.c, rho_gas: rhoGas.c, mu_liquid: muLiquid.c, mu_gas: muGas.c)
    }
}

/// A result with a standard deviation and a note, in `Double`.
public struct MeasuredResult: Sendable, Equatable {
    /// The value.
    public let value: Double
    /// The standard deviation of the value.
    public let stdDev: Double
    /// The note number: 0 means nothing to report.
    public let note: Int32
    /// The text of the note, or an empty text when there is no note.
    public var noteText: String { note == 0 ? "" : RiceMathFluidTwophase.noteText(note) }

    init(_ c: rm_measured_out) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }
}

/// A result with a standard deviation and a note, in `Float`.
public struct MeasuredResultF32: Sendable, Equatable {
    /// The value.
    public let value: Float
    /// The standard deviation of the value.
    public let stdDev: Float
    /// The note number: 0 means nothing to report.
    public let note: Int32
    /// The text of the note, or an empty text when there is no note.
    public var noteText: String { note == 0 ? "" : RiceMathFluidTwophase.noteText(note) }

    init(_ c: rm_measured_out_f32) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }
}

/// The result of a `...Propagate` call.
public struct Propagated<T: BinaryFloatingPoint & Sendable>: Sendable {
    /// The value.
    public let value: T
    /// The standard deviation of the value.
    public let stdDev: T
    /// The note number: 0 means nothing to report.
    public let note: Int32
    /// The partial derivatives by input, or nil when you did not ask for them.
    public let gradient: [T]?
    /// The text of the note, or an empty text when there is no note.
    public var noteText: String { note == 0 ? "" : RiceMathFluidTwophase.noteText(note) }
}

private func withCorr<T, R>(_ corr: [T]?, _ body: (UnsafePointer<T>?) -> R) -> R {
    guard let corr else { return body(nil) }
    return corr.withUnsafeBufferPointer { body($0.baseAddress) }
}

typealias PropagateCall<T> = (
    UnsafePointer<T>, UnsafePointer<T>, UnsafePointer<T>?, UnsafeMutablePointer<T>,
    UnsafeMutablePointer<T>, UnsafeMutablePointer<Int32>, UnsafeMutablePointer<T>?,
    UnsafeMutablePointer<rm_fluidtwophase_error_detail>
) -> Int32

func propagateCall<T: BinaryFloatingPoint & Sendable>(
    _ values: [T], _ stdDevs: [T], _ corr: [T]?, _ count: Int, _ gradient: Bool,
    _ call: PropagateCall<T>
) throws -> Propagated<T> {
    guard values.count == count else {
        throw FluidTwophaseError(
            badArgument: "values", position: 0, reason: "values needs \(count) numbers")
    }
    guard stdDevs.count == count else {
        throw FluidTwophaseError(
            badArgument: "std_devs", position: 1, reason: "stdDevs needs \(count) numbers")
    }
    if let corr, corr.count != count * count {
        throw FluidTwophaseError(
            badArgument: "corr", position: 2, reason: "corr needs \(count * count) numbers")
    }
    var value = T.zero
    var stdDev = T.zero
    var note: Int32 = 0
    var grad = [T](repeating: .zero, count: gradient ? count : 0)
    var detail = rm_fluidtwophase_error_detail()
    let status = values.withUnsafeBufferPointer { v in
        stdDevs.withUnsafeBufferPointer { s in
            withCorr(corr) { c in
                grad.withUnsafeMutableBufferPointer { g in
                    call(
                        v.baseAddress!, s.baseAddress!, c, &value, &stdDev, &note,
                        gradient ? g.baseAddress : nil, &detail)
                }
            }
        }
    }
    try check(status, detail)
    return Propagated(value: value, stdDev: stdDev, note: note, gradient: gradient ? grad : nil)
}
