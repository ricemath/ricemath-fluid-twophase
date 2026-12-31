//! Given/When/Then tests for the switch to the checked core number traits.

use std::fs;
use std::path::Path;
use std::process::Command;

/// True when the program succeeds; repository tests require it.
fn can_start(program: &str) -> bool {
    let started = Command::new(program)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    assert!(
        started || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "MISSING TOOL: {program}"
    );
    if !started {
        eprintln!("SKIP: {program} cannot start");
    }
    started
}

use ricemath_fluid_twophase::Float;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

// Private copies of the old operations (libm for every non-exact function).
trait Old: Copy {
    fn o_abs(self) -> Self;
    fn o_min(self, o: Self) -> Self;
    fn o_max(self, o: Self) -> Self;
    fn o_sqrt(self) -> Self;
    fn o_cbrt(self) -> Self;
    fn o_powf(self, p: Self) -> Self;
    fn bits(self) -> u64;
    fn from_f64_old(v: f64) -> Self;
}

impl Old for f32 {
    fn o_abs(self) -> Self {
        f32::from_bits(self.to_bits() & 0x7fff_ffff)
    }
    fn o_min(self, o: Self) -> Self {
        if self < o { self } else { o }
    }
    fn o_max(self, o: Self) -> Self {
        if self > o { self } else { o }
    }
    fn o_sqrt(self) -> Self {
        libm::sqrtf(self)
    }
    fn o_cbrt(self) -> Self {
        libm::cbrtf(self)
    }
    fn o_powf(self, p: Self) -> Self {
        libm::powf(self, p)
    }
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
    fn from_f64_old(v: f64) -> Self {
        f32::from_bits(narrow_bits(v.to_bits()))
    }
}

/// Round-to-nearest-even narrowing of f64 bits to f32 bits, done on the integer bits.
fn narrow_bits(bits: u64) -> u32 {
    let sign = u32::try_from(bits >> 63).unwrap_or(0) << 31;
    let exp = i64::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
    let man = bits & ((1u64 << 52) - 1);
    if exp == 0x7ff {
        if man == 0 {
            return sign | 0x7f80_0000;
        }
        let payload = u32::try_from(man >> 29).unwrap_or(0) & 0x003f_ffff;
        return sign | 0x7fc0_0000 | payload;
    }
    if exp == 0 {
        return sign;
    }
    let e = exp - 1023;
    if e >= 128 {
        return sign | 0x7f80_0000;
    }
    let sig = (1u64 << 52) | man;
    let shift = if e >= -126 { 29 } else { 29 + (-126 - e) };
    if shift >= 64 {
        return sign;
    }
    let q = sig >> shift;
    let rem = sig & ((1u64 << shift) - 1);
    let half = 1u64 << (shift - 1);
    let up = u64::from(rem > half || (rem == half && q & 1 == 1));
    let base = if e >= -126 {
        u64::try_from(e + 126).unwrap_or(0) << 23
    } else {
        0
    };
    sign | u32::try_from(base + q + up).unwrap_or(0x7f80_0000)
}

impl Old for f64 {
    fn o_abs(self) -> Self {
        f64::from_bits(self.to_bits() & 0x7fff_ffff_ffff_ffff)
    }
    fn o_min(self, o: Self) -> Self {
        if self < o { self } else { o }
    }
    fn o_max(self, o: Self) -> Self {
        if self > o { self } else { o }
    }
    fn o_sqrt(self) -> Self {
        libm::sqrt(self)
    }
    fn o_cbrt(self) -> Self {
        libm::cbrt(self)
    }
    fn o_powf(self, p: Self) -> Self {
        libm::pow(self, p)
    }
    fn bits(self) -> u64 {
        self.to_bits()
    }
    fn from_f64_old(v: f64) -> Self {
        v
    }
}

/// Edge values plus every number of the unchanged f64 fixture file (read, never typed).
fn samples() -> Vec<f64> {
    let mut v = vec![
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
        f64::MIN_POSITIVE,
        f64::MIN_POSITIVE / 4.0,
        -f64::MIN_POSITIVE / 4.0,
        f64::from(f32::MIN_POSITIVE) / 8.0,
        f64::MAX,
        -f64::MAX,
        f64::EPSILON,
        1.0,
        -1.0,
        0.5,
        2.0,
    ];
    let text = fs::read_to_string(root().join("tests/fixtures/values.tsv")).unwrap();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        for tok in line.split_whitespace() {
            if let Ok(x) = tok.parse::<f64>() {
                v.push(x);
                v.push(-x);
            }
        }
    }
    v
}

fn s_to_work<T: Float + Old>(s: f64) -> u64 {
    T::from_f64_old(s).to_f64().to_bits()
}

fn compare<T: Float + Old>() {
    let xs: Vec<T> = samples().into_iter().map(T::from_f64_old).collect();
    assert!(xs.len() > 100, "fixture values were not read");
    for &x in &xs {
        assert_eq!(x.abs().bits(), x.o_abs().bits());
        assert_eq!(x.sqrt().bits(), x.o_sqrt().bits());
        assert_eq!(x.cbrt().bits(), x.o_cbrt().bits());
        assert_eq!(x.is_nan(), x.partial_cmp(&x).is_none());
        assert_eq!(x.is_finite(), x * T::ZERO == T::ZERO);
    }
    for (i, &x) in xs.iter().enumerate() {
        for &y in xs.iter().skip(i % 7).step_by(5).take(40) {
            assert_eq!(x.min(y).bits(), x.o_min(y).bits());
            assert_eq!(x.max(y).bits(), x.o_max(y).bits());
            assert_eq!(x.powf(y).bits(), x.o_powf(y).bits());
        }
    }
    for s in samples() {
        assert_eq!(T::from_f64(s).bits(), T::from_f64_old(s).bits());
        assert_eq!(T::from_f64(s).to_f64().to_bits(), s_to_work::<T>(s));
    }
}

#[test]
fn core_operations_keep_all_existing_bits() {
    // Given old f32 and f64 operations, when compared with the core, then the bits are equal.
    compare::<f32>();
    compare::<f64>();
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new("python3")
        .arg("-I")
        .args(args)
        .current_dir(root())
        .output()
        .unwrap()
}

#[test]
fn core_snapshot_check_rejects_changed_files() {
    if !can_start("python3") {
        return;
    }
    // Given the true copy and changed temporary copies, when the self-test runs, then it passes.
    let out = run(&["tools/check_core_snapshot.py"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let out = run(&["tools/check_core_snapshot.py", "--self-test"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("self-test ok"));
}

#[test]
fn manifest_uses_one_core_package_and_the_root_patch() {
    // Given the manifests, when read, then one package and the neutral patch path are used.
    let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let snapshot =
        fs::read_to_string(root().join("vendor/generated/ricemath-core/SNAPSHOT")).unwrap();
    let name = snapshot
        .lines()
        .find_map(|l| l.strip_prefix("package "))
        .unwrap();
    let dep = format!("num_core = {{ package = \"{name}\", version = \"0.1.3\" }}");
    assert_eq!(manifest.matches(&dep).count(), 1);
    assert_eq!(manifest.matches("[patch.crates-io]").count(), 1);
    let patch = format!("{name} = {{ path = \"vendor/generated/ricemath-core\" }}");
    assert_eq!(manifest.matches(&patch).count(), 1);
    assert!(manifest.contains("libm = \"=0.2.16\""));
    let lock = fs::read_to_string(root().join("Cargo.lock")).unwrap();
    assert_eq!(lock.matches(&format!("name = \"{name}\"")).count(), 1);
    assert_eq!(
        lock.matches("name = \"libm\"\nversion = \"0.2.16\"")
            .count(),
        1
    );
}

#[test]
fn package_excludes_core_snapshot() {
    if !can_start("python3") || !can_start("git") {
        return;
    }
    // Given the package list, when listed offline, then the copy is not in it and the rest is.
    let out = Command::new("cargo")
        .args(["package", "--list", "--offline", "--allow-dirty"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let list = String::from_utf8(out.stdout).unwrap();
    let files: Vec<&str> = list.lines().collect();
    assert!(files.iter().all(|f| !f.starts_with("vendor/")));
    let tracked = Command::new("git")
        .args([
            "ls-files",
            "src",
            "tests",
            "Cargo.toml",
            "README.md",
            "LICENSE-MIT",
        ])
        .current_dir(root())
        .output()
        .unwrap();
    let tracked = String::from_utf8(tracked.stdout).unwrap();
    assert!(tracked.lines().count() > 20);
    // Repository tests that Cargo.toml leaves out on purpose ("!/path" in `include`).
    let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let left_out: Vec<&str> = manifest
        .split('"')
        .filter_map(|t| t.strip_prefix("!/"))
        .collect();
    let is_left_out = |f: &str| {
        left_out.iter().any(|p| match p.strip_suffix("/**") {
            Some(dir) => f.starts_with(&format!("{dir}/")),
            None => match p.split_once('*') {
                Some((head, tail)) => f.starts_with(head) && f.ends_with(tail),
                None => *p == f,
            },
        })
    };
    for f in tracked.lines() {
        if is_left_out(f) {
            assert!(!files.contains(&f), "{f} must not be in the package");
            continue;
        }
        assert!(files.contains(&f), "{f} is missing from the package");
    }
}
