function result = friction_gradient(darcy_f, mass_flux, diameter, density)
% FRICTION_GRADIENT Call the C library.
% Usage: result = ricemath.fluidtwophase.friction_gradient(darcy_f, mass_flux, diameter, density)
% Input darcy_f: real broadcastable array; unitless.
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Input diameter: real broadcastable array; m.
% Input density: real broadcastable array; kg/m^3.
% Output: Pa/m numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('friction_gradient', darcy_f, mass_flux, diameter, density);
end
