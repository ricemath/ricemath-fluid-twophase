function result = void_weighted_density(alpha, phases)
% VOID_WEIGHTED_DENSITY Call the C library.
% Usage: result = ricemath.fluidtwophase.void_weighted_density(alpha, phases)
% Input alpha: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Output: kg/m^3 numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('void_weighted_density', alpha, phases);
end
