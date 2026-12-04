function result = muller_steinhagen_heck_gradient(x, dp_liquid_only, dp_gas_only)
% MULLER_STEINHAGEN_HECK_GRADIENT Call the C library.
% Usage: result = ricemath.fluidtwophase.muller_steinhagen_heck_gradient(x, dp_liquid_only, dp_gas_only)
% Input x: real broadcastable array; unitless.
% Input dp_liquid_only: real broadcastable array; Pa/m.
% Input dp_gas_only: real broadcastable array; Pa/m.
% Output: Pa/m numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('muller_steinhagen_heck_gradient', x, dp_liquid_only, dp_gas_only);
end
