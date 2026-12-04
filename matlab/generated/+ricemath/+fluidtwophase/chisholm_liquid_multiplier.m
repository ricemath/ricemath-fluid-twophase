function result = chisholm_liquid_multiplier(varargin)
% CHISHOLM_LIQUID_MULTIPLIER Call the C library.
% Usage: result = ricemath.fluidtwophase.chisholm_liquid_multiplier(martinelli, c)
% Input martinelli: real broadcastable array; unitless.
% Input c: real broadcastable array; unitless.
% Output: numeric array, or struct retaining C field names; input shape retained.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('chisholm_liquid_multiplier', varargin{:});
end
