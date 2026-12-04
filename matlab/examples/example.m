% EXAMPLE Compute flow quantities from illustrative SI phase properties.
% Copyright (c) 2026 Kevin J. Rice
phases = ricemath.fluidtwophase.phases_new(1000, 1, 0.001, 0.00001);
alpha = ricemath.fluidtwophase.homogeneous_void_fraction(0.01, phases);
fprintf('homogeneous_void_fraction: %.12g\n', alpha);
zivi = ricemath.fluidtwophase.zivi_void_fraction(0.01, phases);
fprintf('zivi_void_fraction: %.12g\n', zivi);
gradient = ricemath.fluidtwophase.friction_gradient(0.02, 100, 0.05, 1000);
fprintf('friction_gradient: %.12g Pa/m\n', gradient);
velocity = ricemath.fluidtwophase.superficial_gas_velocity(0.01, phases, 100);
fprintf('superficial_gas_velocity: %.12g m/s\n', velocity);
[value, err] = ricemath.fluidtwophase.homogeneous_void_fraction(-1, phases);
fprintf('invalid x: code=%.12g name=%s field=%s reason=%s\n', ...
        err.status, err.kind_name, err.field, err.reason);
