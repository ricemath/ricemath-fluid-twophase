use super::{chisholm_b_coefficient, chisholm_b_gradient, chisholm_b_multiplier};
use crate::error::Error;
use crate::float::Float;
use crate::uncertain::exactly_eq;
use crate::uncertain::{
    Measured, Meta, Propagated, Unavailable, Uncertain, UncertainError, eval, measure_all, no_slope,
};

// ---- uncertain forms of the B method ----

/// The six formula regions of the B coefficient as boxes in (gamma, `mass_flux`).
const B_BOXES: [([f64; 2], [f64; 2]); 6] = [
    ([0.0, 9.5], [0.0, 500.0]),
    ([0.0, 9.5], [500.0, 1900.0]),
    ([0.0, 9.5], [1900.0, f64::INFINITY]),
    ([9.5, 28.0], [0.0, 600.0]),
    ([9.5, 28.0], [600.0, f64::INFINITY]),
    ([28.0, f64::INFINITY], [0.0, f64::INFINITY]),
];

/// The region used by the plain function.
fn b_home(g: f64, mass_flux: f64) -> usize {
    if g <= 9.5 {
        if mass_flux <= 500.0 {
            0
        } else if mass_flux < 1900.0 {
            1
        } else {
            2
        }
    } else if g <= 28.0 {
        if mass_flux <= 600.0 { 3 } else { 4 }
    } else {
        5
    }
}

/// Value and slopes `(B, dB/dgamma, dB/dG)` of region `k`, also outside the box of `k`.
fn b_side(k: usize, g: f64, mf: f64) -> (f64, f64, f64) {
    let sq = libm::sqrt(mf);
    match k {
        0 => (4.8, 0.0, 0.0),
        1 => (2400.0 / mf, 0.0, -2400.0 / (mf * mf)),
        2 => (55.0 / sq, 0.0, -27.5 / (mf * sq)),
        3 => {
            let b = 520.0 / g / sq;
            (b, -b / g, -0.5 * b / mf)
        }
        4 => (21.0 / g, -21.0 / (g * g), 0.0),
        _ => {
            let b = 15000.0 / g / g / sq;
            (b, -2.0 * b / g, -0.5 * b / mf)
        }
    }
}

/// Standard deviation of the output for the gradient `grad` and the standard deviations `u`.
fn b_std<const N: usize>(grad: &[f64; N], u: &[f64; N], corr: Option<&[[f64; N]; N]>) -> f64 {
    crate::uncertain::std_of(grad, u, corr)
}

/// The two numbers have the same bits as numbers (the region boxes are constants).
fn same_box(a: [f64; 2], b: [f64; 2]) -> bool {
    a.iter().zip(&b).all(|(x, y)| exactly_eq(*x, *y))
}

type BSeam = Option<(f64, &'static str)>;

/// Seam analysis of the B regions. `sds` are the standard deviations of gamma and of
/// `mass_flux`. `value(k, gamma, mass_flux)` is the output of region `k`; `grad(k)` its full gradient.
fn b_seam<const N: usize>(
    point: (f64, f64),
    sds: (f64, f64),
    u: &[f64; N],
    corr: Option<&[[f64; N]; N]>,
    value: &dyn Fn(usize, f64, f64) -> f64,
    grad: &dyn Fn(usize) -> [f64; N],
) -> Result<([f64; N], BSeam), UncertainError> {
    let (g, mf) = point;
    let (ug, um) = sds;
    let home = b_home(g, mf);
    let mut best = grad(home);
    let mut u_best = b_std(&best, u, corr);
    let mut step = 0.0_f64;
    let mut input = None;
    let Some(&(gh, mh)) = B_BOXES.get(home) else {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "no region for the B coefficient",
        }));
    };
    for (k, &(gb, mb)) in B_BOXES.iter().enumerate() {
        if k == home {
            continue;
        }
        let dg = !same_box(gb, gh);
        let dm = !same_box(mb, mh);
        let inside = |x: f64, r: [f64; 2]| x > r[0] && x < r[1];
        if (dg && ug == 0.0 && !inside(g, gb)) || (dm && um == 0.0 && !inside(mf, mb)) {
            continue;
        }
        let hit_g = g - 2.0 * ug <= gb[1] && g + 2.0 * ug >= gb[0];
        let hit_m = mf - 2.0 * um <= mb[1] && mf + 2.0 * um >= mb[0];
        if !(hit_g && hit_m) {
            continue;
        }
        let gc = g.clamp(gb[0].max(f64::MIN_POSITIVE), gb[1]);
        let mc = mf.clamp(mb[0].max(f64::MIN_POSITIVE), mb[1]);
        step = step.max(libm::fabs(value(k, gc, mc) - value(home, gc, mc)));
        let gk = grad(k);
        let uk = b_std(&gk, u, corr);
        if uk > u_best {
            u_best = uk;
            best = gk;
        }
        if input.is_none() {
            input = Some(if dg { "gamma" } else { "mass_flux" });
        }
    }
    match input {
        Some(name) if u_best > 0.0 => {
            if step > 0.01 * u_best {
                Err(UncertainError::Unavailable(Unavailable {
                    reason: "jump of the B coefficient where its formula changes",
                }))
            } else {
                Ok((best, Some((step, name))))
            }
        }
        _ => Ok((grad(home), None)),
    }
}

const CHISHOLM_B_COEFFICIENT_META: Meta<2> = Meta {
    names: ["gamma", "mass_flux"],
    reasons: no_slope!("gamma", "mass_flux"),
    lo: [0.0; 2],
    hi: [f64::INFINITY; 2],
};

fn chisholm_b_coefficient_uncertain<T: Float>(
    m: [Measured<T>; 2],
    corr: Option<&[[f64; 2]; 2]>,
    plain: Result<T, Error>,
    strict: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let a = [m[0].value().to_f64(), m[1].value().to_f64()];
    let u = [m[0].std_dev().to_f64(), m[1].std_dev().to_f64()];
    if let Err(e) = plain {
        return Err(UncertainError::Plain(e));
    }
    let side = |k: usize| {
        let (_, dg, dm) = b_side(k, a[0], a[1]);
        [dg, dm]
    };
    let (grad, seam) = b_seam(
        (a[0], a[1]),
        (u[0], u[1]),
        &u,
        corr,
        &|k, g, mf| b_side(k, g, mf).0,
        &side,
    )?;
    eval(
        m,
        corr,
        &CHISHOLM_B_COEFFICIENT_META,
        plain,
        grad,
        seam,
        strict,
    )
}

/// `chisholm_b_coefficient` with an uncertainty: one [`Measured`] for each input, in the order of the
/// plain function. The value has the bits of the plain result. Where the formula changes, within
/// 2 standard deviations of the nominal point, a small step gives the `near_limit` warning and
/// `std_dev + step`; a larger step gives [`UncertainError::Unavailable`].
///
/// # Usage
///
/// Use it to carry the uncertainty of `gamma` and `mass_flux` to the coefficient. The plain call is
/// unchanged. The standard deviation has the unit of its input.
///
/// # Errors
/// The error of the plain call, or [`UncertainError::Unavailable`] at a jump.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::chisholm::chisholm_b_coefficient_u;
/// let r = chisholm_b_coefficient_u(
///     Measured::new(15.0_f64, 0.1).unwrap(),
///     Measured::new(1000.0_f64, 5.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_b_coefficient`]: the plain call.
/// # References
/// - Same method as `chisholm_b_coefficient`; see its References.
pub fn chisholm_b_coefficient_u<T: Float>(
    gamma: Measured<T>,
    mass_flux: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = chisholm_b_coefficient::<T>(gamma.value(), mass_flux.value());
    chisholm_b_coefficient_uncertain([gamma, mass_flux], None, plain, false).map(|p| p.output)
}

/// `chisholm_b_coefficient` with arrays of values and standard deviations and an optional correlation
/// matrix. It gives the output and the full gradient (of the side that gives the largest standard
/// deviation near a seam), also of an exact input.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `chisholm_b_coefficient`.
/// The standard deviation has the unit of its input.
///
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] at a jump.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_b_coefficient_propagate;
/// let p = chisholm_b_coefficient_propagate(&[15.0, 1000.0], &[0.1, 5.0], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_b_coefficient`]: the plain call.
/// # References
/// - Same method as `chisholm_b_coefficient`; see its References.
pub fn chisholm_b_coefficient_propagate(
    values: &[f64; 2],
    std_devs: &[f64; 2],
    correlation: Option<&[[f64; 2]; 2]>,
) -> Result<Propagated<f64, 2>, UncertainError> {
    let m = measure_all(values, std_devs, &CHISHOLM_B_COEFFICIENT_META.names)?;
    let plain = chisholm_b_coefficient::<f64>(values[0], values[1]);
    chisholm_b_coefficient_uncertain(m, correlation, plain, true)
}

const CHISHOLM_B_MULTIPLIER_META: Meta<4> = Meta {
    names: ["x", "dp_liquid_only", "dp_gas_only", "mass_flux"],
    reasons: no_slope!("x", "dp_liquid_only", "dp_gas_only", "mass_flux"),
    lo: [0.0, 0.0, 0.0, 0.0],
    hi: [1.0, f64::INFINITY, f64::INFINITY, f64::INFINITY],
};

/// Output and gradient of the multiplier (or of the gradient, `scaled`) for region `k`.
fn b_mult_side(k: usize, a: &[f64; 4], scaled: bool) -> (f64, [f64; 4]) {
    let [x, dpl, dpg, mf] = *a;
    let gamma = libm::sqrt(dpg) / libm::sqrt(dpl);
    let g2 = gamma * gamma;
    let (coef, slope_g, slope_m) = b_side(k, gamma, mf);
    let area = x * (1.0 - x);
    let p = libm::pow(area, 0.875);
    let t = coef * p + libm::pow(x, 1.75);
    let dx = (g2 - 1.0)
        * (coef * 0.875 * libm::pow(area, -0.125) * (1.0 - 2.0 * x) + 1.75 * libm::pow(x, 0.75));
    let dl = t * (-g2 / dpl) + (g2 - 1.0) * p * slope_g * (-gamma / (2.0 * dpl));
    let dg = t * (g2 / dpg) + (g2 - 1.0) * p * slope_g * (gamma / (2.0 * dpg));
    let dm = (g2 - 1.0) * p * slope_m;
    let v = 1.0 + (g2 - 1.0) * t;
    if scaled {
        (v * dpl, [dx * dpl, dl * dpl + v, dg * dpl, dm * dpl])
    } else {
        (v, [dx, dl, dg, dm])
    }
}

fn chisholm_b_multiplier_uncertain<T: Float>(
    m: [Measured<T>; 4],
    corr: Option<&[[f64; 4]; 4]>,
    plain: Result<T, Error>,
    strict: bool,
    scaled: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let a: [f64; 4] = m.map(|x| x.value().to_f64());
    let u: [f64; 4] = m.map(|x| x.std_dev().to_f64());
    if let Err(e) = plain {
        return Err(UncertainError::Plain(e));
    }
    let gamma = libm::sqrt(a[2]) / libm::sqrt(a[1]);
    let dgamma = [0.0, -gamma / (2.0 * a[1]), gamma / (2.0 * a[2]), 0.0];
    let ug = b_std(&dgamma, &u, corr);
    let side = |k: usize| b_mult_side(k, &a, scaled).1;
    let value = |k: usize, g: f64, mf: f64| {
        let moved = [a[0], a[1], g * g * a[1], mf];
        b_mult_side(k, &moved, scaled).0
    };
    let (grad, seam) = b_seam((gamma, a[3]), (ug, u[3]), &u, corr, &value, &side)?;
    eval(
        m,
        corr,
        &CHISHOLM_B_MULTIPLIER_META,
        plain,
        grad,
        seam,
        strict,
    )
}

/// `chisholm_b_multiplier` with an uncertainty: one [`Measured`] for each input, in the order of the
/// plain function. The value has the bits of the plain result. Where the B coefficient changes its
/// formula, within 2 standard deviations of the nominal point, a small step gives the `near_limit`
/// warning and `std_dev + step`; a larger step gives [`UncertainError::Unavailable`].
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the multiplier. The plain call is unchanged.
/// The standard deviation has the unit of its input.
///
/// # Errors
/// The error of the plain call, or [`UncertainError::Unavailable`] at a jump or where a slope is
/// not finite (x at 0 or 1 with a standard deviation).
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::chisholm::chisholm_b_multiplier_u;
/// let r = chisholm_b_multiplier_u(
///     Measured::new(0.3_f64, 0.003).unwrap(),
///     Measured::new(100.0_f64, 1.0).unwrap(),
///     Measured::new(400.0_f64, 4.0).unwrap(),
///     Measured::new(1000.0_f64, 5.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_b_multiplier`]: the plain call.
/// # References
/// - Same method as `chisholm_b_multiplier`; see its References.
pub fn chisholm_b_multiplier_u<T: Float>(
    x: Measured<T>,
    dp_liquid_only: Measured<T>,
    dp_gas_only: Measured<T>,
    mass_flux: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = chisholm_b_multiplier::<T>(
        x.value(),
        dp_liquid_only.value(),
        dp_gas_only.value(),
        mass_flux.value(),
    );
    let m = [x, dp_liquid_only, dp_gas_only, mass_flux];
    chisholm_b_multiplier_uncertain(m, None, plain, false, false).map(|p| p.output)
}

/// `chisholm_b_multiplier` with arrays of values and standard deviations and an optional correlation
/// matrix. It gives the output and the full gradient, also of an exact input.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `chisholm_b_multiplier`.
/// The standard deviation has the unit of its input.
///
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] at a jump or where a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_b_multiplier_propagate;
/// let v = [0.3, 100.0, 400.0, 1000.0];
/// let s = [0.003, 1.0, 4.0, 5.0];
/// let p = chisholm_b_multiplier_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_b_multiplier`]: the plain call.
/// # References
/// - Same method as `chisholm_b_multiplier`; see its References.
pub fn chisholm_b_multiplier_propagate(
    values: &[f64; 4],
    std_devs: &[f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    let m = measure_all(values, std_devs, &CHISHOLM_B_MULTIPLIER_META.names)?;
    let plain = chisholm_b_multiplier::<f64>(values[0], values[1], values[2], values[3]);
    chisholm_b_multiplier_uncertain(m, correlation, plain, true, false)
}

/// `chisholm_b_gradient` with an uncertainty: one [`Measured`] for each input, in the order of the
/// plain function. The value has the bits of the plain result. The seams are those of
/// [`chisholm_b_multiplier_u`].
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to the gradient. The plain call is unchanged.
/// The standard deviation has the unit of its input.
///
/// # Errors
/// The error of the plain call, or [`UncertainError::Unavailable`] at a jump or where a slope is
/// not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::uncertain::Measured;
/// use ricemath_fluid_twophase::chisholm::chisholm_b_gradient_u;
/// let r = chisholm_b_gradient_u(
///     Measured::new(0.3_f64, 0.003).unwrap(),
///     Measured::new(100.0_f64, 1.0).unwrap(),
///     Measured::new(400.0_f64, 4.0).unwrap(),
///     Measured::new(1000.0_f64, 5.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_b_gradient`]: the plain call.
/// # References
/// - Same method as `chisholm_b_gradient`; see its References.
pub fn chisholm_b_gradient_u<T: Float>(
    x: Measured<T>,
    dp_liquid_only: Measured<T>,
    dp_gas_only: Measured<T>,
    mass_flux: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let plain = chisholm_b_gradient::<T>(
        x.value(),
        dp_liquid_only.value(),
        dp_gas_only.value(),
        mass_flux.value(),
    );
    let m = [x, dp_liquid_only, dp_gas_only, mass_flux];
    chisholm_b_multiplier_uncertain(m, None, plain, false, true).map(|p| p.output)
}

/// `chisholm_b_gradient` with arrays of values and standard deviations and an optional correlation
/// matrix. It gives the output and the full gradient, also of an exact input.
///
/// # Usage
///
/// Use it to carry the uncertainty of the inputs to `chisholm_b_gradient`.
/// The standard deviation has the unit of its input.
///
/// # Errors
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`], the error of the plain
/// call, or [`UncertainError::Unavailable`] at a jump or where a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_fluid_twophase::chisholm::chisholm_b_gradient_propagate;
/// let v = [0.3, 100.0, 400.0, 1000.0];
/// let s = [0.003, 1.0, 4.0, 5.0];
/// let p = chisholm_b_gradient_propagate(&v, &s, None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`chisholm_b_gradient`]: the plain call.
/// # References
/// - Same method as `chisholm_b_gradient`; see its References.
pub fn chisholm_b_gradient_propagate(
    values: &[f64; 4],
    std_devs: &[f64; 4],
    correlation: Option<&[[f64; 4]; 4]>,
) -> Result<Propagated<f64, 4>, UncertainError> {
    let m = measure_all(values, std_devs, &CHISHOLM_B_MULTIPLIER_META.names)?;
    let plain = chisholm_b_gradient::<f64>(values[0], values[1], values[2], values[3]);
    chisholm_b_multiplier_uncertain(m, correlation, plain, true, true)
}
