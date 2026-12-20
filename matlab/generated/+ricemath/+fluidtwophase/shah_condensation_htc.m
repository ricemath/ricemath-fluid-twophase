function varargout = shah_condensation_htc(h_liquid, x, p_r)
% SHAH_CONDENSATION_HTC Call the C library.
% Usage: result = ricemath.fluidtwophase.shah_condensation_htc(h_liquid, x, p_r)
% Input h_liquid: real broadcastable array; W/(m^2 K).
% Input x: real broadcastable array; unitless.
% Input p_r: real broadcastable array; unitless.
% Output: W/(m^2 K) numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('shah_condensation_htc', h_liquid, x, p_r);
end
