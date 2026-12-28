package com.ricemath.fluidtwophase.kotlin

/** The kind of an error that the C library reports. */
typealias ErrorKind = com.ricemath.fluidtwophase.ErrorKind

/** The error that a function throws when the C library rejects an input. */
typealias FluidTwophaseException = com.ricemath.fluidtwophase.FluidTwophaseException

/** An input with its standard deviation, in the unit of the value. */
typealias Measured = com.ricemath.fluidtwophase.Measured

/** The result of an uncertain function: value, standard deviation, gradient and warnings. */
typealias MeasuredResult = com.ricemath.fluidtwophase.MeasuredResult

/** The densities and viscosities of the liquid and the gas, in the `Double` form. */
typealias Phases = com.ricemath.fluidtwophase.Phases

/** The densities and viscosities of the liquid and the gas, in the `Float` form. */
typealias PhasesF32 = com.ricemath.fluidtwophase.PhasesF32

/** A note of an uncertain result, with the name of the input that it is about. */
typealias Warning = com.ricemath.fluidtwophase.Warning

/**
 * Makes an input with a standard deviation.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation, in the unit of the value; 0.0 when the value is exact
 * @return the measured input
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)
