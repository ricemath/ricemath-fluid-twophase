//! Checks of the guide page on numbers with an uncertainty: the plain call comes first, the page says
//! that nothing changes without uncertainty, and each Rust example prints the text that the page shows.

use core::fmt::Write as _;

thread_local! {
    static OUT: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
}

// In this file, `println!` writes into a buffer of the running test. The page examples print with
// `println!`, and each test compares the buffer with the printed text on the page.
macro_rules! println {
    ($($arg:tt)*) => {
        {
            let line = format!($($arg)*);
            OUT.with(|out| {
                let _ = writeln!(out.borrow_mut(), "{line}");
            });
        }
    };
}

const GUIDE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

fn take_output() -> String {
    OUT.with(|out| {
        core::mem::take(&mut *out.borrow_mut())
            .trim_end()
            .to_owned()
    })
}

fn normalized(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The code block and the printed block that follow the heading `## <title>` of the guide.
fn page_example(title: &str) -> (String, String) {
    let start = GUIDE.find(&format!("\n### {title}\n")).expect("heading");
    let rest = &GUIDE[start + 1..];
    let rest = &rest[..rest[4..].find("\n#").map_or(rest.len(), |n| n + 4)];
    let code = rest
        .split("```rust\n")
        .nth(1)
        .and_then(|p| p.split("```").next())
        .expect("code");
    let text = rest
        .split("```text\n")
        .nth(1)
        .and_then(|p| p.split("```").next())
        .expect("text");
    (normalized(code), normalized(text))
}

fn check(title: &str, body: &str) {
    let (code, printed) = page_example(title);
    assert_eq!(
        code,
        normalized(body),
        "the page example {title} differs from its test"
    );
    assert_eq!(
        take_output(),
        printed,
        "the output of {title} differs from the page"
    );
}

// Given the plain example of the page, when the gate runs it, then its output is the output on the page.
#[test]
fn plain_example_prints_the_page_output() {
    let body = r#"use ricemath_fluid_twophase::{Phases, homogeneous_void_fraction};
let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
let alpha = homogeneous_void_fraction(0.01, phases).unwrap();
println!("void fraction {alpha:.4}");"#;
    {
        use ricemath_fluid_twophase::{Phases, homogeneous_void_fraction};
        let phases = Phases::new(1000.0_f64, 1.0, 1e-3, 1.8e-5).unwrap();
        let alpha = homogeneous_void_fraction(0.01, phases).unwrap();
        println!("void fraction {alpha:.4}");
    }
    check("Plain call", body);
}

// Given the uncertain example of the page, when the gate runs it, then its output is the output on the page.
#[test]
fn uncertain_example_prints_the_page_output() {
    let body = r#"use ricemath_fluid_twophase::Phases;
use ricemath_fluid_twophase::basic::homogeneous_void_fraction_u;
use ricemath_fluid_twophase::uncertain::Measured;
let exact = Measured::exact;
let phases = Phases::new_u(exact(1000.0_f64), exact(1.0), exact(1e-3), exact(1.8e-5)).unwrap();
let x = Measured::new(0.01, 0.002).unwrap();
let alpha = homogeneous_void_fraction_u(x, phases).unwrap();
println!("void fraction {:.4} +/- {:.4}", alpha.value, alpha.std_dev);"#;
    {
        use ricemath_fluid_twophase::Phases;
        use ricemath_fluid_twophase::basic::homogeneous_void_fraction_u;
        use ricemath_fluid_twophase::uncertain::Measured;
        let exact = Measured::exact;
        let phases =
            Phases::new_u(exact(1000.0_f64), exact(1.0), exact(1e-3), exact(1.8e-5)).unwrap();
        let x = Measured::new(0.01, 0.002).unwrap();
        let alpha = homogeneous_void_fraction_u(x, phases).unwrap();
        println!("void fraction {:.4} +/- {:.4}", alpha.value, alpha.std_dev);
    }
    check("Uncertain call", body);
}

// Given an input within two standard deviations of its limit, when the call runs, then the page shows the warning.
#[test]
fn warning_example_prints_the_page_output() {
    let body = r#"use ricemath_fluid_twophase::Phases;
use ricemath_fluid_twophase::basic::homogeneous_void_fraction_u;
use ricemath_fluid_twophase::uncertain::Measured;
let exact = Measured::exact;
let phases = Phases::new_u(exact(1000.0_f64), exact(1.0), exact(1e-3), exact(1.8e-5)).unwrap();
let x = Measured::new(0.001, 0.001).unwrap();
let alpha = homogeneous_void_fraction_u(x, phases).unwrap();
println!("void fraction {:.4} +/- {:.4}", alpha.value, alpha.std_dev);
if let Some(warning) = alpha.warning {
    println!("warning: {warning}");
}"#;
    {
        use ricemath_fluid_twophase::Phases;
        use ricemath_fluid_twophase::basic::homogeneous_void_fraction_u;
        use ricemath_fluid_twophase::uncertain::Measured;
        let exact = Measured::exact;
        let phases =
            Phases::new_u(exact(1000.0_f64), exact(1.0), exact(1e-3), exact(1.8e-5)).unwrap();
        let x = Measured::new(0.001, 0.001).unwrap();
        let alpha = homogeneous_void_fraction_u(x, phases).unwrap();
        println!("void fraction {:.4} +/- {:.4}", alpha.value, alpha.std_dev);
        if let Some(warning) = alpha.warning {
            println!("warning: {warning}");
        }
    }
    check("A warning", body);
}

// Given the guide page, when a reader looks for the plain call, then it comes first and the second section says nothing changes.
#[test]
fn plain_call_comes_first_and_nothing_changes_without_uncertainty() {
    let plain = GUIDE.find("### Plain call").expect("plain");
    let uncertain = GUIDE.find("### Uncertain call").expect("uncertain");
    assert!(plain < uncertain);
    let sections: Vec<&str> = GUIDE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(sections[1], "## Without uncertainty nothing changes");
    for word in [
        "correlat",
        "first order",
        "unavailable",
        "near_limit",
        "independent",
    ] {
        assert!(GUIDE.contains(word), "the page must explain {word}");
    }
}

// Given the guide, README.md and the guide index, when a reader looks for the plain call, then the README and the index come first and link the guide.
#[test]
fn readme_and_index_link_the_guide_after_the_plain_calls() {
    let readme = include_str!("../README.md");
    let section = readme
        .find("\n## Numbers with an uncertainty\n")
        .expect("section");
    assert!(section > readme.find("\n## Quick start\n").expect("quick start"));
    assert!(!readme[..section].to_lowercase().contains("uncertain"));
    let body = &readme[section + 1..];
    let body = &body[..body[4..].find("\n## ").map_or(body.len(), |n| n + 4)];
    assert!(body.contains("docs/guide/numbers-with-an-uncertainty.md"));
    let lines = body.lines().filter(|l| !l.trim().is_empty()).count();
    assert!(
        (5..=25).contains(&lines),
        "short section, got {lines} lines"
    );
    assert!(include_str!("../docs/guide/index.md").contains("(numbers-with-an-uncertainty.md)"));
}

// Given each language page, when it is read, then it links the guide page and the functions page says which functions are plain only.
#[test]
fn functions_page_names_the_forms_and_the_plain_only_functions() {
    let page = include_str!("../docs/pages/functions.md");
    let section = &page[page
        .find("\n## Numbers with an uncertainty\n")
        .expect("section")..];
    assert!(section.contains("numbers-with-an-uncertainty.md"));
    assert!(section.contains("plain numbers only"));
    for line in include_str!("../docs/uncertainty-scope.md").lines() {
        let Some(rest) = line.strip_prefix("| `") else {
            continue;
        };
        if !line.contains("| yes |") {
            continue;
        }
        let name = rest.split('`').next().unwrap().rsplit("::").next().unwrap();
        assert!(
            section.contains(&format!("`{name}_u`")) || section.contains(&format!("{name}_u")),
            "functions.md has no line for {name}"
        );
    }
}
