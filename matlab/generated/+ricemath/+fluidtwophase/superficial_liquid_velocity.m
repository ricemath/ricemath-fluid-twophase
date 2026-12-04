function result = superficial_liquid_velocity(x, phases, mass_flux)
% SUPERFICIAL_LIQUID_VELOCITY Call the C library.
% Usage: result = ricemath.fluidtwophase.superficial_liquid_velocity(x, phases, mass_flux)
% Input x: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Output: m/s numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('superficial_liquid_velocity', x, phases, mass_flux);
end
