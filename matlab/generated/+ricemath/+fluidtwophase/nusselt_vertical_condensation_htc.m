function varargout = nusselt_vertical_condensation_htc(rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t)
% NUSSELT_VERTICAL_CONDENSATION_HTC Call the C library.
% Usage: result = ricemath.fluidtwophase.nusselt_vertical_condensation_htc(rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t)
% Input rho_liquid: real broadcastable array; kg/m^3.
% Input rho_gas: real broadcastable array; kg/m^3.
% Input mu_liquid: real broadcastable array; Pa s.
% Input k_liquid: real broadcastable array; W/(m K).
% Input h_fg: real broadcastable array; J/kg.
% Input g: real broadcastable array; m/s^2.
% Input length: real broadcastable array; m.
% Input delta_t: real broadcastable array; K.
% Output: W/(m^2 K) numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('nusselt_vertical_condensation_htc', rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t);
end
