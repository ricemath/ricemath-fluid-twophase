function result = two_phase_weber_number(mass_flux, density, diameter, sigma)
% TWO_PHASE_WEBER_NUMBER Call the C library.
% Usage: result = ricemath.fluidtwophase.two_phase_weber_number(mass_flux, density, diameter, sigma)
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Input density: real broadcastable array; kg/m^3.
% Input diameter: real broadcastable array; m.
% Input sigma: real broadcastable array; N/m.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('two_phase_weber_number', mass_flux, density, diameter, sigma);
end
