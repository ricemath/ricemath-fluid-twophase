function varargout = chisholm_b_coefficient(gamma, mass_flux)
% CHISHOLM_B_COEFFICIENT Call the C library.
% Usage: result = ricemath.fluidtwophase.chisholm_b_coefficient(gamma, mass_flux)
% Input gamma: real broadcastable array; unitless.
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('chisholm_b_coefficient', gamma, mass_flux);
end
