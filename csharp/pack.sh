#!/usr/bin/env bash
# Packs RiceMath.FluidTwophase into target/csharp/pkg, checks the metadata, then builds and runs the replay
# against that package with no other package source and no library variable. Run by tools/gate.sh and nuget.yml.
# Usage: csharp/pack.sh [native-dir]   native-dir holds <rid>/native/<library file> for each platform;
# with no argument the library of this platform in target/release is used.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$PWD/target/csharp"
command -v dotnet >/dev/null 2>&1 || { echo "csharp/pack.sh: required tool dotnet is not installed" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
export NUGET_CERT_REVOCATION_MODE=offline
unset RICEMATH_FLUID_TWOPHASE_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH

version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$version" ] || { echo "csharp/pack.sh: no version in Cargo.toml" >&2; exit 1; }
proj_version=$(sed -n 's|.*<Version>\(.*\)</Version>.*|\1|p' csharp/src/RiceMath.FluidTwophase.csproj)
[ "$proj_version" = "$version" ] || { echo "csharp/pack.sh: csproj version $proj_version differs from Cargo.toml $version" >&2; exit 1; }

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) rid=linux-x64; file=libricemath_fluid_twophase_capi.so ;;
  Linux-aarch64|Linux-arm64) rid=linux-arm64; file=libricemath_fluid_twophase_capi.so ;;
  Darwin-x86_64) rid=osx-x64; file=libricemath_fluid_twophase_capi.dylib ;;
  Darwin-arm64) rid=osx-arm64; file=libricemath_fluid_twophase_capi.dylib ;;
  MINGW*-x86_64|MSYS*-x86_64) rid=win-x64; file=ricemath_fluid_twophase_capi.dll ;;
  *) echo "csharp/pack.sh: unknown platform $(uname -s)-$(uname -m)" >&2; exit 1 ;;
esac

native="${1:-}"
if [ -z "$native" ]; then
  [ -f "target/release/$file" ] || { echo "csharp/pack.sh: build the C library first (target/release/$file)" >&2; exit 1; }
  native="$out/native"
  rm -rf "$native"
  mkdir -p "$native/$rid/native"
  cp "target/release/$file" "$native/$rid/native/"
fi
native="$(cd "$native" && pwd)"
libfile="$native/$rid/native/$file"
[ -f "$libfile" ] || { echo "csharp/pack.sh: native file $libfile is missing" >&2; exit 1; }

rm -rf "$out/pkg" "$out/pkgtest" "$out/pkgcache"
mkdir -p "$out/pkg" "$out/pkgtest"
dotnet pack csharp/src -c Release -p:NativeDir="$native" -p:NuGetAudit=false -o "$out/pkg"
nupkg="$out/pkg/RiceMath.FluidTwophase.$version.nupkg"
[ -f "$nupkg" ] || { echo "csharp/pack.sh: $nupkg was not made" >&2; exit 1; }

# Metadata and contents of the package.
python3 -I - "$nupkg" "$version" "$native" <<'PY'
import os, re, sys, zipfile
nupkg, version, native = sys.argv[1:4]
z = zipfile.ZipFile(nupkg)
names = z.namelist()
spec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
def need(cond, msg):
    if not cond:
        sys.exit("csharp/pack.sh: package check failed: " + msg)
need("<id>RiceMath.FluidTwophase</id>" in spec, "id")
need(f"<version>{version}</version>" in spec, "version equals Cargo.toml")
need("<authors>Kevin J. Rice</authors>" in spec, "authors")
need('<license type="expression">MIT OR Apache-2.0</license>' in spec, "licence expression")
need(re.search(r'<repository [^>]*url="https://github.com/ricemath/ricemath-fluid-twophase"', spec), "repository url")
need(re.search(r"<projectUrl>https://ricemath.com/?</projectUrl>", spec), "project url")
need("<readme>README.md</readme>" in spec and "README.md" in names, "readme")
need("<dependency " not in spec, "no package dependency")
need(any(n.endswith("/RiceMath.FluidTwophase.xml") for n in names), "XML documentation")
for rid in sorted(os.listdir(native)):
    native_dir = os.path.join(native, rid, "native")
    if not os.path.isdir(native_dir):
        continue
    for f in os.listdir(native_dir):
        need(f"runtimes/{rid}/native/{f}" in names, f"native file runtimes/{rid}/native/{f}")
PY

# The fixture stream is the native result of the committed tables, from the library just packed.
# The package job has no Rust toolchain, so this uses that library directly.
results="$out/fixture_results.tsv"
python3 -I - "$libfile" "$results" <<'PY'
import ctypes, re, struct, sys
from pathlib import Path

libfile, dest = sys.argv[1:3]
lib = ctypes.CDLL(libfile)

class Phases(ctypes.Structure):
    _fields_ = [("rho_liquid", ctypes.c_double), ("rho_gas", ctypes.c_double), ("mu_liquid", ctypes.c_double), ("mu_gas", ctypes.c_double)]

class PhasesF(ctypes.Structure):
    _fields_ = [("rho_liquid", ctypes.c_float), ("rho_gas", ctypes.c_float), ("mu_liquid", ctypes.c_float), ("mu_gas", ctypes.c_float)]

class Detail(ctypes.Structure):
    _fields_ = [
        ("code", ctypes.c_int32), ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64), ("found", ctypes.c_uint64), ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double), ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32), ("reason", ctypes.c_char * 128),
    ]

def snake(name):
    text = re.sub(r"(.)([A-Z][a-z]+)", r"\1_\2", name)
    text = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", text)
    text = re.sub(r"([A-Za-z])([0-9])", r"\1_\2", text)
    return text.lower()

def f64_hex(value):
    return f"{struct.unpack('>Q', struct.pack('>d', value))[0]:016x}"

entries = re.findall(r'"([A-Za-z0-9]+):([dp]+)"', Path("csharp/tests/ReplayTable.cs").read_text(encoding="utf-8"))
if len(entries) < 50:
    sys.exit("csharp/pack.sh: ReplayTable has too few entries")
names = {snake(pascal): (index, kinds) for index, (pascal, kinds) in enumerate(entries)}

def bind(c_name, kinds, single):
    scalar = ctypes.c_float if single else ctypes.c_double
    phases = PhasesF if single else Phases
    fn = getattr(lib, c_name)
    fn.restype = ctypes.c_int32
    argtypes = []
    for kind in kinds:
        argtypes.append(ctypes.POINTER(phases) if kind == "p" else scalar)
    argtypes.extend((ctypes.POINTER(scalar), ctypes.POINTER(Detail)))
    fn.argtypes = argtypes
    return fn

bound = {}
for pascal, kinds in entries:
    c_name = "rm_fluidtwophase_" + snake(pascal)
    bound[(c_name, False)] = bind(c_name, kinds, False)
    bound[(c_name + "_f32", True)] = bind(c_name + "_f32", kinds, True)

def replay(path, label, single, lines):
    text = Path(path).read_text(encoding="utf-8")
    count = 0
    for line_number, line in enumerate(text.splitlines()):
        if line == "" or line.startswith("#") or line.startswith("function\t"):
            continue
        columns = line.split("\t")
        name, raw_args, expected = columns[0], columns[1], columns[2]
        if name not in names:
            sys.exit(f"csharp/pack.sh: unknown fixture function {name} in {path}")
        index, kinds = names[name]
        numbers = [float(part) for part in raw_args.split()]
        scalar = ctypes.c_float if single else ctypes.c_double
        phases_ty = PhasesF if single else Phases
        fn = bound[("rm_fluidtwophase_" + name + ("_f32" if single else ""), single)]
        cursor = 0
        holders = []
        args = []
        for kind in kinds:
            if kind == "d":
                args.append(scalar(numbers[cursor]))
                cursor += 1
            else:
                block = numbers[cursor:cursor + 4]
                cursor += 4
                holders.append(phases_ty(*block))
                args.append(ctypes.byref(holders[-1]))
        if cursor != len(numbers):
            sys.exit(f"csharp/pack.sh: {path}:{line_number + 1}: argument count")
        out = scalar()
        detail = Detail()
        args.append(ctypes.byref(out))
        args.append(ctypes.byref(detail))
        status = int(fn(*args))
        field = detail.field.split(b"\0", 1)[0].decode()
        if expected == "-":
            ok = status == 0
        elif expected == "NoValue":
            ok = status == 2
        elif expected.startswith("InvalidInput:"):
            ok = (status & 255) == 1 and field == expected.split(":", 1)[1]
        else:
            sys.exit(f"csharp/pack.sh: {path}:{line_number + 1}: unexpected column {expected}")
        if not ok:
            sys.exit(f"csharp/pack.sh: {path}:{line_number + 1}: expected {expected}, got {status}/{field}")
        result = "-" if status != 0 else f64_hex(float(out.value))
        shown = "-" if field == "" else field
        lines.append(
            f"R\t{'f32' if single else 'f64'}\t{index}\t{label}:{line_number + 1}\t"
            f"{' '.join(f64_hex(n) for n in numbers)}\t{result}\t{status}\t{shown}"
        )
        count += 1
    return count

rows = []
count = 0
for stem in ("fixtures/values", "fixtures/boiling_condensation"):
    count += replay(f"tests/{stem}.tsv", f"{stem}.tsv", False, rows)
    count += replay(f"tests/{stem}_f32.tsv", f"{stem}_f32.tsv", True, rows)
count += replay("tests/fixtures/critical_fittings.tsv", "critical_fittings.tsv", False, rows)
count += replay("tests/fixtures/critical_fittings.tsv", "critical_fittings.tsv", True, rows)
for stem in ("data/acceleration", "data/chisholm_b", "data/drift_2", "data/flow_2", "data/gronnerud", "data/void_slip_2"):
    count += replay(f"tests/{stem}.tsv", f"{stem}.tsv", False, rows)
    count += replay(f"tests/{stem}_f32.tsv", f"{stem}_f32.tsv", True, rows)
Path(dest).write_text("\n".join(rows) + f"\nEND {count}\n", encoding="utf-8")
print(f"csharp/pack.sh: wrote {count} fixture rows")
PY

# Replay against the package: a local folder is the only package source.
# Program.cs calls the other test types, so those files are copied with it.
cp csharp/tests/*.cs "$out/pkgtest/"
cat > "$out/pkgtest/PackageReplay.csproj" <<XML
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <AssemblyName>RiceMath.FluidTwophase.Tests</AssemblyName>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>enable</ImplicitUsings>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
    <UseSharedCompilation>false</UseSharedCompilation>
    <NuGetAudit>false</NuGetAudit>
    <RestorePackagesPath>$out/pkgcache</RestorePackagesPath>
  </PropertyGroup>
  <ItemGroup>
    <PackageReference Include="RiceMath.FluidTwophase" Version="$version" />
  </ItemGroup>
</Project>
XML
export NUGET_PACKAGES="$out/pkgcache"
dotnet restore "$out/pkgtest" --source "$out/pkg" -p:NuGetAudit=false
dotnet build "$out/pkgtest" --no-restore -o "$out/pkgtest/out" -p:NuGetAudit=false
# The loader looks in runtimes/<rid>/native beside the program and uses no setting.
python3 -I - "$nupkg" "$out/pkgtest/out" <<'PY'
import os, stat, sys, zipfile
nupkg, dest = sys.argv[1:3]
with zipfile.ZipFile(nupkg) as z:
    copied = 0
    for name in z.namelist():
        if name.startswith("runtimes/") and not name.endswith("/"):
            path = os.path.join(dest, name)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with z.open(name) as src, open(path, "wb") as out:
                out.write(src.read())
            os.chmod(path, stat.S_IRUSR | stat.S_IWUSR | stat.S_IXUSR | stat.S_IRGRP | stat.S_IXGRP | stat.S_IROTH | stat.S_IXOTH)
            copied += 1
if copied == 0:
    sys.exit("csharp/pack.sh: the package has no native file to load")
PY
RICEMATH_FLUID_TWOPHASE_RESULTS="$results" \
  RICEMATH_FLUID_TWOPHASE_HEADER="$PWD/capi/include/ricemath_fluidtwophase.h" \
  RICEMATH_FLUID_TWOPHASE_README="$PWD/csharp/README.md" \
  dotnet "$out/pkgtest/out/RiceMath.FluidTwophase.Tests.dll"
