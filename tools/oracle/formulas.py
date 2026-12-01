"""The oracle of ricemath-fluid-twophase: routes O, S and X of every public function.

Route O: the commonly quoted form of each relation in mpmath at 70 digits.
Route S: an independent mpmath calculation at 120 digits: a different algebraic arrangement
of the relation (for example the void fraction from the slip ratio as 1 / (1 + S (1 - x) /
x * rho_g / rho_l) where route O uses x rho_l / (x rho_l + S (1 - x) rho_g)), with every
power as exp(p log(b)).
Route X: the Python package `fluids` (MIT) where it has the relation (CALLED for values only;
its source was not read), else numpy float64 of the textbook form.

Arguments of the functions here are mpmath numbers (routes O and S) or Python floats (route
X), in the order of the Rust signature; a `Phases` argument is the four numbers rho_liquid,
rho_gas, mu_liquid, mu_gas.
"""

import math
from collections.abc import Callable

import fluids
import mpmath as mp
import numpy as np
from fluids import two_phase_voidage as tpv

mp.mp.dps = 70
S_DPS = 120
N = mp.mpf
SMITH_K = mp.mpf("0.4")
CHISHOLM_C = {"tt": 20, "vt": 12, "tv": 10, "vv": 5}


class NoValueError(Exception):
    """The relation has no finite value at the inputs."""


def pw(b: N, p: N | str) -> N:
    """Return b ** p for route S as exp(p log b) (0 for b == 0 and p > 0)."""
    p = mp.mpf(p)
    if b == 0:
        return mp.mpf(0)
    return mp.exp(p * mp.log(b))


def s_route(fn: Callable[..., mp.mpf]) -> Callable[..., mp.mpf]:
    """Run a route S function at S_DPS digits and round its value to the working digits."""

    def run(*a: mp.mpf) -> mp.mpf:
        with mp.workdps(S_DPS):
            v = fn(*[mp.mpf(z) for z in a])
        return +v

    return run


# The functions of the module basic (seed) follow.


def homogeneous_void_fraction(x: mp.mpf, rl: mp.mpf, rg: mp.mpf, _ml: mp.mpf, _mg: mp.mpf
                              ) -> mp.mpf:
    """Route O: alpha = x rho_l / (x rho_l + (1 - x) rho_g)."""
    return x * rl / (x * rl + (1 - x) * rg)


@s_route
def homogeneous_void_fraction_s(x: mp.mpf, rl: mp.mpf, rg: mp.mpf, _ml: mp.mpf, _mg: mp.mpf
                                ) -> mp.mpf:
    """Route S: the volume flow of the gas over the total volume flow, per unit mass flux."""
    jg, jl = x / rg, (1 - x) / rl
    return jg / (jg + jl)


def homogeneous_density(x: mp.mpf, rl: mp.mpf, rg: mp.mpf, _ml: mp.mpf, _mg: mp.mpf
                        ) -> mp.mpf:
    """Route O: 1 / (x / rho_g + (1 - x) / rho_l)."""
    return 1 / (x / rg + (1 - x) / rl)


@s_route
def homogeneous_density_s(x: mp.mpf, rl: mp.mpf, rg: mp.mpf, _ml: mp.mpf, _mg: mp.mpf
                          ) -> mp.mpf:
    """Route S: the void-weighted density at the homogeneous void fraction."""
    a = homogeneous_void_fraction_s(x, rl, rg, 1, 1)
    return a * rg + (1 - a) * rl


def mcadams_viscosity(x: N, _rl: N, _rg: N, ml: N, mg: N) -> N:
    """Route O: 1 / (x / mu_g + (1 - x) / mu_l)."""
    return 1 / (x / mg + (1 - x) / ml)


@s_route
def mcadams_viscosity_s(x: N, _rl: N, _rg: N, ml: N, mg: N) -> N:
    """Route S: mu_g mu_l / (x mu_l + (1 - x) mu_g)."""
    return mg * ml / (x * ml + (1 - x) * mg)


def lockhart_martinelli_xtt(x: mp.mpf, rl: mp.mpf, rg: mp.mpf, ml: mp.mpf, mg: mp.mpf
                            ) -> mp.mpf:
    """Route O: ((1 - x) / x)^0.9 (rho_g / rho_l)^0.5 (mu_l / mu_g)^0.1."""
    if x == 0:
        raise NoValueError
    return ((1 - x) / x) ** mp.mpf("0.9") * mp.sqrt(rg / rl) * (ml / mg) ** mp.mpf("0.1")


@s_route
def lockhart_martinelli_xtt_s(x: mp.mpf, rl: mp.mpf, rg: mp.mpf, ml: mp.mpf, mg: mp.mpf
                              ) -> mp.mpf:
    """Route S: exp of the sum of the logarithms."""
    if x == 1:
        return mp.mpf(0)
    return mp.exp(mp.mpf("0.9") * (mp.log(1 - x) - mp.log(x)) + (mp.log(rg) - mp.log(rl)) / 2
                  + (mp.log(ml) - mp.log(mg)) / 10)


def slip_void_fraction(x: mp.mpf, rl: mp.mpf, rg: mp.mpf, _ml: mp.mpf, _mg: mp.mpf,
                       s: mp.mpf) -> mp.mpf:
    """Route O: alpha = x rho_l / (x rho_l + S (1 - x) rho_g)."""
    return x * rl / (x * rl + s * (1 - x) * rg)


@s_route
def slip_void_fraction_s(x: mp.mpf, rl: mp.mpf, rg: mp.mpf, _ml: mp.mpf, _mg: mp.mpf,
                         s: mp.mpf) -> mp.mpf:
    """Route S: 1 / (1 + S (1 - x) / x rho_g / rho_l) (0 at x = 0)."""
    if x == 0:
        return mp.mpf(0)
    return 1 / (1 + s * (1 - x) / x * rg / rl)


# The functions of the module void_slip follow.


def zivi_slip(rl: N, rg: N) -> N:
    """Zivi's slip ratio (rho_l / rho_g)^(1/3)."""
    return mp.cbrt(rl / rg)


def chisholm_slip(x: N, rl: N, rg: N) -> N:
    """Chisholm's slip ratio sqrt(1 - x (1 - rho_l / rho_g))."""
    return mp.sqrt(1 - x * (1 - rl / rg))


def smith_slip(x: N, rl: N, rg: N) -> N:
    """Smith's slip ratio with K = 0.4 (published form; the limit 1 at x = 0)."""
    k = SMITH_K
    if x == 0:
        return mp.mpf(1)
    q = k * (1 - x) / x
    return k + (1 - k) * mp.sqrt((rl / rg + q) / (1 + q))


def zivi_void_fraction(x: N, rl: N, rg: N, ml: N, mg: N) -> N:
    """Route O: the slip form with Zivi's slip ratio."""
    return slip_void_fraction(x, rl, rg, ml, mg, zivi_slip(rl, rg))


@s_route
def zivi_void_fraction_s(x: N, rl: N, rg: N, ml: N, mg: N) -> N:
    """Route S: the slip form of route S with S = exp(log(rho_l / rho_g) / 3)."""
    return slip_void_fraction_s(x, rl, rg, ml, mg, pw(rl / rg, mp.mpf(1) / 3))


def chisholm_void_fraction(x: N, rl: N, rg: N, ml: N, mg: N) -> N:
    """Route O: the slip form with Chisholm's slip ratio."""
    return slip_void_fraction(x, rl, rg, ml, mg, chisholm_slip(x, rl, rg))


@s_route
def chisholm_void_fraction_s(x: N, rl: N, rg: N, ml: N, mg: N) -> N:
    """Route S: S = exp(log(1 + x (rho_l / rho_g - 1)) / 2)."""
    return slip_void_fraction_s(x, rl, rg, ml, mg, pw(1 + x * (rl / rg - 1), "0.5"))


def smith_void_fraction(x: N, rl: N, rg: N, ml: N, mg: N) -> N:
    """Route O: the slip form with Smith's slip ratio."""
    return slip_void_fraction(x, rl, rg, ml, mg, smith_slip(x, rl, rg))


@s_route
def smith_void_fraction_s(x: N, rl: N, rg: N, ml: N, mg: N) -> N:
    """Route S: Smith's ratio with the numerator and denominator multiplied by x."""
    k = mp.mpf("0.4")
    s = k + (1 - k) * pw((x * rl / rg + k * (1 - x)) / (x + k * (1 - x)), "0.5")
    return slip_void_fraction_s(x, rl, rg, ml, mg, s)


def armand_void_fraction(x: N, rl: N, rg: N, ml: N, mg: N) -> N:
    """Route O: 0.833 times the homogeneous void fraction."""
    return mp.mpf("0.833") * homogeneous_void_fraction(x, rl, rg, ml, mg)


@s_route
def armand_void_fraction_s(x: N, rl: N, rg: N, ml: N, mg: N) -> N:
    """Route S: 0.833 times route S of the homogeneous void fraction."""
    return mp.mpf(833) / 1000 * homogeneous_void_fraction_s(x, rl, rg, ml, mg)


def lockhart_martinelli_void_fraction(x: N, rl: N, rg: N, ml: N, mg: N) -> N:
    """Route O: 1 / (1 + 0.28 Xtt^0.71) (0 at x = 0)."""
    if x == 0:
        return mp.mpf(0)
    return 1 / (1 + mp.mpf("0.28") * lockhart_martinelli_xtt(x, rl, rg, ml, mg) ** mp.mpf("0.71"))


@s_route
def lockhart_martinelli_void_fraction_s(x: N, rl: N, rg: N, ml: N, mg: N) -> N:
    """Route S: Xtt^0.71 as exp(0.71 log Xtt) of route S."""
    if x == 0:
        return mp.mpf(0)
    if x == 1:
        return mp.mpf(1)
    return 1 / (1 + mp.mpf(28) / 100 * pw(lockhart_martinelli_xtt_s(x, rl, rg, ml, mg), "0.71"))


# The functions of the module void_drift follow.


def drift_flux_void_fraction(x: N, rl: N, rg: N, _ml: N, _mg: N, gm: N, c0: N, vgj: N) -> N:
    """Route O: alpha = (x / rho_g) / (C0 (x / rho_g + (1 - x) / rho_l) + v_gj / G)."""
    return (x / rg) / (c0 * (x / rg + (1 - x) / rl) + vgj / gm)


@s_route
def drift_flux_void_fraction_s(x: N, rl: N, rg: N, _ml: N, _mg: N, gm: N, c0: N, vgj: N) -> N:
    """Route S: the superficial velocities j_g = G x / rho_g, j = j_g + j_l, j_g / (C0 j + v_gj)."""
    jg, jl = gm * x / rg, gm * (1 - x) / rl
    return jg / (c0 * (jg + jl) + vgj)


def rouhani_terms(x: N, rl: N, rg: N, sigma: N, g: N) -> N:
    """C0 and v_gj of Rouhani and Axelsson (Steiner's form)."""
    c0 = 1 + mp.mpf("0.12") * (1 - x)
    vgj = mp.mpf("1.18") * (1 - x) * mp.root(g * sigma * (rl - rg) / rl**2, 4)
    return c0, vgj


def rouhani_axelsson_void_fraction(x: N, rl: N, rg: N, ml: N, mg: N, sigma: N, gm: N, g: N) -> N:
    """Route O: the drift-flux form with C0 = 1 + 0.12 (1 - x) and v_gj of Rouhani-Axelsson."""
    c0, vgj = rouhani_terms(x, rl, rg, sigma, g)
    return drift_flux_void_fraction(x, rl, rg, ml, mg, gm, c0, vgj)


@s_route
def rouhani_axelsson_void_fraction_s(x: N, rl: N, rg: N, ml: N, mg: N, sigma: N, gm: N, g: N) -> N:
    """Route S: 1.18 (1 - x) (g sigma (rho_l - rho_g))^0.25 / sqrt(rho_l) in exp/log form."""
    c0 = 1 + mp.mpf(12) / 100 * (1 - x)
    vgj = mp.mpf(118) / 100 * (1 - x) * pw(g * sigma * (rl - rg), "0.25") / pw(rl, "0.5")
    return drift_flux_void_fraction_s(x, rl, rg, ml, mg, gm, c0, vgj)


# The functions of the module chisholm follow.


def martinelli_parameter(dl: N, dg: N) -> N:
    """Route O: X = sqrt(dp_l / dp_g)."""
    return mp.sqrt(dl / dg)


@s_route
def martinelli_parameter_s(dl: N, dg: N) -> N:
    """Route S: exp((log dp_l - log dp_g) / 2)."""
    if dl == 0:
        return mp.mpf(0)
    return mp.exp((mp.log(dl) - mp.log(dg)) / 2)


def chisholm_liquid_multiplier(xm: N, c: N) -> N:
    """Route O: phi_l^2 = 1 + C / X + 1 / X^2."""
    return 1 + c / xm + 1 / xm**2


@s_route
def chisholm_liquid_multiplier_s(xm: N, c: N) -> N:
    """Route S: (X^2 + C X + 1) / X^2."""
    return (xm * xm + c * xm + 1) / (xm * xm)


def chisholm_gas_multiplier(xm: N, c: N) -> N:
    """Route O: phi_g^2 = 1 + C X + X^2."""
    return 1 + c * xm + xm**2


@s_route
def chisholm_gas_multiplier_s(xm: N, c: N) -> N:
    """Route S: X^2 times the liquid multiplier (1 at X = 0)."""
    if xm == 0:
        return mp.mpf(1)
    return xm * xm * chisholm_liquid_multiplier_s(xm, c)


def lockhart_martinelli_gradient(dl: N, dg: N, c: N) -> N:
    """Route O: dp_l phi_l^2 with X = sqrt(dp_l / dp_g) (dp_g + C sqrt(dp_l dp_g) at dp_l = 0)."""
    if dl == 0 or dg == 0:
        return dl + dg
    xm = martinelli_parameter(dl, dg)
    return dl * chisholm_liquid_multiplier(xm, c)


@s_route
def lockhart_martinelli_gradient_s(dl: N, dg: N, c: N) -> N:
    """Route S: dp_l + C sqrt(dp_l dp_g) + dp_g."""
    return dl + c * pw(dl * dg, "0.5") + dg


# The functions of the module friedel follow.


def friedel_multiplier(x: N, rl: N, rg: N, ml: N, mg: N, sigma: N, gm: N, d: N, flo: N, fgo: N,
                       g: N) -> N:
    """Route O: Friedel's liquid-only multiplier phi_lo^2 in the commonly quoted form."""
    rh = homogeneous_density(x, rl, rg, ml, mg)
    e = (1 - x) ** 2 + x**2 * rl * fgo / (rg * flo)
    f = x ** mp.mpf("0.78") * (1 - x) ** mp.mpf("0.224")
    h = (rl / rg) ** mp.mpf("0.91") * (mg / ml) ** mp.mpf("0.19") * (1 - mg / ml) ** mp.mpf("0.7")
    fr = gm**2 / (g * d * rh**2)
    we = gm**2 * d / (sigma * rh)
    return e + mp.mpf("3.24") * f * h / (fr ** mp.mpf("0.045") * we ** mp.mpf("0.035"))


@s_route
def friedel_multiplier_s(x: N, rl: N, rg: N, ml: N, mg: N, sigma: N, gm: N, d: N, flo: N, fgo: N,
                         g: N) -> N:
    """Route S: the second term as one exp of a sum of logarithms (0 at x = 0 or 1, or mu equal)."""
    rh = homogeneous_density_s(x, rl, rg, ml, mg)
    e = (1 - x) * (1 - x) + x * x * (rl / rg) * (fgo / flo)
    if x in (0, 1) or ml == mg:
        return e
    lg = (mp.mpf("0.78") * mp.log(x) + mp.mpf("0.224") * mp.log(1 - x)
          + mp.mpf("0.91") * mp.log(rl / rg) + mp.mpf("0.19") * mp.log(mg / ml)
          + mp.mpf("0.7") * mp.log((ml - mg) / ml)
          - mp.mpf("0.045") * (2 * mp.log(gm / rh) - mp.log(g * d))
          - mp.mpf("0.035") * (2 * mp.log(gm) + mp.log(d) - mp.log(sigma * rh)))
    return e + mp.mpf(324) / 100 * mp.exp(lg)


def two_phase_froude_number(gm: N, rho: N, d: N, g: N) -> N:
    """Route O: Fr = G^2 / (g D rho^2)."""
    return gm**2 / (g * d * rho**2)


@s_route
def two_phase_froude_number_s(gm: N, rho: N, d: N, g: N) -> N:
    """Route S: (G / rho)^2 / (g D)."""
    v = gm / rho
    return v * v / (g * d)


def two_phase_weber_number(gm: N, rho: N, d: N, sigma: N) -> N:
    """Route O: We = G^2 D / (sigma rho)."""
    return gm**2 * d / (sigma * rho)


@s_route
def two_phase_weber_number_s(gm: N, rho: N, d: N, sigma: N) -> N:
    """Route S: rho v^2 D / sigma with v = G / rho."""
    v = gm / rho
    return rho * v * v * d / sigma


# The functions of the module gradient follow.


def friction_gradient(f: N, gm: N, d: N, rho: N) -> N:
    """Route O: f G^2 / (2 D rho) (Darcy friction factor)."""
    return f * gm**2 / (2 * d * rho)


@s_route
def friction_gradient_s(f: N, gm: N, d: N, rho: N) -> N:
    """Route S: f / D rho v^2 / 2 with v = G / rho."""
    v = gm / rho
    return f / d * rho * v * v / 2


def muller_steinhagen_heck_gradient(x: N, a: N, b: N) -> N:
    """Route O: (A + 2 (B - A) x) (1 - x)^(1/3) + B x^3."""
    return (a + 2 * (b - a) * x) * mp.cbrt(1 - x) + b * x**3


@s_route
def muller_steinhagen_heck_gradient_s(x: N, a: N, b: N) -> N:
    """Route S: A (1 - 2 x) (1 - x)^(1/3) + B (2 x (1 - x)^(1/3) + x^3), exp/log powers."""
    c = pw(1 - x, mp.mpf(1) / 3)
    return a * (1 - 2 * x) * c + b * (2 * x * c + x * x * x)


# The functions of the module separated follow.


def void_weighted_density(al: N, rl: N, rg: N, _ml: N, _mg: N) -> N:
    """Route O: alpha rho_g + (1 - alpha) rho_l."""
    return al * rg + (1 - al) * rl


@s_route
def void_weighted_density_s(al: N, rl: N, rg: N, _ml: N, _mg: N) -> N:
    """Route S: rho_l - alpha (rho_l - rho_g)."""
    return rl - al * (rl - rg)


def momentum_density(x: N, al: N, rl: N, rg: N, _ml: N, _mg: N) -> N:
    """Route O: 1 / (x^2 / (alpha rho_g) + (1 - x)^2 / ((1 - alpha) rho_l))."""
    return 1 / (x**2 / (al * rg) + (1 - x) ** 2 / ((1 - al) * rl))


@s_route
def momentum_density_s(x: N, al: N, rl: N, rg: N, _ml: N, _mg: N) -> N:
    """Route S: alpha (1 - alpha) rho_g rho_l / (x^2 (1 - alpha) rho_l + (1 - x)^2 alpha rho_g)."""
    return al * (1 - al) * rg * rl / (x * x * (1 - al) * rl + (1 - x) * (1 - x) * al * rg)


def hydrostatic_gradient(al: N, rl: N, rg: N, ml: N, mg: N, g: N, s: N) -> N:
    """Route O: (alpha rho_g + (1 - alpha) rho_l) g sin(theta)."""
    return void_weighted_density(al, rl, rg, ml, mg) * g * s


@s_route
def hydrostatic_gradient_s(al: N, rl: N, rg: N, ml: N, mg: N, g: N, s: N) -> N:
    """Route S: the route S density times g sin(theta)."""
    return void_weighted_density_s(al, rl, rg, ml, mg) * g * s


def gas_velocity(x: N, al: N, _rl: N, rg: N, _ml: N, _mg: N, gm: N) -> N:
    """Route O: G x / (rho_g alpha)."""
    return gm * x / (rg * al)


@s_route
def gas_velocity_s(x: N, al: N, _rl: N, rg: N, _ml: N, _mg: N, gm: N) -> N:
    """Route S: the superficial gas velocity over alpha."""
    return (gm * x / rg) / al


def liquid_velocity(x: N, al: N, rl: N, _rg: N, _ml: N, _mg: N, gm: N) -> N:
    """Route O: G (1 - x) / (rho_l (1 - alpha))."""
    return gm * (1 - x) / (rl * (1 - al))


@s_route
def liquid_velocity_s(x: N, al: N, rl: N, _rg: N, _ml: N, _mg: N, gm: N) -> N:
    """Route S: the superficial liquid velocity over (1 - alpha)."""
    return (gm * (1 - x) / rl) / (1 - al)


# The functions of the module flow follow.


def superficial_gas_velocity(x: N, _rl: N, rg: N, _ml: N, _mg: N, gm: N) -> N:
    """Route O: G x / rho_g."""
    return gm * x / rg


@s_route
def superficial_gas_velocity_s(x: N, _rl: N, rg: N, _ml: N, _mg: N, gm: N) -> N:
    """Route S: x (G / rho_g)."""
    return x * (gm / rg)


def superficial_liquid_velocity(x: N, rl: N, _rg: N, _ml: N, _mg: N, gm: N) -> N:
    """Route O: G (1 - x) / rho_l."""
    return gm * (1 - x) / rl


@s_route
def superficial_liquid_velocity_s(x: N, rl: N, _rg: N, _ml: N, _mg: N, gm: N) -> N:
    """Route S: G / rho_l - x G / rho_l."""
    return gm / rl - x * gm / rl


def equilibrium_quality(h: N, hl: N, hg: N) -> N:
    """Route O: (h - h_l) / (h_g - h_l)."""
    return (h - hl) / (hg - hl)


@s_route
def equilibrium_quality_s(h: N, hl: N, hg: N) -> N:
    """Route S: 1 - (h_g - h) / (h_g - h_l)."""
    return 1 - (hg - h) / (hg - hl)


def slip_quality(al: N, rl: N, rg: N, _ml: N, _mg: N, s: N) -> N:
    """Route O: x = alpha S rho_g / (alpha S rho_g + (1 - alpha) rho_l)."""
    return al * s * rg / (al * s * rg + (1 - al) * rl)


@s_route
def slip_quality_s(al: N, rl: N, rg: N, _ml: N, _mg: N, s: N) -> N:
    """Route S: 1 / (1 + (1 - alpha) / alpha rho_l / (S rho_g)) (0 at alpha = 0)."""
    if al == 0:
        return mp.mpf(0)
    return 1 / (1 + (1 - al) / al * rl / (s * rg))


def slip_ratio(x: N, al: N, rl: N, rg: N, _ml: N, _mg: N) -> N:
    """Route O: S = (x / (1 - x)) ((1 - alpha) / alpha) (rho_l / rho_g)."""
    return x / (1 - x) * (1 - al) / al * rl / rg


@s_route
def slip_ratio_s(x: N, al: N, rl: N, rg: N, _ml: N, _mg: N) -> N:
    """Route S: the gas velocity over the liquid velocity at G = 1."""
    return gas_velocity_s(x, al, rl, rg, 1, 1, 1) / liquid_velocity_s(x, al, rl, rg, 1, 1, 1)


# The functions of the module route X follow.


def x_fluids(name: str, *a: float) -> float | None:
    """Return the route X value of a function (fluids where it has the relation, else numpy)."""
    f64 = np.float64
    x = a[0]
    with np.errstate(all="ignore"):
        if name == "homogeneous_void_fraction":
            return tpv.homogeneous(x, a[1], a[2])
        if name == "mcadams_viscosity":
            return fluids.gas_liquid_viscosity(x, a[3], a[4], Method="McAdams")
        if name == "lockhart_martinelli_xtt":
            return tpv.Lockhart_Martinelli_Xtt(x, a[1], a[2], a[3], a[4]) if x > 0 else None
        table = {"zivi_void_fraction": tpv.Zivi, "smith_void_fraction": tpv.Smith,
                 "chisholm_void_fraction": tpv.Chisholm_voidage,
                 "armand_void_fraction": tpv.Armand}
        if name in table:
            return table[name](x, a[1], a[2]) if 0 < x < 1 else None
        if name == "rouhani_axelsson_void_fraction":
            d = 0.05
            return tpv.Steiner(x, a[1], a[2], a[5], a[6] * math.pi * d * d / 4, d, a[7])
        return float(f64(x_numpy(name, *a)))


def x_numpy(name: str, *a: float) -> float:
    """Return numpy float64 of the textbook form (route X where fluids has no relation)."""
    v = [np.float64(z) for z in a]
    forms = {
        "homogeneous_density": lambda x, rl, rg, *_: 1 / (x / rg + (1 - x) / rl),
        "slip_void_fraction": lambda x, rl, rg, _a, _b, s: 1 / (1 + s * (1 - x) / x * rg / rl),
        "lockhart_martinelli_void_fraction": lambda x, rl, rg, ml, mg: 1 / (
            1 + 0.28 * (((1 - x) / x) ** 0.9 * (rg / rl) ** 0.5 * (ml / mg) ** 0.1) ** 0.71),
        "drift_flux_void_fraction": lambda x, rl, rg, _a, _b, gm, c0, vgj: (x / rg) / (
            c0 * (x / rg + (1 - x) / rl) + vgj / gm),
        "martinelli_parameter": lambda dl, dg: np.sqrt(dl / dg),
        "chisholm_liquid_multiplier": lambda xm, c: 1 + c / xm + 1 / xm**2,
        "chisholm_gas_multiplier": lambda xm, c: 1 + c * xm + xm**2,
        "lockhart_martinelli_gradient": lambda dl, dg, c: dl * (
            1 + c / np.sqrt(dl / dg) + dg / dl),
        "friedel_multiplier": friedel_numpy,
        "two_phase_froude_number": lambda gm, r, d, g: gm**2 / (g * d * r**2),
        "two_phase_weber_number": lambda gm, r, d, s: gm**2 * d / (s * r),
        "friction_gradient": lambda f, gm, d, r: f * gm**2 / (2 * d * r),
        "muller_steinhagen_heck_gradient": lambda x, a, b: (a + 2 * (b - a) * x) * (1 - x) ** (
            1 / 3) + b * x**3,
        "void_weighted_density": lambda al, rl, rg, *_: al * rg + (1 - al) * rl,
        "momentum_density": lambda x, al, rl, rg, *_: 1 / (
            x**2 / (al * rg) + (1 - x) ** 2 / ((1 - al) * rl)),
        "hydrostatic_gradient": lambda al, rl, rg, _a, _b, g, s: (al * rg + (1 - al) * rl) * g * s,
        "gas_velocity": lambda x, al, _rl, rg, _a, _b, gm: gm * x / (rg * al),
        "liquid_velocity": lambda x, al, rl, _rg, _a, _b, gm: gm * (1 - x) / (rl * (1 - al)),
        "superficial_gas_velocity": lambda x, _rl, rg, _a, _b, gm: gm * x / rg,
        "superficial_liquid_velocity": lambda x, rl, _rg, _a, _b, gm: gm * (1 - x) / rl,
        "equilibrium_quality": lambda h, hl, hg: (h - hl) / (hg - hl),
        "slip_quality": lambda al, rl, rg, _a, _b, s: al * s * rg / (al * s * rg + (1 - al) * rl),
        "slip_ratio": lambda x, al, rl, rg, *_: x / (1 - x) * (1 - al) / al * rl / rg,
    }
    return forms[name](*v)


def friedel_numpy(x: N, rl: N, rg: N, ml: N, mg: N, sigma: N, gm: N, d: N, flo: N, fgo: N,
                  g: N) -> N:
    """Friedel's multiplier in numpy float64, the published form."""
    rh = 1 / (x / rg + (1 - x) / rl)
    e = (1 - x) ** 2 + x**2 * rl * fgo / (rg * flo)
    f = x**0.78 * (1 - x) ** 0.224
    h = (rl / rg) ** 0.91 * (mg / ml) ** 0.19 * (1 - mg / ml) ** 0.7
    fr = gm**2 / (g * d * rh**2)
    we = gm**2 * d / (sigma * rh)
    return e + 3.24 * f * h / (fr**0.045 * we**0.035)


def x_msh_fluids(x: float, gm: float, d: float, p: tuple[float, float, float, float]
                 ) -> tuple[float, float, float]:
    """Return dp_liquid_only, dp_gas_only and fluids' Muller_Steinhagen_Heck of one pipe case.

    The friction factors are fluids.friction_factor (smooth pipe) at the liquid-only and
    gas-only Reynolds numbers; dp = f G^2 / (2 D rho).
    """
    rl, rg, ml, mg = p
    flo = fluids.friction_factor(gm * d / ml)
    fgo = fluids.friction_factor(gm * d / mg)
    m = gm * math.pi * d * d / 4
    dp = fluids.Muller_Steinhagen_Heck(m, x, rl, rg, ml, mg, d, roughness=0.0, L=1.0)
    return flo * gm * gm / (2 * d * rl), fgo * gm * gm / (2 * d * rg), dp
