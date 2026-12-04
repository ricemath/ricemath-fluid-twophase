function varargout = acceleration_pressure_change(mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out)
% ACCELERATION_PRESSURE_CHANGE Call the C library.
% Usage: result = ricemath.fluidtwophase.acceleration_pressure_change(mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out)
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Input x_in: real broadcastable array; unitless.
% Input alpha_in: real broadcastable array; unitless.
% Input phases_in: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Input x_out: real broadcastable array; unitless.
% Input alpha_out: real broadcastable array; unitless.
% Input phases_out: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Output: Pa numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('acceleration_pressure_change', mass_flux, x_in, alpha_in, phases_in, x_out, alpha_out, phases_out);
end
