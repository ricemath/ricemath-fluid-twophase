function varargout = lockhart_martinelli_gradient(dp_liquid, dp_gas, c)
% LOCKHART_MARTINELLI_GRADIENT Call the C library.
% Usage: result = ricemath.fluidtwophase.lockhart_martinelli_gradient(dp_liquid, dp_gas, c)
% Input dp_liquid: real broadcastable array; Pa/m.
% Input dp_gas: real broadcastable array; Pa/m.
% Input c: real broadcastable array; unitless.
% Output: Pa/m numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('lockhart_martinelli_gradient', dp_liquid, dp_gas, c);
end
