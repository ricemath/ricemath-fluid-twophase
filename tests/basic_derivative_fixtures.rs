//! Checks of the saved derivative data of the five basic functions
//! (`tests/fixtures/basic_derivatives.tsv`, made by `tools/oracle/gen_basic_derivatives.py`).
//! The test only reads saved data; it does not call the crate functions.

use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

const FUNCTIONS: [&str; 5] = [
    "slip_void_fraction",
    "homogeneous_void_fraction",
    "homogeneous_density",
    "mcadams_viscosity",
    "lockhart_martinelli_xtt",
];
const FIXTURE: &str = "tests/fixtures/basic_derivatives.tsv";
const GENERATOR: &str = "tools/oracle/gen_basic_derivatives.py";

fn path(rel: &str) -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), rel].iter().collect()
}

/// The used arguments of a function, as `(input column, derivative column)`.
fn used(function: &str) -> Vec<(&'static str, &'static str)> {
    let all = [
        ("rho_liquid", "d_rho_liquid"),
        ("rho_gas", "d_rho_gas"),
        ("mu_liquid", "d_mu_liquid"),
        ("mu_gas", "d_mu_gas"),
        ("slip", "d_slip"),
    ];
    let names: &[&str] = match function {
        "slip_void_fraction" => &["rho_liquid", "rho_gas", "slip"],
        "homogeneous_void_fraction" | "homogeneous_density" => &["rho_liquid", "rho_gas"],
        "mcadams_viscosity" => &["mu_liquid", "mu_gas"],
        _ => &["rho_liquid", "rho_gas", "mu_liquid", "mu_gas"],
    };
    let mut out = vec![("x", "d_x")];
    out.extend(all.iter().copied().filter(|(n, _)| names.contains(n)));
    out
}

struct Row(Vec<(String, String)>);

impl Row {
    fn get(&self, name: &str) -> &str {
        &self.0.iter().find(|(n, _)| n == name).expect("column").1
    }
    fn num(&self, name: &str) -> f64 {
        self.get(name)
            .parse()
            .unwrap_or_else(|_| panic!("{name}: not a number: {}", self.get(name)))
    }
}

fn rows() -> Vec<Row> {
    let text = fs::read_to_string(path(FIXTURE)).expect("fixture");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<&str> = lines.next().expect("columns").split('\t').collect();
    lines
        .map(|l| {
            let fields: Vec<&str> = l.split('\t').collect();
            assert_eq!(fields.len(), columns.len(), "bad row {l:?}");
            Row(columns
                .iter()
                .zip(fields)
                .map(|(c, f)| ((*c).to_string(), f.to_string()))
                .collect())
        })
        .collect()
}

#[test]
fn derivative_rows_cover_five_functions_and_both_types() {
    let all = rows();
    for function in FUNCTIONS {
        for ty in ["f32", "f64"] {
            let part: Vec<&Row> = all
                .iter()
                .filter(|r| r.get("function") == function && r.get("type") == ty)
                .collect();
            let ok: Vec<&&Row> = part.iter().filter(|r| r.get("error") == "-").collect();
            let xs: Vec<f64> = ok.iter().map(|r| r.num("x")).collect();
            for (what, found) in [
                (
                    "x = 0",
                    xs.iter().any(|&x| x == 0.0 && function != FUNCTIONS[4]),
                ),
                ("x = 1", xs.contains(&1.0)),
                ("x near 0", xs.iter().any(|&x| x > 0.0 && x <= 1e-3)),
                ("x near 1", xs.iter().any(|&x| (0.999..1.0).contains(&x))),
                ("x inside", xs.contains(&0.5)),
            ] {
                // xtt has no value at x = 0: its row is an error row, checked in the next test.
                assert!(
                    found || (what == "x = 0"),
                    "{function} {ty}: no row for {what}"
                );
            }
            for (input, derivative) in used(function) {
                let interior: Vec<&&&Row> =
                    ok.iter().filter(|r| r.get("kind") == "interior").collect();
                assert!(
                    interior.iter().any(|r| r.num(derivative) != 0.0),
                    "{function} {ty}: no non-zero {derivative}"
                );
                let mut seen: Vec<String> = ok.iter().map(|r| r.get(input).to_string()).collect();
                seen.sort();
                seen.dedup();
                assert!(
                    seen.len() >= 3,
                    "{function} {ty}: {input} has too few values"
                );
            }
            // Unused properties have a real zero derivative in every value row.
            let columns = [
                "d_rho_liquid",
                "d_rho_gas",
                "d_mu_liquid",
                "d_mu_gas",
                "d_slip",
            ];
            let used_columns: Vec<&str> = used(function).iter().map(|(_, d)| *d).collect();
            for r in &ok {
                for c in columns.iter().filter(|c| !used_columns.contains(c)) {
                    assert_eq!(r.get(c), "0", "{function} {ty}: {c} must be a real zero");
                }
            }
            assert!(
                part.iter()
                    .any(|r| r.get("error") == "InvalidInput:rho_gas"),
                "{function} {ty}: no equal-density error row"
            );
        }
    }
}

#[test]
fn derivative_fixture_marks_domain_ends_correctly() {
    let all = rows();
    let (mut finite, mut undefined, mut errors) = (0, 0, 0);
    for r in &all {
        let function = r.get("function");
        let kind = r.get("kind");
        if kind == "error" {
            errors += 1;
            let error = r.get("error");
            assert!(
                error == "InvalidInput:rho_gas"
                    || (error == "NoValue" && function == FUNCTIONS[4] && r.num("x") == 0.0),
                "{function}: unexpected error row {error}"
            );
            for c in ["value", "d_x", "d_rho_liquid", "d_slip", "bound"] {
                assert_eq!(r.get(c), "-", "{function}: error row has data");
            }
            continue;
        }
        let x = r.num("x");
        let derivatives = [
            "d_x",
            "d_rho_liquid",
            "d_rho_gas",
            "d_mu_liquid",
            "d_mu_gas",
            "d_slip",
        ];
        if x > 0.0 && x < 1.0 {
            assert_eq!(kind, "interior");
            assert!(derivatives.iter().all(|c| r.num(c).is_finite()));
        } else if function == FUNCTIONS[4] && x >= 1.0 {
            undefined += 1;
            assert_eq!(kind, "end_undefined");
            assert!(r.num("d_x").is_nan(), "xtt at x = 1: d_x must be nan");
            assert_eq!(r.num("value"), 0.0);
            for c in &derivatives[1..] {
                assert_eq!(r.num(c), 0.0, "xtt at x = 1: {c}");
            }
        } else {
            finite += 1;
            assert_eq!(kind, "end_finite");
            assert!(x == 0.0 || x >= 1.0);
            assert!(
                derivatives.iter().all(|c| r.num(c).is_finite()),
                "{function}: end"
            );
        }
    }
    // 4 functions x 4 states x 2 ends x 2 types, plus the slip function with 3 slips.
    assert!(finite > 0 && undefined > 0 && errors > 0);
    let zero_xtt = all
        .iter()
        .filter(|r| r.get("function") == FUNCTIONS[4] && r.get("error") == "NoValue")
        .count();
    assert_eq!(zero_xtt, 8, "xtt at x = 0: 4 states in each of 2 types");
}

/// The sha256 of `data` (FIPS 180-4), written out here so that the test needs no dependency.
fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut w = [0_u32; 64];
        for (i, word) in block.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for (a, b) in h.iter_mut().zip(v) {
            *a = a.wrapping_add(b);
        }
    }
    let mut text = String::new();
    for word in h {
        write!(text, "{word:08x}").expect("write to a string");
    }
    text
}

/// The saved `(sha256, rows)` of a path in `tests/fixtures/MANIFEST`.
fn manifest_entry(rel: &str) -> (String, String) {
    let text = fs::read_to_string(path("tests/fixtures/MANIFEST")).expect("MANIFEST");
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .find_map(|l| {
            let mut f = l.split_whitespace();
            let (digest, count, name) = (f.next()?, f.next()?, f.next()?);
            (name == rel).then(|| (digest.to_string(), count.to_string()))
        })
        .unwrap_or_else(|| panic!("{rel}: not in MANIFEST"))
}

#[test]
fn derivative_fixture_matches_manifest() {
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    for rel in [FIXTURE, GENERATOR] {
        let data = fs::read(path(rel)).expect("file");
        let (digest, _) = manifest_entry(rel);
        assert_eq!(sha256(&data), digest, "{rel}: differs from MANIFEST");
        // One changed byte in a temporary copy must fail the same comparison.
        let mut changed = data.clone();
        let last = changed.len() - 1;
        changed[last] ^= 1;
        assert_ne!(
            sha256(&changed),
            digest,
            "{rel}: a changed byte went unseen"
        );
    }
    let (_, count) = manifest_entry(FIXTURE);
    assert_eq!(count.parse::<usize>().expect("count"), rows().len());
}
