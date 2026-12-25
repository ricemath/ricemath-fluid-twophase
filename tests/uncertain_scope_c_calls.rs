//! Each function that `docs/uncertainty-scope.md` marks "yes" has C calls with uncertainty.
//! `phases::new` is the one exception: it makes the input record.

const HEADER: &str = "capi/include/ricemath_fluid_twophase_uncertain.h";

/// Names of the functions that the scope page has as "yes", without `phases::new`.
fn scope_yes(doc: &str) -> Vec<String> {
    doc.lines()
        .filter_map(|l| l.strip_prefix("| `"))
        .filter_map(|r| {
            let (key, rest) = r.split_once("` | ")?;
            (rest.starts_with("yes | ") && key != "phases::new")
                .then(|| key.split("::").nth(1).unwrap().to_owned())
        })
        .collect()
}

/// The C calls (four for each function) that the header does not declare.
fn missing_calls(names: &[String], header: &str) -> Vec<String> {
    let mut out = Vec::new();
    for n in names {
        for call in [
            format!("rm_fluidtwophase_{n}_propagate("),
            format!("rm_fluidtwophase_{n}_propagate_f32("),
            format!("rm_fluid_twophase_{n}_u("),
            format!("rm_fluid_twophase_{n}_f32_u("),
        ] {
            if !header.contains(&call) {
                out.push(call);
            }
        }
    }
    out
}

#[test]
fn scope_page_and_c_header_agree() {
    // Given the scope page and the uncertain C header, when each "yes" function is looked up,
    // then it has _propagate and _u calls in f64 and f32.
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    let header = std::fs::read_to_string(HEADER).unwrap();
    let names = scope_yes(&doc);
    assert!(names.len() >= 60, "{}", names.len());
    for five in [
        "slip_void_fraction",
        "homogeneous_void_fraction",
        "homogeneous_density",
        "mcadams_viscosity",
        "lockhart_martinelli_xtt",
    ] {
        assert!(names.iter().any(|n| n == five), "{five}");
    }
    assert_eq!(missing_calls(&names, &header), Vec::<String>::new());
}

#[test]
fn a_missing_call_is_found() {
    // Given a header with one call taken away, when it is checked, then the call is named.
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    let header = std::fs::read_to_string(HEADER).unwrap();
    let cut = header.replace("rm_fluid_twophase_mcadams_viscosity_f32_u(", "x_removed(");
    assert_eq!(
        missing_calls(&scope_yes(&doc), &cut),
        vec!["rm_fluid_twophase_mcadams_viscosity_f32_u(".to_owned()]
    );
    let cut = header.replace(
        "rm_fluidtwophase_slip_void_fraction_propagate(",
        "x_removed(",
    );
    assert_eq!(missing_calls(&scope_yes(&doc), &cut).len(), 1);
}
