import { readFile } from 'node:fs/promises';
import { load, FluidTwophaseError } from './fluid-twophase.js';

const module = await load(await readFile(process.argv[2]));
// Illustrative SI properties: kg/m^3 for density and Pa s for viscosity.
const phases = [1000, 1.2, 1e-3, 1e-5];
console.log('homogeneousVoidFraction:', module.f64.homogeneousVoidFraction(0.3, phases));
console.log('ziviVoidFraction:', module.f32.ziviVoidFraction(0.3, phases));
console.log('lockhartMartinelliGradient:', module.f64.lockhartMartinelliGradient(100, 10, 20));
console.log('hydrostaticGradient:', module.f64.hydrostaticGradient(0.8, phases, 9.81, 1));
console.log('superficialGasVelocity:', module.f64.superficialGasVelocity(0.3, phases, 100));
try {
  module.f64.homogeneousVoidFraction(2, phases);
  throw new Error('expected an invalid quality error');
} catch (error) {
  if (!(error instanceof FluidTwophaseError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
