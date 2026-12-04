function result = hydrostatic_gradient(alpha, phases, g, sin_angle)
% HYDROSTATIC_GRADIENT Call the C library.
% Usage: result = ricemath.fluidtwophase.hydrostatic_gradient(alpha, phases, g, sin_angle)
% Input alpha: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Input g: real broadcastable array; m/s^2.
% Input sin_angle: real broadcastable array; unitless.
% Output: Pa/m numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('hydrostatic_gradient', alpha, phases, g, sin_angle);
end
