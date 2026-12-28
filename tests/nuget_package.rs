//! The package workflow uploads one artifact and stores no key. The gate runs the pack script.

const WORKFLOW: &str = include_str!("../.github/workflows/nuget.yml");
const GATE: &str = include_str!("../tools/gate.sh");
const PROJECT: &str = include_str!("../csharp/src/RiceMath.FluidTwophase.csproj");
const PACK: &str = include_str!("../csharp/pack.sh");
const PAGE: &str = include_str!("../csharp/README.md");

// Given nuget.yml, when read, then it uploads nuget-package and has no publish step and no key.
#[test]
fn nuget_workflow_uploads_the_package_and_stores_no_key() {
    assert!(
        WORKFLOW.contains("name: nuget-package\n"),
        "the artifact is nuget-package"
    );
    assert!(
        WORKFLOW.contains("bash csharp/pack.sh target/csharp/native\n"),
        "the package job runs the pack script"
    );
    assert!(
        !WORKFLOW
            .lines()
            .any(|line| line.trim_start().starts_with("publish:")),
        "there is no publish job"
    );
    assert!(
        !WORKFLOW.contains("NUGET_API_KEY") && !WORKFLOW.contains("secrets."),
        "the workflow stores no key"
    );
    assert!(
        !WORKFLOW.contains("dotnet nuget push"),
        "the workflow has no push step"
    );
}

// Given tools/gate.sh, when the C# step is read, then it runs csharp/pack.sh.
#[test]
fn gate_runs_the_pack_script() {
    assert!(
        GATE.contains("bash csharp/pack.sh\n"),
        "the gate runs the pack script"
    );
}

// Given the package project and the page, when read, then the package metadata and the install line are present.
#[test]
fn package_project_and_page_name_the_package() {
    assert!(PROJECT.contains("<PackageId>RiceMath.FluidTwophase</PackageId>"));
    assert!(PROJECT.contains("<Authors>Kevin J. Rice</Authors>"));
    assert!(PROJECT.contains("<Version>0.1.2</Version>"));
    assert!(
        PROJECT.contains("<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>")
    );
    assert!(PROJECT.contains("<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>"));
    assert!(PROJECT.contains("https://github.com/ricemath/ricemath-fluid-twophase"));
    assert!(PROJECT.contains("<PackageReadmeFile>README.md</PackageReadmeFile>"));
    assert!(PROJECT.contains("<GenerateDocumentationFile>true</GenerateDocumentationFile>"));
    assert!(PROJECT.contains("NativeDir"));
    assert!(PACK.contains("RiceMath.FluidTwophase.$version.nupkg"));
    assert!(PAGE.contains("dotnet add package RiceMath.FluidTwophase"));
    assert!(PAGE.contains("linux-x64"));
    assert!(PAGE.contains("win-x64"));
}
