//! DQA WO-01D: the two lifecycle states release qualification replays because no consumer history
//! reproduces them, each observed only through the CLI. They hold the outcomes the human accepted
//! in FAI WO-04, so a candidate configuration that restores either DBA-27 residual fails.
//! `CODEOS_QUALIFICATION_CONFIGURATION` names the configuration under qualification (default
//! DBA-28, the current accepted behavior).

mod fai_fixture;

use fai_fixture::*;
use std::process::Command;

fn configuration() -> String {
    std::env::var("CODEOS_QUALIFICATION_CONFIGURATION").unwrap_or_else(|_| "DBA-28".into())
}

/// The `status --json` state of one feature checkpoint.
fn checkpoint(fx: &Fixture, feature: &str, id: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_codeos-workflow"))
        .args(["--project", fx.root.to_str().unwrap(), "status", "--json"])
        .output()
        .unwrap();
    let status: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let feature = status["features"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"] == feature)
        .unwrap_or_else(|| panic!("{feature} missing from status"));
    feature["checkpoints"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .map(|c| c["status"].as_str().unwrap().to_owned())
        .unwrap_or_else(|| panic!("{id} missing: {feature}"))
}

/// Residual 1: an inherited claim follows an upstream accepted before Candidate Bundles through the
/// bundle of its passed revalidation.
#[test]
fn an_inherited_claim_follows_a_pre_bundle_upstream_through_its_revalidation() {
    let (fx, _, _) = revalidated_upstream(&configuration(), true);
    fx.spec(
        "F-0002",
        "mode: preserve\nreason: summarizes the route",
        "| summary | Route summary | inherited | F-0001/route | as F-0001 | as F-0001 | none | simulated |\n",
    );
    fx.check("F-0002");
    assert_eq!(checkpoint(&fx, "F-0002", "F5"), "COMPLETE");
}

/// Residual 2: after acceptance, a test-runner configuration change leaves web-scoped production
/// evidence current, so revalidation reuses it instead of a new production run.
#[test]
fn a_test_runner_configuration_change_reuses_scoped_production_evidence() {
    let fx = routed_under(
        &configuration(),
        "    provider: [backend]\n    web: [web]\n",
        r#"{"F-0001": {"route": ["provider", "web"]}}"#,
    );
    let evidence = fx.evidence("F-0001");
    fx.accept("F-0001", Some(&evidence));
    // The trigger must be committed after the acceptance second.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    fx.write(
        "web/playwright.config.ts",
        "export default { workers: 1 };\n",
    );
    fx.git(&["add", "-A"]);
    fx.git(&["commit", "-qm", "test-runner configuration"]);

    let output = Command::new(env!("CARGO_BIN_EXE_codeos-workflow"))
        .args(["--project", fx.root.to_str().unwrap()])
        .args(["check", "--workflow", "feature", "--subject", "F-0001"])
        .args(["--revalidation", "--trigger", "HEAD", "--plan"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let plan: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let item = plan["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["item"] == "production_source_evidence")
        .unwrap();
    assert_eq!(item["action"], "reuse", "{item}");
}

/// OBLIGATIONS: who owns, and who is blocked at F9 by, an obligation two Contracts cover, observed
/// through the CLI and the F9 requirement's own query under the configuration being qualified
/// (default DBA-38). From Feature Workflow v17 a draft duplicate is reported to the draft and never
/// blocks the approved owner, and approved duplicates block each covering feature. Under v16 as
/// issued a duplicate leaves no owner and blocks no feature: the known false-approval risk.
#[test]
fn duplicate_obligation_coverage_follows_the_selected_feature_workflow() {
    use codeos_workflow::obligations::unverified_owned;
    use std::fs;

    let configuration =
        std::env::var("CODEOS_QUALIFICATION_CONFIGURATION").unwrap_or_else(|_| "DBA-38".into());
    let fx = Fixture::under(&configuration, "    provider: [backend]\n");
    let version = fx.project().feature_workflow_version().unwrap();
    if version < 16 {
        // Charter obligations start at Feature Workflow v16: nothing to replay (DBA-28 guard run).
        return;
    }
    fx.spec("F-0001", ADVANCE, ROUTE);
    for later in ["F-0002", "F-0003"] {
        fx.spec(
            later,
            &ADVANCE.replace("previous_frontier: entry", "previous_frontier: pending"),
            ROUTE,
        );
    }
    let project = fx.project();
    let charter = fs::read_to_string(project.charter()).unwrap();
    fs::write(
        project.charter(),
        format!("{charter}\n\n| ID | Requirement |\n|---|---|\n| R-1 | Inspect the result |\n| R-2 | Export the result |\n"),
    )
    .unwrap();
    let contract = |feature: &str, scenario: &str, approved: bool| {
        let path = project.contract(feature);
        let mut text = fs::read_to_string(&path).unwrap();
        if !approved {
            text = text.replace("status: APPROVED", "status: DRAFT");
        }
        fs::write(path, format!("{text}\n\n{scenario}\n")).unwrap();
    };
    contract("F-0001", "### Inspect [S-1]\n\ncovers: R-1", true);
    contract("F-0002", "### Inspect again [S-1]\n\ncovers: R-1", false);
    contract("F-0003", "### Export [S-1]\n\ncovers: R-2", true);

    let cli = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_codeos-workflow"))
            .args(["--project", fx.root.to_str().unwrap()])
            .args(args)
            .output()
            .unwrap();
        String::from_utf8(output.stdout).unwrap()
    };
    let r1_owner = || {
        let report: serde_json::Value =
            serde_json::from_str(&cli(&["obligations", "--json"])).unwrap();
        report["obligations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == "R-1")
            .unwrap()["owner"]
            .as_str()
            .map(str::to_owned)
    };
    let blocked = |feature: &str| unverified_owned(&project, feature).unwrap();

    if version >= 17 {
        // A draft duplicate: the approved owner keeps R-1, and only the draft is told to resolve it.
        assert_eq!(r1_owner().as_deref(), Some("F-0001"));
        assert!(cli(&["obligations"]).contains("F-0002's draft Contract covers R-1"));
        assert!(cli(&["preflight", "--subject", "F-0002"])
            .contains("BLOCKED(DEFECT) obligation-coverage: covered by more than one Contract: R-1 (also F-0001)"));
        assert!(cli(&["preflight", "--subject", "F-0001"]).contains("PASS obligation-coverage"));
        assert_eq!(blocked("F-0001"), ["R-1"]);
        assert!(blocked("F-0002").is_empty());

        // Approved duplicates: no owner, and both covering features are blocked; F-0003 is not.
        let path = project.contract("F-0002");
        let text = fs::read_to_string(&path).unwrap();
        fs::write(&path, text.replace("status: DRAFT", "status: APPROVED")).unwrap();
        assert_eq!(r1_owner(), None);
        assert_eq!(blocked("F-0001"), ["R-1"]);
        assert_eq!(blocked("F-0002"), ["R-1"]);
        assert_eq!(blocked("F-0003"), ["R-2"]);
    } else {
        // v16 as issued: the draft's duplicate removes the owner and blocks no feature.
        assert_eq!(r1_owner(), None);
        assert!(!cli(&["preflight", "--subject", "F-0002"]).contains("obligation-coverage"));
        assert!(blocked("F-0001").is_empty());
        assert!(blocked("F-0002").is_empty());
        assert_eq!(blocked("F-0003"), ["R-2"]);
    }
}
