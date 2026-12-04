function result = nicklin_wilkes_davidson_void_fraction(x, phases, mass_flux, diameter, g)
% NICKLIN_WILKES_DAVIDSON_VOID_FRACTION Call the C library.
% Usage: result = ricemath.fluidtwophase.nicklin_wilkes_davidson_void_fraction(x, phases, mass_flux, diameter, g)
% Input x: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Input diameter: real broadcastable array; m.
% Input g: real broadcastable array; m/s^2.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('nicklin_wilkes_davidson_void_fraction', x, phases, mass_flux, diameter, g);
end
