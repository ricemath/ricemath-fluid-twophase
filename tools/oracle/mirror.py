"""A float64 and float32 mirror (numpy) of the methods of the crate and of the stub docs.

Each function here follows the operation order that the Rust module doc states, in the numpy
type `dt` (np.float64 or np.float32). The generator measures the error of the mirror against
the oracle and sets the tolerance factor k of each fixture row from it. This file is not code
under test, and the crate does not call it. numpy uses the C library of the host for pow and
cbrt; the crate uses libm: the factor 4 of the generator covers the difference.
"""

from collections.abc import Callable

import numpy as np

Num = np.floating
Mirror = Callable[..., Num]


def c(dt: type, v: float) -> Num:
    """Return the coefficient v in the type (`T::from_f64`)."""
    return dt(v)


def slip_form(dt: type, x: Num, rl: Num, rg: Num, s: Num) -> Num:
    """Return the void fraction from a slip ratio: a / (a + S (1 - x) rho_g) with a = x rho_l."""
    one = dt(1)
    a = x * rl
    return a / (a + s * (one - x) * rg)


def homogeneous_void_fraction(dt: type, x: Num, rl: Num, rg: Num, *_: Num) -> Num:
    """Seed method: the slip form with S = 1, written a / (a + (1 - x) rho_g)."""
    a = x * rl
    return a / (a + (dt(1) - x) * rg)


def homogeneous_density(dt: type, x: Num, rl: Num, rg: Num, *_: Num) -> Num:
    """Seed method: rho_g / (x + (1 - x) (rho_g / rho_l))."""
    return rg / (x + (dt(1) - x) * (rg / rl))


def mcadams_viscosity(dt: type, x: Num, _rl: Num, _rg: Num, ml: Num, mg: Num) -> Num:
    """Seed method: mu_g / (x + (1 - x) (mu_g / mu_l))."""
    return mg / (x + (dt(1) - x) * (mg / ml))


def xtt(dt: type, x: Num, rl: Num, rg: Num, ml: Num, mg: Num) -> Num:
    """Seed method: ((1 - x) / x)^0.9 * sqrt(rho_g / rho_l) * (mu_l / mu_g)^0.1."""
    one = dt(1)
    return (((one - x) / x) ** c(dt, 0.9)) * np.sqrt(rg / rl) * ((ml / mg) ** c(dt, 0.1))


def slip_void_fraction(dt: type, x: Num, rl: Num, rg: Num, _ml: Num, _mg: Num, s: Num) -> Num:
    """Seed method: the slip form."""
    return slip_form(dt, x, rl, rg, s)


def zivi(dt: type, x: Num, rl: Num, rg: Num, *_: Num) -> Num:
    """Row method: S = cbrt(rho_l / rho_g)."""
    return slip_form(dt, x, rl, rg, np.cbrt(rl / rg))


def chisholm(dt: type, x: Num, rl: Num, rg: Num, *_: Num) -> Num:
    """Row method: S = sqrt(1 + x (rho_l / rho_g - 1))."""
    one = dt(1)
    return slip_form(dt, x, rl, rg, np.sqrt(one + x * (rl / rg - one)))


def smith(dt: type, x: Num, rl: Num, rg: Num, *_: Num) -> Num:
    """Row method: S = K + (1 - K) sqrt((x r + K (1 - x)) / (x + K (1 - x))), r = rho_l / rho_g."""
    one, k = dt(1), c(dt, 0.4)
    q = k * (one - x)
    s = k + (one - k) * np.sqrt((x * (rl / rg) + q) / (x + q))
    return slip_form(dt, x, rl, rg, s)


def armand(dt: type, x: Num, rl: Num, rg: Num, *_: Num) -> Num:
    """Row method: 0.833 times the homogeneous void fraction."""
    return c(dt, 0.833) * homogeneous_void_fraction(dt, x, rl, rg)


def lm_void(dt: type, x: Num, rl: Num, rg: Num, ml: Num, mg: Num) -> Num:
    """Row method: 1 / (1 + 0.28 Xtt^0.71), Xtt by the seed method (infinite at x = 0)."""
    one = dt(1)
    t = xtt(dt, x, rl, rg, ml, mg)
    return one / (one + c(dt, 0.28) * t ** c(dt, 0.71))


def drift(dt: type, x: Num, rl: Num, rg: Num, _ml: Num, _mg: Num, gm: Num, c0: Num,
          vgj: Num) -> Num:
    """Row method: x / (C0 (x + (1 - x) (rho_g / rho_l)) + rho_g v_gj / G)."""
    one = dt(1)
    return x / (c0 * (x + (one - x) * (rg / rl)) + rg * vgj / gm)


def rouhani(dt: type, x: Num, rl: Num, rg: Num, ml: Num, mg: Num, sigma: Num, gm: Num,
            g: Num) -> Num:
    """Row method: C0 = 1 + 0.12 (1 - x), v_gj = 1.18 (1 - x) sqrt(sqrt(g sigma (dr / rl) / rl))."""
    one = dt(1)
    w = one - x
    c0 = one + c(dt, 0.12) * w
    vgj = c(dt, 1.18) * w * np.sqrt(np.sqrt(g * sigma * ((rl - rg) / rl) / rl))
    return drift(dt, x, rl, rg, ml, mg, gm, c0, vgj)


def martinelli(_dt: type, dl: Num, dg: Num) -> Num:
    """Row method: sqrt(dp_l) / sqrt(dp_g)."""
    return np.sqrt(dl) / np.sqrt(dg)


def liquid_mult(dt: type, xm: Num, cc: Num) -> Num:
    """Row method: r = 1 / X; 1 + r (C + r)."""
    one = dt(1)
    r = one / xm
    return one + r * (cc + r)


def gas_mult(dt: type, xm: Num, cc: Num) -> Num:
    """Row method: 1 + X (C + X)."""
    return dt(1) + xm * (cc + xm)


def lm_gradient(_dt: type, dl: Num, dg: Num, cc: Num) -> Num:
    """Row method: dp_l + C sqrt(dp_l) sqrt(dp_g) + dp_g."""
    return dl + cc * np.sqrt(dl) * np.sqrt(dg) + dg


def friedel(dt: type, x: Num, rl: Num, rg: Num, ml: Num, mg: Num, sigma: Num, gm: Num,
            d: Num, flo: Num, fgo: Num, g: Num) -> Num:
    """Row method (module doc of src/friedel.rs), with (mu_l - mu_g) / mu_l for 1 - mu_g / mu_l."""
    one = dt(1)
    w = one - x
    rh = homogeneous_density(dt, x, rl, rg)
    e = w * w + x * x * ((rl / rg) * (fgo / flo))
    f = x ** c(dt, 0.78) * w ** c(dt, 0.224)
    h = ((rl / rg) ** c(dt, 0.91) * (mg / ml) ** c(dt, 0.19)
         * ((ml - mg) / ml) ** c(dt, 0.7))
    fr = froude(dt, gm, rh, d, g)
    we = weber(dt, gm, rh, d, sigma)
    return e + c(dt, 3.24) * f * h / (fr ** c(dt, 0.045) * we ** c(dt, 0.035))


def froude(_dt: type, gm: Num, rho: Num, d: Num, g: Num) -> Num:
    """Row method: v = G / rho; v * v / (g D)."""
    v = gm / rho
    return v * v / (g * d)


def weber(_dt: type, gm: Num, rho: Num, d: Num, sigma: Num) -> Num:
    """Row method: G (G / rho) D / sigma."""
    return gm * (gm / rho) * d / sigma


def friction_gradient(dt: type, f: Num, gm: Num, d: Num, rho: Num) -> Num:
    """Row method: f G (G / rho) / (2 D)."""
    return f * gm * (gm / rho) / (dt(2) * d)


def msh(dt: type, x: Num, a: Num, b: Num) -> Num:
    """Row method: (A + 2 (B - A) x) cbrt(1 - x) + B x^3 (x^3 as x * x * x)."""
    one, two = dt(1), dt(2)
    return (a + two * (b - a) * x) * np.cbrt(one - x) + b * (x * x * x)


def void_density(dt: type, al: Num, rl: Num, rg: Num, *_: Num) -> Num:
    """Row method: alpha rho_g + (1 - alpha) rho_l."""
    return al * rg + (dt(1) - al) * rl


def momentum_density(dt: type, x: Num, al: Num, rl: Num, rg: Num, *_: Num) -> Num:
    """Row method: 1 / (x^2 / (alpha rho_g) + (1 - x)^2 / ((1 - alpha) rho_l))."""
    one = dt(1)
    w = one - x
    return one / (x * x / (al * rg) + w * w / ((one - al) * rl))


def hydrostatic(dt: type, al: Num, rl: Num, rg: Num, _ml: Num, _mg: Num, g: Num,
                s: Num) -> Num:
    """Row method: the void-weighted density times g times sin(theta)."""
    return void_density(dt, al, rl, rg) * g * s


def gas_velocity(_dt: type, x: Num, al: Num, _rl: Num, rg: Num, _ml: Num, _mg: Num,
                 gm: Num) -> Num:
    """Row method: G x / (rho_g alpha)."""
    return gm * x / (rg * al)


def liquid_velocity(dt: type, x: Num, al: Num, rl: Num, _rg: Num, _ml: Num, _mg: Num,
                    gm: Num) -> Num:
    """Row method: G (1 - x) / (rho_l (1 - alpha))."""
    one = dt(1)
    return gm * (one - x) / (rl * (one - al))


def sup_gas(_dt: type, x: Num, _rl: Num, rg: Num, _ml: Num, _mg: Num, gm: Num) -> Num:
    """Row method: G x / rho_g."""
    return gm * x / rg


def sup_liquid(dt: type, x: Num, rl: Num, _rg: Num, _ml: Num, _mg: Num, gm: Num) -> Num:
    """Row method: G (1 - x) / rho_l."""
    return gm * (dt(1) - x) / rl


def eq_quality(_dt: type, h: Num, hl: Num, hg: Num) -> Num:
    """Row method: (h - h_l) / (h_g - h_l)."""
    return (h - hl) / (hg - hl)


def slip_quality(dt: type, al: Num, rl: Num, rg: Num, _ml: Num, _mg: Num, s: Num) -> Num:
    """Row method: a / (a + (1 - alpha) rho_l) with a = alpha S rho_g."""
    a = al * s * rg
    return a / (a + (dt(1) - al) * rl)


def slip_ratio(dt: type, x: Num, al: Num, rl: Num, rg: Num, *_: Num) -> Num:
    """Row method: (x (1 - alpha)) / ((1 - x) alpha) * (rho_l / rho_g)."""
    one = dt(1)
    return (x * (one - al)) / ((one - x) * al) * (rl / rg)


MIRRORS: dict[str, Mirror] = {
    "homogeneous_void_fraction": homogeneous_void_fraction,
    "homogeneous_density": homogeneous_density,
    "mcadams_viscosity": mcadams_viscosity,
    "lockhart_martinelli_xtt": xtt,
    "slip_void_fraction": slip_void_fraction,
    "zivi_void_fraction": zivi,
    "chisholm_void_fraction": chisholm,
    "smith_void_fraction": smith,
    "armand_void_fraction": armand,
    "lockhart_martinelli_void_fraction": lm_void,
    "drift_flux_void_fraction": drift,
    "rouhani_axelsson_void_fraction": rouhani,
    "martinelli_parameter": martinelli,
    "chisholm_liquid_multiplier": liquid_mult,
    "chisholm_gas_multiplier": gas_mult,
    "lockhart_martinelli_gradient": lm_gradient,
    "friedel_multiplier": friedel,
    "two_phase_froude_number": froude,
    "two_phase_weber_number": weber,
    "friction_gradient": friction_gradient,
    "muller_steinhagen_heck_gradient": msh,
    "void_weighted_density": void_density,
    "momentum_density": momentum_density,
    "hydrostatic_gradient": hydrostatic,
    "gas_velocity": gas_velocity,
    "liquid_velocity": liquid_velocity,
    "superficial_gas_velocity": sup_gas,
    "superficial_liquid_velocity": sup_liquid,
    "equilibrium_quality": eq_quality,
    "slip_quality": slip_quality,
    "slip_ratio": slip_ratio,
}
