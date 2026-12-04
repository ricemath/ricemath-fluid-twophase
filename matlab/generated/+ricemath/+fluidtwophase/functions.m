function result = functions()
% FUNCTIONS Call the C library.
% Usage: result = ricemath.fluidtwophase.functions()
% Output: cell array of bound names; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('functions');
end
