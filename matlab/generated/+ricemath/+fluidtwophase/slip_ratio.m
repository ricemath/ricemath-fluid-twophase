function result = slip_ratio(x, alpha, phases)
% SLIP_RATIO Call the C library.
% Usage: result = ricemath.fluidtwophase.slip_ratio(x, alpha, phases)
% Input x: real broadcastable array; unitless.
% Input alpha: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('slip_ratio', x, alpha, phases);
end
