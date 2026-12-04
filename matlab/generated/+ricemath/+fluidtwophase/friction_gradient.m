function varargout = friction_gradient(darcy_f, mass_flux, diameter, density)
% FRICTION_GRADIENT Call the C library.
% Usage: result = ricemath.fluidtwophase.friction_gradient(darcy_f, mass_flux, diameter, density)
% Input darcy_f: real broadcastable array; unitless.
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Input diameter: real broadcastable array; m.
% Input density: real broadcastable array; kg/m^3.
% Output: Pa/m numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('friction_gradient', darcy_f, mass_flux, diameter, density);
end
