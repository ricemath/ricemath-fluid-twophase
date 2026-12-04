function varargout = chisholm_liquid_multiplier(martinelli, c)
% CHISHOLM_LIQUID_MULTIPLIER Call the C library.
% Usage: result = ricemath.fluidtwophase.chisholm_liquid_multiplier(martinelli, c)
% Input martinelli: real broadcastable array; unitless.
% Input c: real broadcastable array; unitless.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('chisholm_liquid_multiplier', martinelli, c);
end
