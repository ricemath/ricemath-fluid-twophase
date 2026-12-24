//! Native reference stream for language binding fixture replays.
use ricemath_fluid_twophase::Float;
use ricemath_fluid_twophase_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, BufWriter, Write};

type Failure = Box<dyn core::error::Error>;

fn hex(values: &[f64]) -> String {
    values
        .iter()
        .map(|value| format!("{:016x}", value.to_bits()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn replay<T: Float>(
    text: &str,
    file: &str,
    precision: &str,
    writer: &mut impl Write,
) -> Result<usize, Failure> {
    let mut count = 0;
    for (line_number, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') || line.starts_with("function\t") {
            continue;
        }
        let mut columns = line.split('\t');
        let name = columns.next().ok_or("missing function")?;
        let input = columns.next().ok_or("missing arguments")?;
        let expected = columns.next().ok_or("missing error column")?;
        let function = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == name.as_bytes())
            .ok_or_else(|| format!("unknown fixture function {name}"))?;
        let args = input
            .split_whitespace()
            .map(str::parse::<f64>)
            .collect::<Result<Vec<_>, _>>()?;
        let mut results = Vec::new();
        let (status, field) = match call::<T>(u32::try_from(function)?, &args, &mut results) {
            Ok(()) => (0, String::new()),
            Err(Fault::BadCall(reason) | Fault::Own { reason, .. }) => {
                return Err(format!("{file}:{line_number}: {reason}").into());
            }
            Err(Fault::Core(fault)) => {
                let detail = fault.detail();
                let bytes = detail
                    .field
                    .iter()
                    .map(|c| c.to_ne_bytes()[0])
                    .take_while(|b| *b != 0)
                    .collect();
                (detail.code, String::from_utf8(bytes)?)
            }
        };
        let matches = match expected {
            "-" => status == 0,
            "NoValue" => status == 2,
            error => error
                .strip_prefix("InvalidInput:")
                .is_some_and(|want| status & 255 == 1 && field == want),
        };
        if !matches {
            return Err(
                format!("{file}:{line_number}: expected {expected}, got {status}/{field}").into(),
            );
        }
        let result_bits = if status == 0 {
            hex(&results)
        } else {
            "-".into()
        };
        let detail_field = if field.is_empty() { "-" } else { &field };
        writeln!(
            writer,
            "R\t{precision}\t{function}\t{file}:{}\t{}\t{result_bits}\t{status}\t{detail_field}",
            line_number + 1,
            hex(&args)
        )?;
        count += 1;
    }
    Ok(count)
}

fn main() -> Result<(), Failure> {
    let mut writer = BufWriter::new(io::stdout().lock());
    let mut count = 0;
    macro_rules! pair {
        ($path:literal) => {
            count += replay::<f64>(
                include_str!(concat!("../../tests/", $path, ".tsv")),
                concat!($path, ".tsv"),
                "f64",
                &mut writer,
            )?;
            count += replay::<f32>(
                include_str!(concat!("../../tests/", $path, "_f32.tsv")),
                concat!($path, "_f32.tsv"),
                "f32",
                &mut writer,
            )?;
        };
    }
    pair!("fixtures/values");
    pair!("fixtures/boiling_condensation");
    // The critical flow fixture has one file; the f32 stream reuses its rows and error column.
    let critical = include_str!("../../tests/fixtures/critical_fittings.tsv");
    count += replay::<f64>(critical, "critical_fittings.tsv", "f64", &mut writer)?;
    count += replay::<f32>(critical, "critical_fittings.tsv", "f32", &mut writer)?;
    pair!("data/acceleration");
    pair!("data/chisholm_b");
    pair!("data/drift_2");
    pair!("data/flow_2");
    pair!("data/gronnerud");
    pair!("data/void_slip_2");
    writeln!(writer, "END {count}")?;
    writer.flush()?;
    Ok(())
}
