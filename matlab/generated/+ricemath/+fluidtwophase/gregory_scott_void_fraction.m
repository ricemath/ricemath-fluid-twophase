function varargout = gregory_scott_void_fraction(x, phases)
% GREGORY_SCOTT_VOID_FRACTION Call the C library.
% Usage: result = ricemath.fluidtwophase.gregory_scott_void_fraction(x, phases)
% Input x: real broadcastable array; unitless.
% Input phases: real broadcastable array; struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('gregory_scott_void_fraction', x, phases);
end
