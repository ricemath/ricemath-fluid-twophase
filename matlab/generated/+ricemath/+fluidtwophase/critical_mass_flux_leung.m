function varargout = critical_mass_flux_leung(w, p0, rho0)
% CRITICAL_MASS_FLUX_LEUNG Call the C library.
% Usage: result = ricemath.fluidtwophase.critical_mass_flux_leung(w, p0, rho0)
% Input w: real broadcastable array; unitless.
% Input p0: real broadcastable array; Pa.
% Input rho0: real broadcastable array; kg/m^3.
% Output: kg/(m^2 s) numeric array; shape retained; struct fields use C names.
% Any single input selects f32 and single output; otherwise f64.
% [result, err] returns [] and C details on error; err is [] on success.
% One output throws ricemath:fluidtwophase:<kind> with the Rust message.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_fluidtwophase_call('critical_mass_flux_leung', w, p0, rho0);
end
