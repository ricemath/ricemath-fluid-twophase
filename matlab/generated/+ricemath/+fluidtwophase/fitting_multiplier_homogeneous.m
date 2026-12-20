function varargout = fitting_multiplier_homogeneous(x, rho_liquid, rho_gas)
% FITTING_MULTIPLIER_HOMOGENEOUS Call the C library.
% Usage: result = ricemath.fluidtwophase.fitting_multiplier_homogeneous(x, rho_liquid, rho_gas)
% Input x: real broadcastable array; unitless.
% Input rho_liquid: real broadcastable array; kg/m^3.
% Input rho_gas: real broadcastable array; kg/m^3.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('fitting_multiplier_homogeneous', x, rho_liquid, rho_gas);
end
