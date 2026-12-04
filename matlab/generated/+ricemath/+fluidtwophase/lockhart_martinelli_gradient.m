function result = lockhart_martinelli_gradient(dp_liquid, dp_gas, c)
% LOCKHART_MARTINELLI_GRADIENT Call the C library.
% Usage: result = ricemath.fluidtwophase.lockhart_martinelli_gradient(dp_liquid, dp_gas, c)
% Input dp_liquid: real broadcastable array; Pa/m.
% Input dp_gas: real broadcastable array; Pa/m.
% Input c: real broadcastable array; unitless.
% Output: Pa/m numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('lockhart_martinelli_gradient', dp_liquid, dp_gas, c);
end
