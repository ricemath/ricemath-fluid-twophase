function varargout = cooper_pool_boiling_htc(p_r, roughness_um, molar_mass, heat_flux)
% COOPER_POOL_BOILING_HTC Call the C library.
% Usage: result = ricemath.fluidtwophase.cooper_pool_boiling_htc(p_r, roughness_um, molar_mass, heat_flux)
% Input p_r: real broadcastable array; unitless.
% Input roughness_um: real broadcastable array; micrometre.
% Input molar_mass: real broadcastable array; g/mol.
% Input heat_flux: real broadcastable array; W/m^2.
% Output: W/(m^2 K) numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('cooper_pool_boiling_htc', p_r, roughness_um, molar_mass, heat_flux);
end
