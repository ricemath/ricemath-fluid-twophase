package com.ricemath.fluidtwophase;

/**
 * The density and the viscosity of the liquid and of the gas, as {@code double}.
 *
 * @param rhoLiquid the density of the liquid, in kg/m3
 * @param rhoGas the density of the gas, in kg/m3
 * @param muLiquid the dynamic viscosity of the liquid, in Pa s
 * @param muGas the dynamic viscosity of the gas, in Pa s
 */
public record Phases(double rhoLiquid, double rhoGas, double muLiquid, double muGas) {
}
