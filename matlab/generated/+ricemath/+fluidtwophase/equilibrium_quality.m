function result = equilibrium_quality(enthalpy, h_liquid, h_gas)
% EQUILIBRIUM_QUALITY Call the C library.
% Usage: result = ricemath.fluidtwophase.equilibrium_quality(enthalpy, h_liquid, h_gas)
% Input enthalpy: real broadcastable array; J/kg.
% Input h_liquid: real broadcastable array; J/kg.
% Input h_gas: real broadcastable array; J/kg.
% Output: unitless numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% Errors: ricemath:fluidtwophase:<kind>; message gives C detail field/reason.
% Copyright (c) 2026 Kevin J. Rice
result = ricemath_fluidtwophase_call('equilibrium_quality', enthalpy, h_liquid, h_gas);
end
