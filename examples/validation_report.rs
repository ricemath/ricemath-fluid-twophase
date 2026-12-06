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

// Checked fixture replay for the report executable; test-only helpers stay in tests/common.
mod common {
    use std::collections::HashMap;
    use std::fs;
    use std::io::{self, Write};
    use std::path::PathBuf;

    use ricemath_fluid_twophase::{Error, Float, Phases};

    /// One fixture file: the column names and the data rows (the header lines `#` are skipped).
    pub(crate) struct Table {
        pub(crate) name: String,
        pub(crate) columns: Vec<String>,
        pub(crate) rows: Vec<Vec<String>>,
    }

    impl Table {
        /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
        pub(crate) fn read<T: Float>() -> io::Result<Self> {
            if T::MANTISSA_DIGITS == 53 {
                Self::read_file("values.tsv")
            } else {
                Self::read_file("values_f32.tsv")
            }
        }

        /// Reads `tests/fixtures/<name>`.
        pub(crate) fn read_file(name: &str) -> io::Result<Self> {
            let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
                .iter()
                .collect();
            let text = fs::read_to_string(&path)?;
            let mut lines = text.lines().filter(|l| !l.starts_with('#'));
            let columns: Vec<String> = lines
                .next()
                .ok_or_else(|| io::Error::other(format!("{name}: no column line")))?
                .split('\t')
                .map(str::to_string)
                .collect();
            let rows: Vec<io::Result<Vec<String>>> = lines
                .map(|l| {
                    let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                    if f.len() != columns.len() {
                        return Err(io::Error::other(format!("{name}: bad row {l:?}")));
                    }
                    Ok(f)
                })
                .collect();
            Ok(Self {
                name: name.to_string(),
                columns,
                rows: rows.into_iter().collect::<io::Result<_>>()?,
            })
        }

        /// The index of a column.
        pub(crate) fn col(&self, column: &str) -> io::Result<usize> {
            self.columns
                .iter()
                .position(|c| c == column)
                .ok_or_else(|| io::Error::other(format!("{}: no column {column}", self.name)))
        }

        fn field<'a>(&self, row: &'a [String], column: &str) -> io::Result<&'a str> {
            row.get(self.col(column)?)
                .map(String::as_str)
                .ok_or_else(|| io::Error::other(format!("{}: missing field {column}", self.name)))
        }
    }

    /// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
    pub(crate) fn num(field: &str) -> io::Result<f64> {
        field
            .parse()
            .map_err(|e| io::Error::other(format!("bad number {field:?}: {e}")))
    }

    /// `err <= bound` (false for NaN): the form of every bound check of the helper.
    pub(crate) fn within(err: f64, bound: f64) -> bool {
        err <= bound
    }

    /// The machine epsilon of `T` as `f64`.
    pub(crate) fn eps<T: Float>() -> f64 {
        T::EPSILON.to_f64()
    }

    /// Panics with the list of failures, if there is one.
    pub(crate) fn finish(file: &str, failures: &[String]) {
        assert!(
            failures.is_empty(),
            "{file}: {} failed rows:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }

    /// The arguments of a row (the column `args`, numbers separated by one space), in the order
    /// of the signature, converted to `T` (exact: the f32 file holds f32 values).
    pub(crate) fn args<T: Float>(t: &Table, r: &[String]) -> io::Result<Vec<T>> {
        t.field(r, "args")?
            .split(' ')
            .map(|f| num(f).map(T::from_f64))
            .collect()
    }

    /// The `Phases` value of the four arguments `a[i]` .. `a[i + 3]` (`rho_liquid`, `rho_gas`,
    /// `mu_liquid`, `mu_gas`); its error is the error of the row when a property is not valid.
    pub(crate) fn phases<T: Float>(a: &[T], i: usize) -> Result<Phases<T>, Error> {
        let Some([rho_liquid, rho_gas, mu_liquid, mu_gas, ..]) = a.get(i..) else {
            return Err(Error::InvalidInput {
                name: "args",
                reason: "fixture arguments do not contain phase properties",
            });
        };
        Phases::new(*rho_liquid, *rho_gas, *mu_liquid, *mu_gas)
    }

    /// Counts and error bounds collected by a fixture replay.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub(crate) struct Report {
        /// The rows of the function.
        pub(crate) rows: usize,
        /// The rows that must give an error (`NoValue` or `InvalidInput`).
        pub(crate) error_rows: usize,
        /// The rows with a route X value.
        pub(crate) x_rows: usize,
        /// The steps of the monotonic check.
        pub(crate) mono_steps: usize,
        /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
        pub(crate) worst: f64,
    }

    /// True when `got` is the error that the column `error` names.
    pub(crate) fn is_error<T: Float>(error: &str, got: &Result<T, Error>) -> bool {
        if let Some(want) = error.strip_prefix("InvalidInput:") {
            matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want)
        } else {
            error == "NoValue" && matches!(got, Err(Error::NoValue { .. }))
        }
    }

    /// The state of one replay: the report, the failures, and the last value and bound of each
    /// monotonic group.
    struct Replay {
        report: Report,
        failures: Vec<String>,
        last: HashMap<String, (f64, f64)>,
    }

    impl Replay {
        /// Checks one value row: routes O, X and P.
        fn value_row<T: Float>(
            &mut self,
            t: &Table,
            r: &[String],
            at: &str,
            y: f64,
        ) -> io::Result<()> {
            let o = num(t.field(r, "o")?)?;
            let unit = eps::<T>() * num(t.field(r, "scale")?)?;
            let bound = num(t.field(r, "k")?)? * unit;
            if unit > 0.0 {
                self.report.worst = self.report.worst.max((y - o).abs() / unit);
            }
            if !within((y - o).abs(), bound) {
                self.failures.push(format!(
                    "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
                    (y - o).abs()
                ));
            }
            let reference = t.field(r, "x")?;
            if reference != "-" {
                let x = num(reference)?;
                self.report.x_rows += 1;
                if !within((y - x).abs(), bound + (x - o).abs()) {
                    self.failures
                        .push(format!("{at}: route X: got {y:e}, route X {x:e}"));
                }
            }
            let mono = t.field(r, "mono")?;
            if mono == "up" || mono == "down" {
                let a = t.field(r, "args")?;
                let key = a.split_once(' ').map_or("", |(_, rest)| rest).to_string();
                if let Some(&(py, pb)) = self.last.get(&key) {
                    self.report.mono_steps += 1;
                    let step = if mono == "up" { py - y } else { y - py };
                    if !within(step, 2.0 * bound.max(pb)) {
                        self.failures
                            .push(format!("{at}: route P: not {mono}: {py:e} then {y:e}"));
                    }
                }
                self.last.insert(key, (y, bound));
            }
            Ok(())
        }
    }

    /// Replays every row of `function` through `f(args)`.
    ///
    /// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
    ///   that error with that name.
    /// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give
    ///   exactly `o`).
    /// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
    /// - Route P, column `mono` (`up` or `down`): over the rows with the same arguments after
    ///   the first, in the order of the file, no step against the direction larger than
    ///   `2 * k * eps * scale` (the larger bound of the two rows).
    pub(crate) fn replay<T: Float, F: Fn(&[T]) -> Result<T, Error>>(
        function: &str,
        f: F,
    ) -> io::Result<Report> {
        let t = Table::read::<T>()?;
        let mut state = Replay {
            report: Report::default(),
            failures: Vec::new(),
            last: HashMap::new(),
        };
        for r in &t.rows {
            if t.field(r, "function")? != function {
                continue;
            }
            state.report.rows += 1;
            let a = args::<T>(&t, r)?;
            let at = format!(
                "{} {function} args={:?}",
                t.name,
                a.iter().map(|v| v.to_f64()).collect::<Vec<_>>()
            );
            let got = f(&a);
            let error = t.field(r, "error")?;
            if error != "-" {
                state.report.error_rows += 1;
                if !is_error(error, &got) {
                    state
                        .failures
                        .push(format!("{at}: expected {error}, got {got:?}"));
                }
                continue;
            }
            match got {
                Ok(y) => state.value_row::<T>(&t, r, &at, y.to_f64())?,
                Err(err) => state
                    .failures
                    .push(format!("{at}: expected a value, got the error {err:?}")),
            }
        }
        assert!(state.report.rows > 0, "{}: no rows of {function}", t.name);
        finish(&t.name, &state.failures);
        writeln!(io::stderr(), "{} {function}: {:?}", t.name, state.report)?;
        Ok(state.report)
    }

    #[cfg(test)]
    mod tests {
        use super::{Table, num, phases};

        #[test]
        fn given_missing_fixture_field_when_read_then_error() {
            let table = Table {
                name: "test".to_string(),
                columns: vec!["args".to_string()],
                rows: Vec::new(),
            };
            assert!(table.field(&[], "args").is_err());
            assert!(table.field(&[], "absent").is_err());
        }

        #[test]
        fn given_invalid_number_when_parsed_then_error() {
            assert!(num("invalid").is_err());
        }

        #[test]
        fn given_short_phase_arguments_when_built_then_error() {
            for offset in [0, 1, usize::MAX] {
                assert!(phases(&[1000.0_f64, 1.0, 1e-3], offset).is_err());
            }
        }
    }
}

// Destructure each fixture signature so argument access is checked without indexing.
macro_rules! replay {
    ($function:ident; $a:ident [$($arg:pat),*] => ($($value:expr),+)) => {
        (stringify!($function), common::replay::<T, _>(stringify!($function), |$a| {
            let [$($arg),*] = *$a else {
                return Err(Error::InvalidInput {
                    name: "args",
                    reason: "fixture arguments do not match the function signature",
                });
            };
            $function($($value),+)
        })?)
    };
}

fn basic_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 5]> {
    Ok([
        replay! { homogeneous_void_fraction; a [a0, _, _, _, _] => (a0, common::phases(a, 1)?) },
        replay! { homogeneous_density; a [a0, _, _, _, _] => (a0, common::phases(a, 1)?) },
        replay! { mcadams_viscosity; a [a0, _, _, _, _] => (a0, common::phases(a, 1)?) },
        replay! { lockhart_martinelli_xtt; a [a0, _, _, _, _] => (a0, common::phases(a, 1)?) },
        replay! { slip_void_fraction; a [a0, _, _, _, _, a5] => (a0, common::phases(a, 1)?, a5) },
    ])
}

fn void_slip_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 5]> {
    Ok([
        replay! { zivi_void_fraction; a [a0, _, _, _, _] => (a0, common::phases(a, 1)?) },
        replay! { chisholm_void_fraction; a [a0, _, _, _, _] => (a0, common::phases(a, 1)?) },
        replay! { smith_void_fraction; a [a0, _, _, _, _] => (a0, common::phases(a, 1)?) },
        replay! { armand_void_fraction; a [a0, _, _, _, _] => (a0, common::phases(a, 1)?) },
        replay! { lockhart_martinelli_void_fraction; a [a0, _, _, _, _] => (a0, common::phases(a, 1)?) },
    ])
}

fn void_drift_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 2]> {
    Ok([
        replay! { drift_flux_void_fraction; a [a0, _, _, _, _, a5, a6, a7] => (a0, common::phases(a, 1)?, a5, a6, a7) },
        replay! { rouhani_axelsson_void_fraction; a [a0, _, _, _, _, a5, a6, a7] => (a0, common::phases(a, 1)?, a5, a6, a7) },
    ])
}

fn chisholm_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 4]> {
    Ok([
        replay! { martinelli_parameter; a [a0, a1] => (a0, a1) },
        replay! { chisholm_liquid_multiplier; a [a0, a1] => (a0, a1) },
        replay! { chisholm_gas_multiplier; a [a0, a1] => (a0, a1) },
        replay! { lockhart_martinelli_gradient; a [a0, a1, a2] => (a0, a1, a2) },
    ])
}

fn friedel_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 3]> {
    Ok([
        replay! { friedel_multiplier; a [a0, _, _, _, _, a5, a6, a7, a8, a9, a10] => (a0, common::phases(a, 1)?, a5, a6, a7, a8, a9, a10) },
        replay! { two_phase_froude_number; a [a0, a1, a2, a3] => (a0, a1, a2, a3) },
        replay! { two_phase_weber_number; a [a0, a1, a2, a3] => (a0, a1, a2, a3) },
    ])
}

fn gradient_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 2]> {
    Ok([
        replay! { friction_gradient; a [a0, a1, a2, a3] => (a0, a1, a2, a3) },
        replay! { muller_steinhagen_heck_gradient; a [a0, a1, a2] => (a0, a1, a2) },
    ])
}

fn separated_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 5]> {
    Ok([
        replay! { void_weighted_density; a [a0, _, _, _, _] => (a0, common::phases(a, 1)?) },
        replay! { momentum_density; a [a0, a1, _, _, _, _] => (a0, a1, common::phases(a, 2)?) },
        replay! { hydrostatic_gradient; a [a0, _, _, _, _, a5, a6] => (a0, common::phases(a, 1)?, a5, a6) },
        replay! { gas_velocity; a [a0, a1, _, _, _, _, a6] => (a0, a1, common::phases(a, 2)?, a6) },
        replay! { liquid_velocity; a [a0, a1, _, _, _, _, a6] => (a0, a1, common::phases(a, 2)?, a6) },
    ])
}

fn flow_reports<T: Float>() -> io::Result<[(&'static str, common::Report); 5]> {
    Ok([
        replay! { superficial_gas_velocity; a [a0, _, _, _, _, a5] => (a0, common::phases(a, 1)?, a5) },
        replay! { superficial_liquid_velocity; a [a0, _, _, _, _, a5] => (a0, common::phases(a, 1)?, a5) },
        replay! { equilibrium_quality; a [a0, a1, a2] => (a0, a1, a2) },
        replay! { slip_quality; a [a0, _, _, _, _, a5] => (a0, common::phases(a, 1)?, a5) },
        replay! { slip_ratio; a [a0, a1, _, _, _, _] => (a0, a1, common::phases(a, 2)?) },
    ])
}

fn reports<T: Float>() -> io::Result<impl Iterator<Item = (&'static str, common::Report)>> {
    Ok(basic_reports::<T>()?
        .into_iter()
        .chain(void_slip_reports::<T>()?)
        .chain(void_drift_reports::<T>()?)
        .chain(chisholm_reports::<T>()?)
        .chain(friedel_reports::<T>()?)
        .chain(gradient_reports::<T>()?)
        .chain(separated_reports::<T>()?)
        .chain(flow_reports::<T>()?))
}

fn write_report(output: &mut impl Write) -> io::Result<()> {
    let doubles = reports::<f64>()?;
    let singles = reports::<f32>()?;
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

#[cfg(test)]
mod tests {
    use super::write_report;
    use std::io;

    #[test]
    fn given_all_fixtures_when_report_written_then_bytes_match() -> io::Result<()> {
        let mut output = Vec::new();
        write_report(&mut output)?;
        assert_eq!(output, include_bytes!("../docs/validation-report.json"));
        Ok(())
    }

    #[test]
    fn given_full_output_when_report_written_then_io_error() {
        let mut output = io::Cursor::new([]);
        assert!(write_report(&mut output).is_err());
    }
}
