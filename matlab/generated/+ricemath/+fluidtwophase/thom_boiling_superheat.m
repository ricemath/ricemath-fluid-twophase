function varargout = thom_boiling_superheat(heat_flux, pressure)
% THOM_BOILING_SUPERHEAT Call the C library.
% Usage: result = ricemath.fluidtwophase.thom_boiling_superheat(heat_flux, pressure)
% Input heat_flux: real broadcastable array; W/m^2.
% Input pressure: real broadcastable array; Pa.
% Output: K numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('thom_boiling_superheat', heat_flux, pressure);
end
