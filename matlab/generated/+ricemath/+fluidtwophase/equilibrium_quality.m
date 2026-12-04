function varargout = equilibrium_quality(enthalpy, h_liquid, h_gas)
% EQUILIBRIUM_QUALITY Call the C library.
% Usage: result = ricemath.fluidtwophase.equilibrium_quality(enthalpy, h_liquid, h_gas)
% Input enthalpy: real broadcastable array; J/kg.
% Input h_liquid: real broadcastable array; J/kg.
% Input h_gas: real broadcastable array; J/kg.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('equilibrium_quality', enthalpy, h_liquid, h_gas);
end
