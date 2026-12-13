import ctypes, re, sys, pathlib
import importlib.util
R = pathlib.Path(".")
pm = (R / "perl/lib/Math/RiceMath/FluidTwophase.pm").read_text()
rows = re.search(r"<<'FUNCTIONS';\n(.*?)\nFUNCTIONS", pm, re.S).group(1).split("\n")
funcs = [r.split() for r in rows]
ft = (R / "docs/pages/functions.md").read_text()
parts = re.split(r"^### (.+)$", ft, flags=re.M)
sect = {}
for i in range(1, len(parts), 2):
    sect[parts[i].strip().strip("`")] = parts[i + 1].split("\n## ")[0]
PH = dict(rho_liquid=1000, rho_gas=1, mu_liquid=0.001, mu_gas=0.000018)
D = dict(x=0.1, alpha=0.5, slip=2, martinelli=1.5, c=20, dp_liquid=100, dp_gas=200, gamma=5,
         mass_flux=100, dp_liquid_only=100, dp_gas_only=200, c0=1.2, drift_velocity=0.2,
         enthalpy=1.5e6, h_liquid=1e6, h_gas=2.5e6, sigma=0.07, diameter=0.05,
         f_liquid_only=0.02, f_gas_only=0.03, g=9.81, density=500, darcy_f=0.02, sin_angle=1,
         x_in=0.1, x_out=0.3, alpha_in=0.4, alpha_out=0.6)
lib = ctypes.CDLL("target/release/libricemath_fluid_twophase_capi.so")


class P(ctypes.Structure):
    _fields_ = [(k, ctypes.c_double) for k in PH]


def call(c, args):
    f = getattr(lib, c)
    f.restype = ctypes.c_int32
    vals = []
    for a in args:
        if a.startswith("phases"):
            vals.append(ctypes.byref(P(**PH)))
        else:
            vals.append(ctypes.c_double(D[a]))
    out = ctypes.c_double()
    det = ctypes.create_string_buffer(512)
    st = f(*vals, ctypes.byref(out), det)
    assert st == 0, (c, st)
    return out.value


def lit(v):
    return repr(v) if isinstance(v, float) else str(v)


PHL = "my $phases = { rho_liquid => 1000, rho_gas => 1, mu_liquid => 0.001, mu_gas => 0.000018 };"


def errtext(t):
    t = t.replace("number type", "number")
    return re.sub(r"`Error::(\w+)`", r"`\1`", t)


def split_in(line):
    m = re.match(r"- `(\w+)`: (.*)$", line)
    n, t = m.group(1), m.group(2)
    if n.startswith("phases"):
        return (n, "hash reference", "kg/m³ and Pa s", t.rstrip("."),
                "All four keys. See [The phases hash](#the-phases-hash).")
    u = re.match(r"^(.*?), (no unit|in [^.]*?)\.\s*(.*)$", t)
    if u:
        unit = "none" if u.group(2) == "no unit" else u.group(2)[3:]
        return n, "number", unit, u.group(1), u.group(3) or "none"
    return n, "number", "see meaning", t, "none"


fnidx = []
secs = []
for name, c, *args in funcs:
    s = sect[name]
    plain = re.search(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n[ \t]*\n|\Z)", s, re.S).group(1)
    inl = re.search(r"\*\*Inputs:\*\*\n((?:- .*\n?)+)", s).group(1).strip().split("\n")
    res = re.search(r"\*\*Result:\*\*[ \t]*(.*?)\n\n", s, re.S).group(1)
    fails = re.search(r"\*\*It fails when:\*\*[ \t]*(.*?)\n\n", s, re.S).group(1)
    meth = re.search(r"\*\*Method:\*\*[ \t]*(.*?)(?:\n\n|\Z)", s, re.S).group(1)
    ins = [split_in(line) for line in inl]
    assert [i[0] for i in ins] == args, (name, [i[0] for i in ins], args)
    callargs = ", ".join("$phases" if a.startswith("phases") else lit(D[a]) for a in args)
    v = call("rm_fluidtwophase_" + name, args)
    need = any(a.startswith("phases") for a in args)
    ex = ["use Math::RiceMath::FluidTwophase qw(%s);" % name]
    if need:
        ex.append(PHL)
    ex.append('printf "%%.6f\\n", %s(%s);' % (name, callargs))
    sig = ", ".join(args)
    r = ["### `%s`" % name, "",
         "- **In plain words:** " + plain, "",
         "- **Call:** `Math::RiceMath::FluidTwophase::%s(%s)`. "
         "The `%s_f32` partner rounds the inputs to single precision, calculates in single "
         "precision and widens the result to a Perl number." % (name, sig, name),
         "- **Inputs:**", "", "  | Name | Type | Unit | Meaning | Limits |",
         "  |---|---|---|---|---|"]
    for n, t, u, m_, lim in ins:
        r.append("  | `%s` | %s | %s | %s | %s |" % (n, t, u, m_, lim))
    r += ["", "- **Result:** A Perl number. " + errtext(res)]
    kinds = set(re.findall(r"`(\w+)`", errtext(fails)))
    fix = []
    if "InvalidInput" in kinds:
        fix.append("For `InvalidInput`, read `field` and `position`, then correct that input.")
    if "NoValue" in kinds:
        fix.append("For `NoValue`, use inputs that give a finite result.")
    r.append("- **Errors:** " + errtext(fails) + " " + " ".join(fix)
             + " The exception is an object. See [Errors](#errors).")
    r += ["- **Example:**", "", "  ```perl", *["  " + line for line in ex], "  ```", "",
          "  ```text", "  %.6f" % v, "  ```", "", "- **Method:** " + meth, ""]
    secs.append("\n".join(r))
    fnidx.append("| [`%s`](#%s) | %s |" % (name, name, sig))
pathlib.Path("docs/worker-notes/secs.md").write_text("\n".join(secs))
pathlib.Path("docs/worker-notes/idx.md").write_text("\n".join(fnidx))
print(len(secs))
