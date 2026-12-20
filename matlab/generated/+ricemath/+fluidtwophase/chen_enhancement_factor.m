function varargout = chen_enhancement_factor(x_tt)
% CHEN_ENHANCEMENT_FACTOR Call the C library.
% Usage: result = ricemath.fluidtwophase.chen_enhancement_factor(x_tt)
% Input x_tt: real broadcastable array; unitless.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('chen_enhancement_factor', x_tt);
end
