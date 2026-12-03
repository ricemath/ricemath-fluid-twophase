# Copyright (c) 2026 Kevin J. Rice
"""Print the same results and error information as the C example."""

import sys

import ricemath_fluid_twophase as fluid

phases = fluid.Phases(958.35, 0.5975, 2.82e-4, 1.227e-5)
sys.stdout.write(
    f"homogeneous_void_fraction: {fluid.homogeneous_void_fraction(0.1, phases):.15g}\n"
)
alpha = fluid.zivi_void_fraction(0.1, phases)
sys.stdout.write(f"zivi_void_fraction: {alpha:.15g}\n")
sys.stdout.write(f"lockhart_martinelli_xtt: {fluid.lockhart_martinelli_xtt(0.1, phases):.15g}\n")
multiplier = fluid.friedel_multiplier(0.1, phases, 0.0589, 500, 0.05, 0.02, 0.025, 9.80665)
sys.stdout.write(f"friedel_multiplier: {multiplier:.15g}\n")
gradient = fluid.hydrostatic_gradient(alpha, phases, 9.80665, 1)
sys.stdout.write(f"hydrostatic_gradient: {gradient:.15g} Pa/m\n")
sys.stdout.write(f"zivi_void_fraction_f32: {fluid.zivi_void_fraction_f32(0.1, phases):.6g}\n")
try:
    fluid.zivi_void_fraction(1.5, phases)
except fluid.InvalidInputError as error:
    sys.stdout.write(
        f"invalid x: code={error.status} kind={error.kind} name={error.kind_name} "
        f"position={error.position} field={error.name} reason={error.reason}\n",
    )
