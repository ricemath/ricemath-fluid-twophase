function varargout = gronnerud_gradient(x, phases, dp_liquid_only, mass_flux, diameter, g)
% GRONNERUD_GRADIENT Call the C library.
% Usage: result = ricemath.fluidtwophase.gronnerud_gradient(x, phases, dp_liquid_only, mass_flux, diameter, g)
% Input x: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Input dp_liquid_only: real broadcastable array; Pa/m.
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Input diameter: real broadcastable array; m.
% Input g: real broadcastable array; m/s^2.
% Output: Pa/m numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('gronnerud_gradient', x, phases, dp_liquid_only, mass_flux, diameter, g);
end
