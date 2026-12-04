function varargout = martinelli_parameter(dp_liquid, dp_gas)
% MARTINELLI_PARAMETER Call the C library.
% Usage: result = ricemath.fluidtwophase.martinelli_parameter(dp_liquid, dp_gas)
% Input dp_liquid: real broadcastable array; Pa/m.
% Input dp_gas: real broadcastable array; Pa/m.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('martinelli_parameter', dp_liquid, dp_gas);
end
