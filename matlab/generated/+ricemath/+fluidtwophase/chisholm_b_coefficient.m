function result = chisholm_b_coefficient(gamma, mass_flux)
% CHISHOLM_B_COEFFICIENT Call the C library.
% Usage: result = ricemath.fluidtwophase.chisholm_b_coefficient(gamma, mass_flux)
% Input gamma: real broadcastable array; unitless.
% Input mass_flux: real broadcastable array; kg/(m^2 s).
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('chisholm_b_coefficient', gamma, mass_flux);
end
