function varargout = fitting_multiplier_chisholm(x, rho_liquid, rho_gas, b)
% FITTING_MULTIPLIER_CHISHOLM Call the C library.
% Usage: result = ricemath.fluidtwophase.fitting_multiplier_chisholm(x, rho_liquid, rho_gas, b)
% Input x: real broadcastable array; unitless.
% Input rho_liquid: real broadcastable array; kg/m^3.
% Input rho_gas: real broadcastable array; kg/m^3.
% Input b: real broadcastable array; unitless.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('fitting_multiplier_chisholm', x, rho_liquid, rho_gas, b);
end
