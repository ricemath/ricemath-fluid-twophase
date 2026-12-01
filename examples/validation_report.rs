//! Replay every public function for f64 and f32 and write deterministic validation JSON.

use std::fs::File;
use std::io::{self, BufWriter, Write};

use ricemath_fluid_twophase::{
    Error, Float, armand_void_fraction, chisholm_gas_multiplier, chisholm_liquid_multiplier,
    chisholm_void_fraction, drift_flux_void_fraction, equilibrium_quality, friction_gradient,
    friedel_multiplier, gas_velocity, homogeneous_density, homogeneous_void_fraction,
    hydrostatic_gradient, liquid_velocity, lockhart_martinelli_gradient,
    lockhart_martinelli_void_fraction, lockhart_martinelli_xtt, martinelli_parameter,
    mcadams_viscosity, momentum_density, muller_steinhagen_heck_gradient,
    rouhani_axelsson_void_fraction, slip_quality, slip_ratio, slip_void_fraction,
    smith_void_fraction, superficial_gas_velocity, superficial_liquid_velocity,
    two_phase_froude_number, two_phase_weber_number, void_weighted_density, zivi_void_fraction,
};

#[expect(
    unused_imports,
    dead_code,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::print_stderr,
    reason = "shared test helper reused by the validation report example"
)]
#[path = "../tests/common/mod.rs"]
mod common;

// Destructure each fixture signature so argument access is checked without indexing.
macro_rules! replay {
    ($function:ident, $a:ident, [$($arg:pat),*], $call:expr) => {
        (stringify!($function), common::replay::<T, _>(stringify!($function), |$a| {
            let [$($arg),*] = *$a else {
                return Err(Error::InvalidInput {
                    name: "args",
                    reason: "fixture arguments do not match the function signature",
                });
            };
            $call
        }))
    };
}

fn basic_reports<T: Float>() -> [(&'static str, common::Report); 5] {
    [
        replay!(
            homogeneous_void_fraction,
            a,
            [a0, _, _, _, _],
            homogeneous_void_fraction(a0, common::phases(a, 1)?)
        ),
        replay!(
            homogeneous_density,
            a,
            [a0, _, _, _, _],
            homogeneous_density(a0, common::phases(a, 1)?)
        ),
        replay!(
            mcadams_viscosity,
            a,
            [a0, _, _, _, _],
            mcadams_viscosity(a0, common::phases(a, 1)?)
        ),
        replay!(
            lockhart_martinelli_xtt,
            a,
            [a0, _, _, _, _],
            lockhart_martinelli_xtt(a0, common::phases(a, 1)?)
        ),
        replay!(
            slip_void_fraction,
            a,
            [a0, _, _, _, _, a5],
            slip_void_fraction(a0, common::phases(a, 1)?, a5)
        ),
    ]
}

fn void_slip_reports<T: Float>() -> [(&'static str, common::Report); 5] {
    [
        replay!(
            zivi_void_fraction,
            a,
            [a0, _, _, _, _],
            zivi_void_fraction(a0, common::phases(a, 1)?)
        ),
        replay!(
            chisholm_void_fraction,
            a,
            [a0, _, _, _, _],
            chisholm_void_fraction(a0, common::phases(a, 1)?)
        ),
        replay!(
            smith_void_fraction,
            a,
            [a0, _, _, _, _],
            smith_void_fraction(a0, common::phases(a, 1)?)
        ),
        replay!(
            armand_void_fraction,
            a,
            [a0, _, _, _, _],
            armand_void_fraction(a0, common::phases(a, 1)?)
        ),
        replay!(
            lockhart_martinelli_void_fraction,
            a,
            [a0, _, _, _, _],
            lockhart_martinelli_void_fraction(a0, common::phases(a, 1)?)
        ),
    ]
}

fn void_drift_reports<T: Float>() -> [(&'static str, common::Report); 2] {
    [
        replay!(
            drift_flux_void_fraction,
            a,
            [a0, _, _, _, _, a5, a6, a7],
            drift_flux_void_fraction(a0, common::phases(a, 1)?, a5, a6, a7)
        ),
        replay!(
            rouhani_axelsson_void_fraction,
            a,
            [a0, _, _, _, _, a5, a6, a7],
            rouhani_axelsson_void_fraction(a0, common::phases(a, 1)?, a5, a6, a7)
        ),
    ]
}

fn chisholm_reports<T: Float>() -> [(&'static str, common::Report); 4] {
    [
        replay!(
            martinelli_parameter,
            a,
            [a0, a1],
            martinelli_parameter(a0, a1)
        ),
        replay!(
            chisholm_liquid_multiplier,
            a,
            [a0, a1],
            chisholm_liquid_multiplier(a0, a1)
        ),
        replay!(
            chisholm_gas_multiplier,
            a,
            [a0, a1],
            chisholm_gas_multiplier(a0, a1)
        ),
        replay!(
            lockhart_martinelli_gradient,
            a,
            [a0, a1, a2],
            lockhart_martinelli_gradient(a0, a1, a2)
        ),
    ]
}

fn friedel_reports<T: Float>() -> [(&'static str, common::Report); 3] {
    [
        replay!(
            friedel_multiplier,
            a,
            [a0, _, _, _, _, a5, a6, a7, a8, a9, a10],
            friedel_multiplier(a0, common::phases(a, 1)?, a5, a6, a7, a8, a9, a10)
        ),
        replay!(
            two_phase_froude_number,
            a,
            [a0, a1, a2, a3],
            two_phase_froude_number(a0, a1, a2, a3)
        ),
        replay!(
            two_phase_weber_number,
            a,
            [a0, a1, a2, a3],
            two_phase_weber_number(a0, a1, a2, a3)
        ),
    ]
}

fn gradient_reports<T: Float>() -> [(&'static str, common::Report); 2] {
    [
        replay!(
            friction_gradient,
            a,
            [a0, a1, a2, a3],
            friction_gradient(a0, a1, a2, a3)
        ),
        replay!(
            muller_steinhagen_heck_gradient,
            a,
            [a0, a1, a2],
            muller_steinhagen_heck_gradient(a0, a1, a2)
        ),
    ]
}

fn separated_reports<T: Float>() -> [(&'static str, common::Report); 5] {
    [
        replay!(
            void_weighted_density,
            a,
            [a0, _, _, _, _],
            void_weighted_density(a0, common::phases(a, 1)?)
        ),
        replay!(
            momentum_density,
            a,
            [a0, a1, _, _, _, _],
            momentum_density(a0, a1, common::phases(a, 2)?)
        ),
        replay!(
            hydrostatic_gradient,
            a,
            [a0, _, _, _, _, a5, a6],
            hydrostatic_gradient(a0, common::phases(a, 1)?, a5, a6)
        ),
        replay!(
            gas_velocity,
            a,
            [a0, a1, _, _, _, _, a6],
            gas_velocity(a0, a1, common::phases(a, 2)?, a6)
        ),
        replay!(
            liquid_velocity,
            a,
            [a0, a1, _, _, _, _, a6],
            liquid_velocity(a0, a1, common::phases(a, 2)?, a6)
        ),
    ]
}

fn flow_reports<T: Float>() -> [(&'static str, common::Report); 5] {
    [
        replay!(
            superficial_gas_velocity,
            a,
            [a0, _, _, _, _, a5],
            superficial_gas_velocity(a0, common::phases(a, 1)?, a5)
        ),
        replay!(
            superficial_liquid_velocity,
            a,
            [a0, _, _, _, _, a5],
            superficial_liquid_velocity(a0, common::phases(a, 1)?, a5)
        ),
        replay!(
            equilibrium_quality,
            a,
            [a0, a1, a2],
            equilibrium_quality(a0, a1, a2)
        ),
        replay!(
            slip_quality,
            a,
            [a0, _, _, _, _, a5],
            slip_quality(a0, common::phases(a, 1)?, a5)
        ),
        replay!(
            slip_ratio,
            a,
            [a0, a1, _, _, _, _],
            slip_ratio(a0, a1, common::phases(a, 2)?)
        ),
    ]
}

fn reports<T: Float>() -> impl Iterator<Item = (&'static str, common::Report)> {
    basic_reports::<T>()
        .into_iter()
        .chain(void_slip_reports::<T>())
        .chain(void_drift_reports::<T>())
        .chain(chisholm_reports::<T>())
        .chain(friedel_reports::<T>())
        .chain(gradient_reports::<T>())
        .chain(separated_reports::<T>())
        .chain(flow_reports::<T>())
}

fn write_report(output: &mut impl Write) -> io::Result<()> {
    let doubles = reports::<f64>();
    let singles = reports::<f32>();
    writeln!(output, "[")?;
    let mut entries = doubles
        .zip(singles)
        .flat_map(|(double, single)| [("f64", double), ("f32", single)])
        .peekable();
    while let Some((precision, (name, report))) = entries.next() {
        let comma = if entries.peek().is_some() { "," } else { "" };
        writeln!(
            output,
            "  {{\"name\":\"{name}\",\"type\":\"{precision}\",\"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}{comma}",
            report.rows, report.error_rows, report.x_rows, report.worst
        )?;
    }
    writeln!(output, "]")
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: validation_report <output.json>",
        )
    })?;
    let mut output = BufWriter::new(File::create(path)?);
    write_report(&mut output)?;
    output.flush()?;
    Ok(())
}
