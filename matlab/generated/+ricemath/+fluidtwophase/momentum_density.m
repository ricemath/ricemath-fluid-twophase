function result = momentum_density(varargin)
% MOMENTUM_DENSITY Call the C library.
% Usage: result = ricemath.fluidtwophase.momentum_density(x, alpha, phases)
% Input x: real broadcastable array; unitless.
% Input alpha: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Output: numeric array, or struct retaining C field names; input shape retained.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('momentum_density', varargin{:});
end
