function varargout = friedel_multiplier(x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g)
% FRIEDEL_MULTIPLIER Call the C library.
% Usage: result = ricemath.fluidtwophase.friedel_multiplier(x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g)
% Input x: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Input sigma: real broadcastable array; N/m.
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Input diameter: real broadcastable array; m.
% Input f_liquid_only: real broadcastable array; unitless.
% Input f_gas_only: real broadcastable array; unitless.
% Input g: real broadcastable array; m/s^2.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('friedel_multiplier', x, phases, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g);
end
