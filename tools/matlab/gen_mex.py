"""Generate the MATLAB bindings from the public C header; no external dependencies."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
FIELDS = ("rho_liquid", "rho_gas", "mu_liquid", "mu_gas")
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"
UNITS = {
    "mass_flux": "kg/(m^2 s)",
    "diameter": "m",
    "sigma": "N/m",
    "g": "m/s^2",
    "density": "kg/m^3",
    "drift_velocity": "m/s",
    "enthalpy": "J/kg",
    "heat_flux": "W/m^2",
    "pressure": "Pa",
    "roughness_um": "micrometre",
    "molar_mass": "g/mol",
    "k_liquid": "W/(m K)",
    "length": "m",
    "delta_t": "K",
    "p0": "Pa",
    "rho0": "kg/m^3",
}


def adapter(name: str, args: list[str], *, single: bool) -> tuple[str, int]:
    """Emit a typed element call and count the expanded phase arguments."""
    suffix, scalar = ("_f32", "float") if single else ("", "double")
    phase = "rm_fluidtwophase_phases" + suffix
    lines = [
        f"static int32_t call_{name}{suffix}(size_t k, const mxArray **a,",
        "    const mxArray *out, rm_fluidtwophase_error_detail *detail) {",
    ]
    expressions = []
    index = 0
    for arg in args:
        if "*" in arg:
            values = ", ".join(
                f"((const {scalar} *)mxGetData(a[{index + j}]))[k]" for j in range(4)
            )
            lines.append(f"    const {phase} p{index} = {{{values}}};")
            expressions.append(f"&p{index}")
            index += 4
        else:
            expressions.append(f"((const {scalar} *)mxGetData(a[{index}]))[k]")
            index += 1
    result_type = phase if name == "phases_new" else scalar
    lines.append(f"    {result_type} result = {{0}};")
    call = ", ".join([*expressions, "&result", "detail"])
    lines.extend(
        (
            f"    const int32_t status = rm_fluidtwophase_{name}{suffix}({call});",
            "    if (status == 0) {",
        )
    )
    for number, field in enumerate(FIELDS if name == "phases_new" else ("",)):
        output = f"mxGetFieldByNumber(out, 0, {number})" if field else "out"
        value = f"result.{field}" if field else "result"
        lines.append(f"        (({scalar} *)mxGetData({output}))[k] = {value};")
    return "\n".join([*lines, "    }", "    return status;", "}"]), index


def propagate_adapter(name: str) -> str:
    """Emit the independent-input propagation call of one function."""
    return "\n".join(
        [
            f"static int32_t prop_{name}(const double *v, const double *s, double *value,",
            "    double *std_dev, int32_t *note, double *grad,",
            "    rm_fluidtwophase_error_detail *detail) {",
            f"    return rm_fluidtwophase_{name}_propagate(v, s, NULL, value, std_dev, note,",
            "        grad, detail);",
            "}",
        ]
    )


def wrapper(name: str, args: list[str]) -> str:
    """Emit a namespace function with usage, units, result and error help."""
    names = [arg.split()[-1].lstrip("*") for arg in args]
    parameters = ", ".join(names)
    tail = ", " + parameters if names else ""
    help_lines = [
        f"function varargout = {name}({parameters})",
        f"% {name.upper()} Call the C library.",
        f"% Usage: result = ricemath.fluidtwophase.{name}({', '.join(names)})",
    ]
    for arg in names:
        unit = UNITS.get(arg, "unitless")
        if arg.startswith("phases"):
            unit = "struct: rho_liquid/rho_gas kg/m^3, mu_liquid/mu_gas Pa s"
        elif arg.startswith(("rho_", "mu_", "dp_", "h_")):
            unit = {"rho": "kg/m^3", "mu": "Pa s", "dp": "Pa/m", "h": "J/kg"}[
                arg.split("_")[0]
            ]
        if name == "shah_condensation_htc" and arg == "h_liquid":
            unit = "W/(m^2 K)"
        help_lines.append(f"% Input {arg}: real broadcastable array; {unit}.")
    unit = "unitless"
    for token, result_unit in (
        ("density", "kg/m^3"),
        ("viscosity", "Pa s"),
        ("gradient", "Pa/m"),
        ("pressure_change", "Pa"),
        ("velocity", "m/s"),
    ):
        if token in name:
            unit = result_unit
    if name.endswith("_htc"):
        unit = "W/(m^2 K)"
    elif name == "thom_boiling_superheat":
        unit = "K"
    elif name == "critical_mass_flux_leung":
        unit = "kg/(m^2 s)"
    kind = {
        "version": "version text",
        "functions": "cell array of bound names",
        "phases_new": "phase struct (kg/m^3, Pa s)",
    }.get(name, f"{unit} numeric array")
    help_lines += [
        f"% Output: {kind}; shape retained; struct fields use C names.",
        "% Any single input selects f32 and single output; otherwise f64.",
        "% [result, err] returns [] and C details on error; err is [] on success.",
        "% One output throws ricemath:fluidtwophase:<kind> with the Rust message.",
        COPYRIGHT.rstrip(),
        f"[varargout{{1:nargout}}] = ricemath_fluidtwophase_call('{name}'{tail});",
        "end",
        "",
    ]
    return "\n".join(help_lines)


def generated() -> dict[Path, str]:
    """Parse both precision declarations and generate all binding files in memory."""
    header = (ROOT / "capi/include/ricemath_fluidtwophase.h").read_text()
    functions = re.findall(
        r"int32_t rm_fluidtwophase_(\w+)\(([^;]+), "
        r"rm_fluidtwophase_error_detail \*detail\);",
        header,
    )
    output = {DEST / "miss_hit.cfg": "enable: false\n"}
    uncertain = (ROOT / "capi/include/ricemath_fluid_twophase_uncertain.h").read_text()
    propagated = set(
        re.findall(r"int32_t rm_fluidtwophase_(\w+)_propagate\(", uncertain)
    )
    table, entries = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */"], []
    for name, signature in functions:
        if name.endswith("_f32") or (
            name.endswith(("_ratio", "_i64")) and name != "slip_ratio"
        ):
            continue
        args = signature.split(", ")[:-1]
        for single in (False, True):
            code, count = adapter(name, args, single=single)
            table.append(code)
        prop = "NULL"
        labels = []
        for arg in args:
            label = arg.split()[-1].lstrip("*")
            labels += (
                [f"{label}.{field}" for field in FIELDS] if "*" in arg else [label]
            )
        if name in propagated:
            table.append(propagate_adapter(name))
            prop = f"prop_{name}"
        entries.append(
            f'    {{"{name}", {count}, {int(name == "phases_new")}, '
            f'call_{name}, call_{name}_f32, {prop}, "{",".join(labels)}"}}'
        )
        output[DEST / "+ricemath/+fluidtwophase" / f"{name}.m"] = wrapper(name, args)
    table += ["static const Entry entries[] = {", ",\n".join(entries), "};", ""]
    output[DEST / "ricemath_fluidtwophase_mex_table.h"] = "\n".join(table)
    for name in ("version", "functions"):
        output[DEST / "+ricemath/+fluidtwophase" / f"{name}.m"] = wrapper(name, [])
    return output


def main() -> int:
    """Write generated files, check drift including stale files, or list wrappers."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    options = parser.parse_args()
    output = generated()
    if options.list:
        print("\n".join(sorted(path.stem for path in output if path.suffix == ".m")))
        return 0
    stale = set(DEST.rglob("*")) - set(output)
    failed = False
    for path in sorted(set(output) | {path for path in stale if path.is_file()}):
        expected = output.get(path, "")
        actual = path.read_text() if path.exists() else ""
        if options.check:
            if expected != actual or path not in output:
                failed = True
                print(
                    "".join(
                        difflib.unified_diff(
                            actual.splitlines(keepends=True),
                            expected.splitlines(keepends=True),
                            fromfile=str(path),
                            tofile="generated",
                        )
                    ),
                    end="",
                )
                print(f"generated mismatch: {path.relative_to(ROOT)}")
        elif path in output:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
