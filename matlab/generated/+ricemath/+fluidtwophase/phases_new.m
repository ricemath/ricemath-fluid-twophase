function result = phases_new(rho_liquid, rho_gas, mu_liquid, mu_gas)
% PHASES_NEW Call the C library.
% Usage: result = ricemath.fluidtwophase.phases_new(rho_liquid, rho_gas, mu_liquid, mu_gas)
% Input rho_liquid: real broadcastable array; kg/m^3.
% Input rho_gas: real broadcastable array; kg/m^3.
% Input mu_liquid: real broadcastable array; Pa s.
% Input mu_gas: real broadcastable array; Pa s.
% Output: unitless; numeric array or C-field struct, input shape retained.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('phases_new', rho_liquid, rho_gas, mu_liquid, mu_gas);
end
