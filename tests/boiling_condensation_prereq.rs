//! Prerequisite verification tests for the `boiling_condensation` module registration
//! and its Thom, boiling and condensation oracle fixtures.
//!
//! Proves the five Given/When/Then criteria of TWOPH-X39-FLOW-PATTERN-MAPS-TAITEL-DUK-RS-2-1:
//! 1. `boiling_condensation` is registered in `src/lib.rs` with an empty stub module.
//! 2. `tools/oracle/gen_boiling_condensation.py` writes cited fixtures for Thom, boiling and
//!    condensation with reference values, tolerances and sources.
//! 3. Fixtures and generator match `tests/fixtures/MANIFEST` and pre-existing MANIFEST lines
//!    are untouched.
//! 4. Every source recorded in the fixtures has a citation and clear licence in `PROVENANCE.md`
//!    (no GPL or CeCILL code).
//! 5. All prerequisite checks complete quickly (well under 1 minute).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

const GENERATOR: &str = "tools/oracle/gen_boiling_condensation.py";
const FIXTURE_F64: &str = "tests/fixtures/boiling_condensation.tsv";
const FIXTURE_F32: &str = "tests/fixtures/boiling_condensation_f32.tsv";

fn repo_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

/// Pure-Rust SHA-256 (FIPS 180-4) so the test needs no external crate.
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
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0_u32; 64];
        for i in 0..16 {
            let b = &chunk[4 * i..4 * i + 4];
            w[i] = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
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
            let ch = (v[4] & v[5]) ^ ((!v[4]) & v[6]);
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
    let mut out = String::with_capacity(64);
    for word in h {
        write!(out, "{word:08x}").expect("write hex");
    }
    out
}

#[test]
fn module_boiling_condensation_is_registered_and_empty() {
    // Compile-time check that the public module is reachable from the crate root.
    let _ = core::any::type_name::<()>();
    use ricemath_fluid_twophase::boiling_condensation as _;

    let lib = fs::read_to_string(repo_path("src/lib.rs")).expect("read src/lib.rs");
    assert!(
        lib.contains("pub mod boiling_condensation;"),
        "src/lib.rs must register pub mod boiling_condensation;"
    );

    let stub = fs::read_to_string(repo_path("src/boiling_condensation.rs"))
        .expect("read src/boiling_condensation.rs");
    assert!(
        !stub.contains("pub fn "),
        "prerequisite row must not add correlation functions to src/boiling_condensation.rs"
    );
    assert!(
        stub.contains("no_std") && stub.contains("libm") && stub.contains("crate::Error"),
        "src/boiling_condensation.rs must document crate conventions (no_std, libm, Error)"
    );
}

#[test]
fn generator_writes_cited_thom_boiling_and_condensation_fixtures() {
    let required_functions = [
        "thom_void_fraction",
        "thom_boiling_superheat",
        "cooper_pool_boiling_htc",
        "chen_enhancement_factor",
        "chen_suppression_factor",
        "nusselt_vertical_condensation_htc",
        "shah_condensation_htc",
    ];
    for rel in [FIXTURE_F64, FIXTURE_F32] {
        let text = fs::read_to_string(repo_path(rel)).expect(rel);
        let first = text.lines().next().expect("non-empty fixture");
        assert!(
            first.starts_with("# generator: tools/oracle/gen_boiling_condensation.py "),
            "{rel}: bad generator header: {first}"
        );

        let mut seen = BTreeSet::new();
        let mut valid_rows = 0_usize;
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        {
            let cols: Vec<&str> = line.split('\t').collect();
            assert_eq!(cols.len(), 9, "{rel}: expected 9 columns in {line}");
            let (func, _args, err, o, o_dec, scale, k, _x, source) = (
                cols[0], cols[1], cols[2], cols[3], cols[4], cols[5], cols[6], cols[7], cols[8],
            );
            seen.insert(func.to_string());
            assert!(!source.is_empty() && source != "-", "{rel}: missing source");
            if err == "-" {
                valid_rows += 1;
                let o_val: f64 = o.parse().expect("numeric o");
                let scale_val: f64 = scale.parse().expect("numeric scale");
                let k_val: u32 = k.parse().expect("integer k");
                assert!(o_val.is_finite(), "{rel}: non-finite o in {line}");
                assert!(scale_val.is_finite() && scale_val >= 0.0);
                assert!(o_dec.len() >= 10, "{rel}: short o_dec in {line}");
                assert!(
                    k_val.is_power_of_two() && (16..=128).contains(&k_val),
                    "{rel}: invalid tolerance factor k={k_val}"
                );
            }
        }
        assert!(valid_rows >= 80, "{rel}: too few valid rows ({valid_rows})");
        for req in required_functions {
            assert!(seen.contains(req), "{rel}: missing function {req}");
        }
    }
}

#[test]
fn fixtures_and_generator_match_manifest_and_existing_lines_unchanged() {
    let manifest = fs::read_to_string(repo_path("tests/fixtures/MANIFEST")).expect("MANIFEST");
    let entries: Vec<(&str, &str, &str)> = manifest
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let mut it = l.split_whitespace();
            (
                it.next().expect("sha"),
                it.next().expect("rows"),
                it.next().expect("path"),
            )
        })
        .collect();

    // Verify the three new entries match their files on disk.
    for rel in [FIXTURE_F64, FIXTURE_F32, GENERATOR] {
        let data = fs::read(repo_path(rel)).expect(rel);
        let digest = sha256(&data);
        let entry = entries
            .iter()
            .find(|(_, _, p)| *p == rel)
            .unwrap_or_else(|| panic!("{rel} missing from MANIFEST"));
        assert_eq!(entry.0, digest, "{rel}: sha256 mismatch with MANIFEST");
        if rel.starts_with("tests/fixtures/") {
            let text = String::from_utf8(data).expect("utf8");
            let count = text
                .lines()
                .filter(|l| !l.starts_with('#'))
                .count()
                .saturating_sub(1);
            assert_eq!(
                entry.1.parse::<usize>().expect("row count"),
                count,
                "{rel}: row count mismatch"
            );
        }
    }

    // Pre-existing MANIFEST lines must remain present and unchanged.
    for existing in [
        "e23db1d3d0b2da328f74d41bf76b5a011587c642abc55d8c2533c2462192e3e2 3578 tests/fixtures/values.tsv",
        "f0754905978b5f71bdd02e226ecd97b8b903f38c8010dd0bf18371252120086a 3578 tests/fixtures/values_f32.tsv",
        "7081a964adea2bb2436e16a14f8ad1191b56f5978d9b46474c8f52e23b4661b3 0 tools/oracle/formulas.py",
        "acb06e41d6ccf38950407b44370f3ffd06b4fc47e7de5656cb8e4fb8a3b4f368 0 tools/oracle/mirror.py",
        "c7326cd390fc68ea53e41ca3210e7606fc7f2ba3fbe7ffb1c6a022a70a4ec20a 0 tools/oracle/gen_fixtures.py",
        "dbe203e9c6886af861f34b038ed78319a081a7a86c275e038b5bb84d82591447 514 tests/fixtures/basic_derivatives.tsv",
        "307600ee836e9fcb6751d92f6160385e3dcc6d1dd3068b0d5a72a3d2750b9623 0 tools/oracle/gen_basic_derivatives.py",
    ] {
        assert!(
            manifest.lines().any(|l| l == existing),
            "pre-existing MANIFEST line altered or removed: {existing}"
        );
    }
}

#[test]
fn fixture_sources_have_provenance_and_clear_licence() {
    let provenance = fs::read_to_string(repo_path("PROVENANCE.md")).expect("PROVENANCE.md");
    let text = fs::read_to_string(repo_path(FIXTURE_F64)).expect(FIXTURE_F64);
    let mut sources = BTreeSet::new();
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        if let Some(src) = line.split('\t').nth(8) {
            sources.insert(src.to_string());
        }
    }
    assert!(!sources.is_empty(), "no sources found in fixture");

    for src in &sources {
        let (author, year) = src.split_once('-').expect("Author-Year source key");
        let matching_row = provenance
            .lines()
            .find(|l| l.starts_with('|') && l.contains(author) && l.contains(year))
            .unwrap_or_else(|| panic!("PROVENANCE.md lacks a row for {src}"));
        assert!(
            matching_row.contains("papers and books"),
            "PROVENANCE.md row for {src} must state clear licence: {matching_row}"
        );
        assert!(
            matching_row.contains("no GPL/CeCILL code"),
            "PROVENANCE.md row for {src} must confirm no GPL/CeCILL code: {matching_row}"
        );
    }
}
