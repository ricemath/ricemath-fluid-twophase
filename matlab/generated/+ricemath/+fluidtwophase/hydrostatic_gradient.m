function varargout = hydrostatic_gradient(alpha, phases, g, sin_angle)
% HYDROSTATIC_GRADIENT Call the C library.
% Usage: result = ricemath.fluidtwophase.hydrostatic_gradient(alpha, phases, g, sin_angle)
% Input alpha: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Input g: real broadcastable array; m/s^2.
% Input sin_angle: real broadcastable array; unitless.
% Output: Pa/m numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('hydrostatic_gradient', alpha, phases, g, sin_angle);
end
