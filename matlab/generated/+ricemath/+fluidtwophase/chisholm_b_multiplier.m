function varargout = chisholm_b_multiplier(x, dp_liquid_only, dp_gas_only, mass_flux)
% CHISHOLM_B_MULTIPLIER Call the C library.
% Usage: result = ricemath.fluidtwophase.chisholm_b_multiplier(x, dp_liquid_only, dp_gas_only, mass_flux)
% Input x: real broadcastable array; unitless.
% Input dp_liquid_only: real broadcastable array; Pa/m.
% Input dp_gas_only: real broadcastable array; Pa/m.
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('chisholm_b_multiplier', x, dp_liquid_only, dp_gas_only, mass_flux);
end
