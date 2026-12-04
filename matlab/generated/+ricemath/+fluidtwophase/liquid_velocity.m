function varargout = liquid_velocity(x, alpha, phases, mass_flux)
% LIQUID_VELOCITY Call the C library.
% Usage: result = ricemath.fluidtwophase.liquid_velocity(x, alpha, phases, mass_flux)
% Input x: real broadcastable array; unitless.
% Input alpha: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Output: m/s numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('liquid_velocity', x, alpha, phases, mass_flux);
end
