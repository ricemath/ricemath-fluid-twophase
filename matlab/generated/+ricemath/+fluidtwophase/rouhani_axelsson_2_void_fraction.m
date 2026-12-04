function varargout = rouhani_axelsson_2_void_fraction(x, phases, sigma, mass_flux, diameter, g)
% ROUHANI_AXELSSON_2_VOID_FRACTION Call the C library.
% Usage: result = ricemath.fluidtwophase.rouhani_axelsson_2_void_fraction(x, phases, sigma, mass_flux, diameter, g)
% Input x: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Input sigma: real broadcastable array; N/m.
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Input diameter: real broadcastable array; m.
% Input g: real broadcastable array; m/s^2.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('rouhani_axelsson_2_void_fraction', x, phases, sigma, mass_flux, diameter, g);
end
