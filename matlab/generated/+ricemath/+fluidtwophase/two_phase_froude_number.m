function varargout = two_phase_froude_number(mass_flux, density, diameter, g)
% TWO_PHASE_FROUDE_NUMBER Call the C library.
% Usage: result = ricemath.fluidtwophase.two_phase_froude_number(mass_flux, density, diameter, g)
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Input density: real broadcastable array; kg/m^3.
% Input diameter: real broadcastable array; m.
% Input g: real broadcastable array; m/s^2.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('two_phase_froude_number', mass_flux, density, diameter, g);
end
