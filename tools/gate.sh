#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
# Report all absent prerequisites before any generation or build starts.
require_tools() {
  local tool target installed package module component missing=0
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1; then
    if installed=$(rustup target list --installed 2>/dev/null); then
      for target in aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
        case $'\n'"$installed"$'\n' in
          *$'\n'"$target"$'\n'*) ;;
          *) printf 'MISSING TOOL: %s\n' "$target" >&2; missing=1 ;;
        esac
      done
    else
      printf 'MISSING TOOL: rustup target list --installed\n' >&2
      missing=1
    fi
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in FFI::Platypus Test2::V0; do
      perl -M"$module" -e1 >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$module" >&2; missing=1; }
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest setuptools wheel pip venv; do
      python3 -c "import $module" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$module" >&2; missing=1; }
    done
  fi
  if command -v cargo >/dev/null 2>&1; then
    for component in fmt clippy; do
      cargo "$component" --version >/dev/null 2>&1 || {
        if [ "$component" = fmt ]; then component=rustfmt; fi
        printf 'MISSING TOOL: %s\n' "$component" >&2; missing=1
      }
    done
  fi
  for package in @types/node typescript-eslint; do
    [ -d "$JS_TOOLS/node_modules/$package" ] || { printf 'MISSING TOOL: %s\n' "$package" >&2; missing=1; }
  done
  if command -v Rscript >/dev/null 2>&1; then
    for package in testthat codetools; do
      Rscript -e "library($package)" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$package" >&2; missing=1; }
    done
  fi
  if command -v gprls >/dev/null 2>&1; then
    gprls -P aunit >/dev/null 2>&1 || { printf 'MISSING TOOL: AUnit\n' >&2; missing=1; }
  fi
  if command -v php >/dev/null 2>&1; then
    php -r 'exit(extension_loaded("ffi") ? 0 : 1);' >/dev/null 2>&1 || { printf 'MISSING TOOL: PHP ffi\n' >&2; missing=1; }
  fi
  return "$missing"
}

if [ -d "${HOME:-}/.local/opt/gnatcheck/gate-bin" ]; then PATH="${HOME:-}/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi
if [ -d /usr/share/gpr ]; then GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"; export GPR_PROJECT_PATH; fi
require_tools aarch64-linux-gnu-gcc qemu-aarch64 c++ cargo cc clang-tidy cobc cppcheck dotnet fpm g++ gcc gfortran go gofmt gofumpt goimports golangci-lint \
  jar java javac javadoc mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker \
  prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc \
  gprbuild gprls gnatformat gnatcheck gnatprove R Rscript kotlinc php swift maturin eslint prettier pkg-config \
  ar as ld rustc bash sh awk cat chmod cp cut diff dirname env find git grep head make mkdir mktemp nice readlink sed sort tar tee touch uname

cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
# Keep build-tool caches inside the checkout unless a caller selects another location.
export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/cache}"
export GOCACHE="${GOCACHE:-$PWD/target/cache/go-build}"
export GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-$PWD/target/cache/golangci-lint}"
export npm_config_cache="${npm_config_cache:-$PWD/target/cache/npm}"
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "NOTICE carries the licence texts of the compiled-in crates"
python3 -I tools/third_party_notices.py --check || fail "NOTICE is old; run python3 -I tools/third_party_notices.py --write"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "python/pyproject.toml version equals the root Cargo.toml version"
CRATE_VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' "${VERSION_CARGO_TOML:-Cargo.toml}" | head -n 1)
PY_VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' "${VERSION_PYPROJECT:-python/pyproject.toml}" | head -n 1)
[ -n "$CRATE_VERSION" ] && [ "$CRATE_VERSION" = "$PY_VERSION" ] ||
  fail "python/pyproject.toml version '$PY_VERSION' differs from Cargo.toml version '$CRATE_VERSION'"

step "Java Maven metadata and workflow contract"
python3 -I - <<'PYJAVA'
import pathlib
import tomllib
import xml.etree.ElementTree as ET

root = ET.parse("java/pom.xml").getroot()
ns = {"m": "http://maven.apache.org/POM/4.0.0"}
for field in ("modelVersion", "groupId", "artifactId", "version", "name", "description", "url",
              "developers/developer/name", "scm/connection", "scm/developerConnection", "scm/url"):
    value = root.findtext("/".join("m:" + part for part in field.split("/")), namespaces=ns)
    assert value and value.strip(), f"missing Maven Central field: {field}"
assert root.findtext("m:groupId", namespaces=ns) == "com.ricemath"
assert root.findtext("m:artifactId", namespaces=ns) == "ricemath-fluid-twophase"
assert root.findtext("m:url", namespaces=ns) == "https://ricemath.com"
assert root.findtext("m:version", namespaces=ns) == tomllib.loads(pathlib.Path("Cargo.toml").read_text())["package"]["version"]
assert {item.text for item in root.findall("m:licenses/m:license/m:name", ns)} == {"MIT", "Apache-2.0"}
for license in root.findall("m:licenses/m:license", ns):
    assert license.findtext("m:url", namespaces=ns)
assert not root.findall(".//m:dependencies/m:dependency", ns), "Java must have no dependencies"
plugins = {item.findtext("m:artifactId", namespaces=ns): item for item in root.findall("m:build/m:plugins/m:plugin", ns)}
for plugin, goal in (("maven-source-plugin", "jar-no-fork"), ("maven-javadoc-plugin", "jar")):
    assert goal in [item.text for item in plugins[plugin].findall(".//m:goal", ns)]
print("Maven metadata: ok")
PYJAVA

step "workflow actions are pinned by full commit hash"
ACTION_LINE='^[[:space:]]*(-[[:space:]]*)?uses:'
PINNED_ACTION='^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]+[[:alnum:]_.-]+/[[:alnum:]_.-]+(/[[:alnum:]_./-]+)?@[[:xdigit:]]{40} # [^[:space:]].*$'
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ $ACTION_LINE ]] && ! [[ "$line" =~ $PINNED_ACTION ]]; then
      fail "$workflow: workflow actions must be pinned by full commit hash: $line"
    fi
  done < "$workflow"
done

step "workflows do not name retired macOS runners (macos-13, macos-14)"
python3 -I - <<'PY'
import pathlib
import re
import sys

RETIRED = re.compile(r"\bmacos-1[34]\b")
for path in sorted(pathlib.Path(".github/workflows").glob("*.yml")):
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        if RETIRED.search(line):
            sys.exit(f"gate: ERROR: {path}:{number}: retired runner macos-13 or macos-14: {line.strip()}")
PY

step "npm workflow: tag npm-v* publishes from environment npm; a manual run is a dry run"
python3 -I tools/check_npm_workflow.py --self-test || fail "npm workflow check self-test failed"
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml || fail "npm workflow check failed"

step "wheels workflow: py-v* publish job with PyPI trusted publishing"
python3 -I - <<'PY'
import pathlib
import re
import sys

WORKFLOW = pathlib.Path(".github/workflows/wheels.yml")
PIN = re.compile(r"^\s*(?:-\s*)?uses:\s+\S+@[0-9a-f]{40} # \S.*$")


def fail(message):
    sys.exit(f"gate: ERROR: wheels workflow: {message}")


text = WORKFLOW.read_text(encoding="utf-8")
lines = text.splitlines()

# Wheel builds stage and verify the root licence files before their artefact upload.
build_count = len(re.findall(r"maturin build", text))
if build_count != 3:
    fail(f"expected three wheel maturin build commands, found {build_count}")
for match in re.finditer(r"maturin build", text):
    start = text.rfind("- name:", 0, match.start())
    if start < 0:
        start = 0
    end_candidates = [position for marker in ("\n      - name:", "\n      - uses:", "\n  publish:")
                      if (position := text.find(marker, match.end())) >= 0]
    end = min(end_candidates) if end_candidates else len(text)
    step = text[start:end]
    if "bash tools/python/stage_licences.sh" not in step:
        fail("every maturin build step must call tools/python/stage_licences.sh first")
    check = step.find("tools/python/check_wheel_licences.py wheelhouse")
    upload = step.find("actions/upload-artifact")
    if check < 0 or (upload >= 0 and check > upload):
        fail("every wheel build step must check wheel licences before upload")

# Trigger: py-v* tags and workflow_dispatch only; no v* tag trigger.
tags = re.findall(r"^\s*tags:\s*\[(.*)\]\s*$", text, re.MULTILINE)
if tags != ['"py-v*"']:
    fail(f"tags must be only \"py-v*\", found {tags}")
if not re.search(r"^  workflow_dispatch:\s*$", text, re.MULTILINE):
    fail("workflow_dispatch trigger is missing")

# Split the jobs: a job key is a two-space indented name ending in a colon under jobs:.
jobs_at = lines.index("jobs:")
starts = [i for i, line in enumerate(lines) if i > jobs_at and re.match(r"^  [A-Za-z][\w-]*:\s*$", line)]
jobs = {}
for position, start in enumerate(starts):
    end = starts[position + 1] if position + 1 < len(starts) else len(lines)
    jobs[lines[start].strip().rstrip(":")] = "\n".join(lines[start:end])
if "publish" not in jobs:
    fail("the job publish is missing")
publish = jobs["publish"]
# A job whose artifacts are all named extra-... is not published, so publish need not wait for it.
def extra_only(body):
    uploads = re.findall(r"upload-artifact@[^\n]*\n\s+with:\n\s+name:\s*(\S+)", body)
    return bool(uploads) and all(name.startswith("extra-") for name in uploads)


build_jobs = [name for name in jobs if name != "publish" and not extra_only(jobs[name])]
if not build_jobs:
    fail("no build job before publish")

needs = re.search(r"^    needs:\s*\[([^\]]*)\]", publish, re.MULTILINE)
needed = {item.strip() for item in needs.group(1).split(",")} if needs else set()
for name in build_jobs:
    if name not in needed:
        fail(f"publish must need the build job {name}")

if not re.search(r"^    if:\s*startsWith\(github\.ref, 'refs/tags/py-v'\)\s*$", publish, re.MULTILINE):
    fail("publish must run only when github.ref starts with refs/tags/py-v")
if not re.search(r"^      name: pypi\s*$", publish, re.MULTILINE):
    fail("publish must use environment pypi")
if not re.search(r"^      url: https://pypi\.org/p/pyrmathfluidtwophase\s*$", publish, re.MULTILINE):
    fail("publish environment url must be https://pypi.org/p/pyrmathfluidtwophase")

# Only the publish job may ask for an OIDC token.
for name, body in jobs.items():
    has_id_token = re.search(r"^\s+id-token:\s*write\s*$", body, re.MULTILINE) is not None
    if has_id_token != (name == "publish"):
        fail(f"id-token: write belongs only in the publish job (job {name})")

if "pyproject.toml" not in publish or "${TAG#py-v}" not in publish:
    fail("publish must check the version of python/pyproject.toml against the tag")
if not re.search(r"uses:\s+pypa/gh-action-pypi-publish@", publish):
    fail("publish must publish with pypa/gh-action-pypi-publish")
if not re.search(r"^          packages-dir: dist\s*$", publish, re.MULTILINE):
    fail("publish must set packages-dir: dist")

# Every uses: line is pinned to a full 40-hex commit with a version comment.
for number, line in enumerate(lines, start=1):
    if re.match(r"^\s*(?:-\s*)?uses:", line) and not PIN.match(line):
        fail(f"line {number} is not pinned to a 40-hex commit with a version comment: {line}")
PY

step "python source package: keep list, free-threaded check, archive content, install without the C library"
python3 -I tools/gen_keep.py --check || fail "python/pyo3/src/keep.rs is out of date (python3 -I tools/gen_keep.py)"
nice -n 10 cargo check --offline --locked -j 2 --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded ||
  fail "python/pyo3 does not check with the feature free-threaded"
SDIST_START=$SECONDS
SDIST_DIR=$(mktemp -d)
bash tools/python/make_sdist.sh "$SDIST_DIR" || fail "the Python source package was not built"
python3 -I - "$SDIST_DIR" <<'PY'
import pathlib
import sys
import tarfile

archives = sorted(pathlib.Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"gate: ERROR: source package: expected one .tar.gz, found {len(archives)}")
with tarfile.open(archives[0]) as archive:
    names = [name.split("/", 1)[1] for name in archive.getnames() if "/" in name]
for needed in ("src/lib.rs", "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs",
               "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE"):
    if needed not in names:
        sys.exit(f"gate: ERROR: source package: {needed} is missing")
banned = [name for name in names if name.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if banned:
    sys.exit(f"gate: ERROR: source package: built files in the archive: {banned}")
print(f"source package: {len(names)} files, no built library")
PY
SDIST_RESULTS="$SDIST_DIR/fixture_results.tsv"
cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > "$SDIST_RESULTS"
bash tools/python/sdist_install_check.sh "$SDIST_DIR" "$SDIST_RESULTS" || fail "the source package does not install and replay"
echo "source package seconds: $((SECONDS - SDIST_START))"

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import pathlib
import re
import sys


def require(condition, message):
    if not condition:
        sys.exit(f"gate: ERROR: release files: {message}")


citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))


def scalar(key):
    values = re.findall(rf"^{key}:\s*([^\n]+)$", citation, re.MULTILINE)
    require(len(values) == 1, f"CITATION.cff needs one {key}")
    value = values[0].strip()
    if value.startswith('"'):
        return json.loads(value)
    if value.startswith("'") and value.endswith("'"):
        return value[1:-1].replace("''", "'")
    return value


require(scalar("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
title = scalar("title")
require(bool(title), "CITATION.cff title must not be empty")
require(scalar("license") == "MIT OR Apache-2.0", "CITATION.cff license mismatch")
for key, value in re.findall(
    r'^\s*(?:-\s*)?(orcid|doi|date-released):[ \t]*([^\n]*)$', citation, re.MULTILINE
):
    require(value.strip() == '""', f"CITATION.cff {key} must be absent or an empty string")
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, ".zenodo.json title must match CITATION.cff")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license mismatch")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", f".zenodo.json {key} must be an empty string")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), ".zenodo.json needs creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "",
            ".zenodo.json creator orcid must be an empty string")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile

# Paths outside src/, tests/ and examples/ that Cargo.toml `include` adds: tests read them.
EXTRA = (
    "docs/metadata.toml",
    "docs/guide/accuracy-and-validation.md",
    "docs/guide/handle-errors-inputs-and-precision.md",
    "docs/guide/install-and-homogeneous-void-fraction.md",
    "docs/guide/quality-and-slip-ratio.md",
    "docs/guide/separated-flow-density-and-phase-velocities.md",
    "docs/guide/two-phase-frictional-pressure-gradient.md",
    "docs/guide/void-fraction-and-mixture-properties.md",
)
FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    sys.exit(f"gate: ERROR: crates.io package: {message}")


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if run.returncode != 0:
    fail(f"cargo package --list failed (exit {run.returncode}): {run.stderr.strip()}")
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    allowed = (path in FILES or path in EXTRA
               or path.startswith(("src/", "tests/", "examples/")))
    if not allowed:
        fail(f"path not allowed in the package: {path} (change Cargo.toml include)")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: the unpacked crate passes its own tests with no python3, node or git"
python3 -I - <<'PY'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

CRATE = "ricemath-fluid-twophase"


def fail(message):
    sys.exit(f"gate: ERROR: package test: {message}")


repo = os.getcwd()
target = os.path.join(repo, "target", "package-test")
env = dict(os.environ)
# The number crate 0.1.3 is not in the offline index: use the checked copy, as the root manifest does.
patch = ["--config", 'patch.crates-io.ricemath-core.path="' + os.path.join(repo, "vendor", "generated", "ricemath-core") + '"']
package_dir = os.path.join(env.get("CARGO_TARGET_DIR", os.path.join(repo, "target")), "package")
for old in glob.glob(os.path.join(package_dir, CRATE + "-*.crate")):
    os.unlink(old)
run = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline", *patch],
    capture_output=True, text=True, check=False, env=env,
)
if run.returncode != 0:
    fail(f"cargo package failed (exit {run.returncode}): {run.stderr.strip()}")
crates = glob.glob(os.path.join(package_dir, CRATE + "-*.crate"))
if len(crates) != 1:
    fail(f"expected exactly one .crate file, found {len(crates)}")
work = tempfile.mkdtemp(prefix="package-test-")
try:
    bindir = os.path.join(work, "bin")
    os.mkdir(bindir)
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found:
            os.symlink(found, os.path.join(bindir, name))
    for name in ("python3", "node", "git"):
        script = os.path.join(bindir, name)
        with open(script, "w") as handle:
            handle.write(f'#!/bin/sh\necho "{name}: not available in the package test" >&2\nexit 127\n')
        os.chmod(script, 0o755)
    unpacked = os.path.join(work, "unpacked")
    os.mkdir(unpacked)
    with tarfile.open(crates[0]) as tar:
        tar.extractall(unpacked, filter="data")
    roots = os.listdir(unpacked)
    if len(roots) != 1:
        fail("the package has not exactly one top folder")
    env["PATH"] = bindir
    env["CARGO_TARGET_DIR"] = target
    # The files of a package carry old file times, so cargo would reuse test programs built for an
    # earlier unpacked folder (the folder name is part of them). Start from an empty target folder.
    shutil.rmtree(target, ignore_errors=True)
    test = subprocess.run(
        ["cargo", "test", "--offline", *patch], cwd=os.path.join(unpacked, roots[0]),
        capture_output=True, text=True, check=False, env=env,
    )
    if test.returncode != 0:
        sys.stdout.write(test.stdout)
        sys.stderr.write(test.stderr)
        fail(f"cargo test in the unpacked package failed (exit {test.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", test.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        fail("no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public functions have Usage, Examples, See also and Result Errors sections"
python3 -I tools/lint/check_fn_docs.py

step "bibliography register: each public function has its entry, method section or gap line"
python3 -I tools/bibliography.py --check

step "user pages: function sections, plain words, languages line and footer (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "GitHub Actions pins are full 40-hex shas (standard-library check)"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "core snapshot matches vendor/generated/ricemath-core/SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "Not applicable: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "Not applicable: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
OLD_PREFIX=$(git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/' || true)
if [ -n "$OLD_PREFIX" ]; then echo "$OLD_PREFIX"; fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "batch benchmark document and README"
cargo test --offline --locked $J --bench batch benchmark_document_has_complete_table

step "Excel add-in coverage of the uncertainty forms"
cargo test --offline --locked $J --test xll_coverage

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "SIMD: AVX2, forced scalar, and no_std fallback"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd
RICEMATH_FORCE_SCALAR=1 cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "SIMD: ARM64 NEON clippy and batch tests under qemu"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch
RICEMATH_FORCE_SCALAR=1 cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-fluid-twophase-capi
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/capi/smoke
step "C library: uncertain header is generated"
python3 -I tools/gen_capi_uncertain.py --check
step "Java: uncertainty overloads are generated"
python3 -I tools/gen_java_uncertain.py --check
step "C#: uncertainty overloads are generated"
python3 -I tools/gen_csharp_uncertain.py --check
step "C library: C99 propagation test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests capi/tests/propagate.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/capi/propagate
target/capi/propagate tests/data/uncertain_reference.tsv capi/include/ricemath_fluidtwophase.h
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests capi/tests/measured.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/capi/measured
target/capi/measured tests/data/uncertain_reference.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/uncertain.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/capi/uncertain
target/capi/uncertain > target/capi/uncertain.out
test -s target/capi/uncertain.out
target/capi/smoke
step "C library: SVERIF replay of the fixture stream, fresh points and error calls (D5.2, D5.4, D5.5, D5.10, D5.13)"
cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/capi/fixture_results.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/sverif_replay.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/capi/sverif_replay
target/capi/sverif_replay target/capi/fixture_results.tsv tests/sverif/generated/fresh_points.tsv
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-fluid-twophase-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_fluid_twophase_capi.a
step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_fluid_twophase_capi -lm -o target/capi/example-shared
awk '$0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.out
diff -u target/capi/example.expected target/capi/example.out
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.out
diff -u target/capi/example.expected target/capi/example-shared.out
step "C library: each example of docs/c-api.md runs and prints the shown output"
rm -rf target/capi/ex
mkdir -p target/capi/ex
python3 -I tools/check_c_examples.py target/capi/ex
for src in target/capi/ex/*.c; do
  cc -std=c99 -Wall -I capi/include "$src" target/release/libricemath_fluid_twophase_capi.a \
    -ldl -lpthread -lm -o "${src%.c}"
  "${src%.c}" > "${src%.c}.out"
  diff -u "${src%.c}.want" "${src%.c}.out"
done
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath RICEMATH_REPO_TESTS=1
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/${copy##*/}"
  cmp -s "$copy" "$original" || fail "$copy differs from $original"
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
(
  tmp=$(mktemp -d)
  trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$tmp"' EXIT
  git archive --format=tar HEAD go > "$tmp/go.tar"
  tar -xf "$tmp/go.tar" -C "$tmp"
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/fluid-twophase
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
step "Ada: every function with an uncertainty form in the C header has one in ada/ (coverage check)"
python3 -I tools/check_ada_uncertain.py || fail "an Ada uncertainty form is missing (names above)"
step "Ada: the pages name the C library and its package, and say no library is needed only when none is"
python3 -I tools/check_ada_c_library.py --self-test || fail "the Ada C library check self-test failed"
python3 -I tools/check_ada_c_library.py || fail "an Ada page does not name the C library (names above)"
export RICEMATH_ADA_OBJ="$PWD/target/ada"
if [ -d "${HOME:-}/.local/opt/gnatcheck/gate-bin" ]; then PATH="${HOME:-}/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi
if [ -d /usr/share/gpr ]; then GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"; export GPR_PROJECT_PATH; fi
step "Ada: build the crate and the tests, warnings are errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -P ada/tests/tests.gpr -p -q -j2 -XRICEMATH_ADA_OBJ="$RICEMATH_ADA_OBJ"
else
  printf "MISSING TOOL: gprbuild\n" >&2; exit 1
fi
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_fluid_twophase.gpr -XRICEMATH_ADA_OBJ="$RICEMATH_ADA_OBJ"
else
  printf "MISSING TOOL: gnatformat\n" >&2; exit 1
fi
step "Ada: gnatcheck"
if command -v gnatcheck >/dev/null 2>&1; then
  gc_out="$RICEMATH_ADA_OBJ/gnatcheck_screen.txt"
  mkdir -p "$RICEMATH_ADA_OBJ"
  gc_rc=0
  gnatcheck -P ada/ricemath_fluid_twophase.gpr -XRICEMATH_ADA_OBJ="$RICEMATH_ADA_OBJ" -rules -from="$PWD/ada/gnatcheck.rules" > "$gc_out" 2>&1 || gc_rc=$?
  if [ "$gc_rc" -ne 0 ]; then
    found=$(find "$RICEMATH_ADA_OBJ" -name gnatcheck.out -print)
    if [ -n "$found" ]; then cat $found; else cat "$gc_out"; fi
    fail "gnatcheck exit code $gc_rc"
  fi
else
  printf "MISSING TOOL: gnatcheck\n" >&2; exit 1
fi
step "Ada: gnatprove level 2 on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_fluid_twophase.gpr -XRICEMATH_ADA_OBJ="$RICEMATH_ADA_OBJ" --level=2 --warnings=error --checks-as-errors=on -j2
else
  printf "MISSING TOOL: gnatprove\n" >&2; exit 1
fi
step "Ada: AUnit tests for Float and Long_Float"
if command -v gprbuild >/dev/null 2>&1; then
  gprls -P aunit >/dev/null 2>&1 || { printf "MISSING TOOL: AUnit\n" >&2; exit 1; }
  "$RICEMATH_ADA_OBJ/tests/test_runner"
else
  printf "MISSING TOOL: gprbuild\n" >&2; exit 1
fi
step "Ada: the build left no file under ada/"
left=$(find ada \( -name obj -o -name alire -o -name config -o -name '*.ali' -o -name '*.o' -o -name gnatprove -o -name '*.cswi' \) -print)
if [ -n "$left" ]; then printf '%s\n' "$left"; fail "the Ada build left files under ada/"; fi
step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-fluid-twophase-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_fluid_twophase_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node wasm/tests/sverif_points.mjs target/wasm/ricemath_fluid_twophase_wasm.wasm tests/sverif/generated/fresh_points.tsv
node --test wasm/tests/readme.mjs
node --test wasm/tests/uncertain.mjs
step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_fluid_twophase_wasm.wasm > target/wasm/example.out
awk '$0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.out
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_TWOPHASE_LIB="$PWD/target/release/libricemath_fluid_twophase_capi.so" RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: SVERIF fresh points and error calls (D5.9, D5.10, D5.13)"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_TWOPHASE_LIB="$PWD/target/release/libricemath_fluid_twophase_capi.so" python3 python/tests/sverif_points.py tests/sverif/generated/fresh_points.tsv
step "Python: pyo3 package python/pyo3 (fmt, clippy, maturin build of the abi3 wheel, tests)"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
rm -rf target/pyo3/wheels target/pyo3/pkg target/wheel-run
mkdir -p target/pyo3/wheels target/pyo3/pkg target/wheel-run
cargo metadata --offline --no-deps --format-version 1 > target/pyo3/metadata.json
TOP="$PWD"
bash tools/python/stage_licences.sh || fail "Python wheel licence staging failed"
(cd python && CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 maturin build --release --offline --locked -i python3 -o "$TOP/target/pyo3/wheels") || fail "maturin could not build the wheel"
WHEELS=$(find target/pyo3/wheels -maxdepth 1 -name 'pyrmathfluidtwophase-0.1.2-cp311-abi3-*.whl')
[ "$(printf '%s\n' "$WHEELS" | grep -c .)" = 1 ] || fail "expected exactly one abi3 pyrmathfluidtwophase wheel, found: $WHEELS"
python3 -I tools/python/check_wheel_licences.py target/pyo3/wheels || fail "Python wheel licence check failed"
python3 -I - "$WHEELS" <<'PY'
import pathlib
import sys
import zipfile

wheel_path = pathlib.Path(sys.argv[1])
with zipfile.ZipFile(wheel_path) as wheel:
    listed = wheel.namelist()
    names = [n for n in listed if n.startswith("pyrmathfluidtwophase/_native_pyo3.")]
    names = [n for n in names if not n.endswith(".pyi")]
    if len(names) != 1:
        sys.exit(f"gate: ERROR: pyo3: expected one compiled module in {wheel_path}, found {names}")
    for layer in ("__init__.py", "_native.py", "_functions.py", "_errors.py", "_phases.py"):
        if f"pyrmathfluidtwophase/{layer}" not in listed:
            sys.exit(f"gate: ERROR: the wheel {wheel_path} holds no ctypes file {layer}")
    target = pathlib.Path("target/pyo3/pkg") / pathlib.Path(names[0]).name
    target.write_bytes(wheel.read(names[0]))
print(f"pyo3: {wheel_path.name} -> {target}")
PY
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_TWOPHASE_LIB="$PWD/target/release/libricemath_fluid_twophase_capi.so" RICEMATH_FLUID_TWOPHASE_PYO3_DIR="$PWD/target/pyo3/pkg" python3 -m pytest -q -p no:cacheprovider python/tests/test_bdd_pyo3_errors.py python/tests/test_pyo3_functions.py
step "Python: wheel build, install in a fresh virtual environment and replay through pyo3"
bash tools/python/stage_licences.sh || fail "Python wheel licence staging failed"
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install -q --no-deps --no-index --force-reinstall "$WHEELS"
(
  cd target/wheel-run
  # Without the C library, the import must use the compiled module.
  env -u RICEMATH_FLUID_TWOPHASE_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 "$TOP/target/wheel-venv/bin/python" -c 'import sys, pyrmathfluidtwophase as p; sys.exit(0 if p.BACKEND == "pyo3" and "wheel-venv" in p._native_pyo3.__file__ else f"not the pyo3 module of the wheel: {p.BACKEND}")'
  env -u RICEMATH_FLUID_TWOPHASE_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_TWOPHASE_RESULTS="$TOP/target/python/fixture_results.tsv" "$TOP/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. "$TOP/python/tests/test_replay.py"
  env -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_TWOPHASE_LIB="$TOP/target/release/libricemath_fluid_twophase_capi.so" RICEMATH_FLUID_TWOPHASE_WHEEL="$TOP/$WHEELS" RICEMATH_FLUID_TWOPHASE_EXPECT_PYO3=1 "$TOP/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir=. "$TOP/python/tests/test_bdd_pyo3_wheel.py"
) || fail "the installed wheel failed the pyo3 import, replay or wheel test"
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
done
mkdir -p target
for f in $(find perl -type f -name '*.pm' | sort); do
  rc=0
  podchecker -warnings -warnings "$f" > target/podchecker.out 2>&1 || rc=$?
  if [ "$rc" -ne 0 ] || grep -q '^\*\*\* \(ERROR\|WARNING\)' target/podchecker.out; then
    cat target/podchecker.out
    echo "podchecker failed on $f"
    exit 1
  fi
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
for f in $PERL_FILES; do
  perlcritic --profile perl/.perlcriticrc "$f"
done
if grep -rnE '##[[:space:]]*no[[:space:]]+critic' perl | grep -vE '## *no critic \([A-Za-z]+::[A-Za-z:]+\) -- .+'; then
  echo "a ## no critic line needs a named policy and a ' -- ' reason"
  exit 1
fi
step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-fluid-twophase-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_FLUID_TWOPHASE_LIB="$PWD/target/release/libricemath_fluid_twophase_capi.so" RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
step "Java: javac -Xlint:all -Werror, plain Java tests and javadoc (java/)"
rm -rf target/java
mkdir -p target/java/classes target/java/test target/java/doc
cargo build --offline --locked $J --release -p ricemath-fluid-twophase-capi
cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/java/fixture_results.tsv
javac --release 22 -encoding UTF-8 -Xlint:all -Werror -d target/java/classes $(find java/src/main/java -name '*.java' | sort)
javac --release 22 -encoding UTF-8 -Xlint:all -Werror -cp target/java/classes -d target/java/test $(find java/src/test/java -name '*.java' | sort)
java -Dricemath.fluid-twophase.lib="$PWD/target/release/libricemath_fluid_twophase_capi.so" --enable-native-access=ALL-UNNAMED -cp target/java/classes:target/java/test com.ricemath.fluidtwophase.OverloadTest
java -cp target/java/classes:target/java/test com.ricemath.fluidtwophase.CoverageTest
case "$(uname -s)" in
  Linux) JAVA_OS=linux; JAVA_FILE=libricemath_fluid_twophase_capi.so ;;
  Darwin) JAVA_OS=macos; JAVA_FILE=libricemath_fluid_twophase_capi.dylib ;;
  *) fail "unsupported Java gate host: $(uname -s)" ;;
esac
case "$(uname -m)" in
  x86_64|amd64) JAVA_ARCH=x86_64 ;;
  aarch64|arm64) JAVA_ARCH=aarch64 ;;
  *) fail "unsupported Java gate architecture: $(uname -m)" ;;
esac
mkdir -p "target/java/resources/native/$JAVA_OS-$JAVA_ARCH" target/java/resources/META-INF
cp "target/release/$JAVA_FILE" "target/java/resources/native/$JAVA_OS-$JAVA_ARCH/"
cp LICENSE-MIT LICENSE-APACHE NOTICE target/java/resources/META-INF/
jar --create --file target/java/ricemath-fluid-twophase.jar -C target/java/classes . -C target/java/resources .
bash java/check-jar.sh target/java/ricemath-fluid-twophase.jar
javadoc -Xdoclint:all -Werror -quiet -encoding UTF-8 -d target/java/doc -sourcepath java/src/main/java com.ricemath.fluidtwophase
step "C#: offline build, dotnet format and console tests over the C library (csharp/)"
mkdir -p target/csharp
cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/csharp/fixture_results.tsv
bash csharp/run_tests.sh target/csharp/fixture_results.tsv
bash csharp/pack.sh
step "R: package build and testthat replay of the fixture stream (r/)"
python3 -I r/tools/gen.py --check || fail "r/man or r/README.md is not current: run python3 -I r/tools/gen.py"
mkdir -p target/r
cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/r/fixture_results.tsv
(
  R_ROOT="$PWD"
  export PATH="$HOME/.local/rlang/bin:$PATH"
  export RICEMATH_FLUID_TWOPHASE_RESULTS="$R_ROOT/target/r/fixture_results.tsv"
  R_WORK=$(mktemp -d "$R_ROOT/target/r/build.XXXXXX")
  mkdir -p "$R_WORK/lib"
  cp -r r "$R_WORK/pkg"
  PKG_CPPFLAGS="-I$R_ROOT/capi/include" PKG_LIBS="-L$R_ROOT/target/release -Wl,-rpath,$R_ROOT/target/release -lricemath_fluid_twophase_capi" \
    R CMD INSTALL --library="$R_WORK/lib" "$R_WORK/pkg"
  R_LIBS="$R_WORK/lib" Rscript -e 'library(testthat); library(fluidtwophase); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
) || fail "R package build or testthat replay failed"
step "Fortran: fpm builds the package over the C library, replays the test data and runs the example"
bash fortran/run_tests.sh
step "COBOL: cobc builds the tests over the C library, replays the test data and runs the examples"
bash cobol/run_tests.sh
cargo test --offline --locked $J --test cobol_coverage
step "Perl: standalone CPAN tarball smoke test"
(
  CPAN_ROOT="$PWD"
  CPAN_TMP=$(mktemp -d)
  trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$CPAN_TMP"' EXIT
  python3 - "$CPAN_ROOT/perl" "$CPAN_TMP/source" <<'PYCPAN'
import shutil
import sys
shutil.copytree(sys.argv[1], sys.argv[2])
PYCPAN
  cd "$CPAN_TMP/source"
  perl Makefile.PL
  make distcheck
  make dist
  mkdir "$CPAN_TMP/unpacked"
  tar -xzf Math-RiceMath-FluidTwophase-v0.1.2.tar.gz -C "$CPAN_TMP/unpacked"
  cd "$CPAN_TMP/unpacked/Math-RiceMath-FluidTwophase-v0.1.2"
  perl Makefile.PL
  env -u RICEMATH_FLUID_TWOPHASE_RESULTS -u RICEMATH_FLUIDTWOPHASE_RESULTS \
    RICEMATH_FLUIDTWOPHASE_LIB="$CPAN_ROOT/target/release/libricemath_fluid_twophase_capi.so" \
    make test
)
step "MATLAB: generated files match the C header"
MATLAB_START=$SECONDS
python3 -I tools/matlab/gen_mex.py --check
echo "MATLAB generation seconds: $((SECONDS - MATLAB_START))"
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
MATLAB_START=$SECONDS
for tool in mh_style mh_lint mh_metric; do
  if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/; else "$tool" matlab/; fi
done
if grep -rnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^[:space:]].*|pragma Justify\(mh_metric, "[^"]+", "[^"[:space:]][^"]*"\);'; then
  echo "MATLAB lint exceptions need a reason"; exit 1
fi
echo "MATLAB miss_hit seconds: $((SECONDS - MATLAB_START))"
step "MATLAB: MEX gateway C lint"
MATLAB_START=$SECONDS
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
OCTAVE_INC=$(mkoctfile -p OCTINCLUDEDIR)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $MATLAB_INC -isystem "$OCTAVE_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$OCTAVE_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC --include="$OCTAVE_INC/mex.h" matlab/src/mex_core.c
echo "MATLAB C lint seconds: $((SECONDS - MATLAB_START))"
step "MATLAB: mkoctfile --mex build and Octave tests"
MATLAB_START=$SECONDS
cargo build --offline --locked $J --release -p ricemath-fluid-twophase-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fluidtwophase_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB build/tests seconds: $((SECONDS - MATLAB_START))"
EXCEL_START=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "Not applicable: excel/tools/addin.mjs is not present; functions.json check"
fi
step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
step "Excel: eslint (typescript-eslint strict) and prettier --check"
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
if ! awk '
  /eslint-disable/ && $0 !~ /^[[:space:]]*\/\/ eslint-disable-next-line [@[:alnum:]_\/-]+(, [@[:alnum:]_\/-]+)* -- [^[:space:]].*$/ {
    print FILENAME ":" FNR ": eslint-disable needs a named rule and a -- reason"; bad = 1
  }
  END { exit bad }
' $(find excel -type f \( -name '*.ts' -o -name '*.mjs' \) | sort); then
  exit 1
fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "Not applicable: excel/manifest.xml is not present; manifest check"
fi
step "Excel: custom functions under Node over the wasm module"
RICEMATH_FLUID_TWOPHASE_WASM="$PWD/target/wasm/ricemath_fluid_twophase_wasm.wasm" RICEMATH_FLUID_TWOPHASE_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "Not applicable: excel/tools/addin.mjs is not present; add-in build"
fi
echo "Excel steps seconds: $((SECONDS - EXCEL_START))"
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
XLL_START=$SECONDS
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-twophase-capi
echo "XLL static library seconds: $((SECONDS - XLL_START))"
step "XLL: cross build with -Werror"
XLL_START=$SECONDS
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fluid-twophase-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_fluid_twophase_capi.a"
# -static-libgcc: a shared mingw link otherwise imports libgcc_s_seh-1.dll, which wine does not ship (LoadLibrary error 126).
"$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_fluidtwophase.xll
"$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
echo "XLL cross build seconds: $((SECONDS - XLL_START))"
step "XLL: clang-tidy and cppcheck"
XLL_START=$SECONDS
XLL_MINGW_INCLUDE=$("$XLL_CC" -print-file-name=../../../../x86_64-w64-mingw32/include)
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_MINGW_INCLUDE"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
echo "XLL C lint seconds: $((SECONDS - XLL_START))"
step "XLL: UDF harness under wine"
XLL_START=$SECONDS
cargo run --offline --locked $J --quiet -p ricemath-fluid-twophase-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fluidtwophase.xll target/xll/fixture_results.tsv tests/fixtures
echo "XLL harness seconds: $((SECONDS - XLL_START))"
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
