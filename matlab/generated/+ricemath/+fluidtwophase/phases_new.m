function varargout = phases_new(rho_liquid, rho_gas, mu_liquid, mu_gas)
% PHASES_NEW Call the C library.
% Usage: result = ricemath.fluidtwophase.phases_new(rho_liquid, rho_gas, mu_liquid, mu_gas)
% Input rho_liquid: real broadcastable array; kg/m^3.
% Input rho_gas: real broadcastable array; kg/m^3.
% Input mu_liquid: real broadcastable array; Pa s.
% Input mu_gas: real broadcastable array; Pa s.
% Output: phase struct (kg/m^3, Pa s); shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('phases_new', rho_liquid, rho_gas, mu_liquid, mu_gas);
end
