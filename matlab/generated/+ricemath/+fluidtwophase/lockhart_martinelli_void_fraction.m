function result = lockhart_martinelli_void_fraction(x, phases)
% LOCKHART_MARTINELLI_VOID_FRACTION Call the C library.
% Usage: result = ricemath.fluidtwophase.lockhart_martinelli_void_fraction(x, phases)
% Input x: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('lockhart_martinelli_void_fraction', x, phases);
end
