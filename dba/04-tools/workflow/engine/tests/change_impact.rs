//! IMPACT WO-01: one change-impact assessment decides Current Validity, revalidation eligibility,
//! the plan and `next`. Changed approved meaning precedes evidence deficiencies, uncertainty never
//! restores validity, and a revalidation candidate binds the complete accepted input state.

mod fai_fixture;

use codeos_workflow::contract::ActionType;
use codeos_workflow::verification::{VerificationRecord, VerificationStore};
use codeos_workflow::{candidate, checker, obligations, revalidation};
use fai_fixture::*;
use std::fs;

const SCOPES: &str = "    provider: [backend]\n";
const CHARTER: &str = ".codeos/00-project/charter.md";
const CONTRACT: &str = ".codeos/01-specification/contracts/F-0001_contract.md";
const OBLIGATIONS: &str = "\n\n| ID | Requirement |\n|---|---|\n| R-1 | The driver sees one route |\n| R-2 | The route can be exported |\n\n| ID | Constraint |\n|---|---|\n| C-1 | Governance uses the selected DBA release |\n";

fn commit(fx: &Fixture, message: &str) {
    fx.git(&["add", "-A"]);
    fx.git(&["commit", "-qm", message, "--allow-empty"]);
}

/// Receipts and commits carry second resolution; a trigger must be mechanically later.
fn later() {
    std::thread::sleep(std::time::Duration::from_millis(1100));
}

fn edit(fx: &Fixture, rel: &str, from: &str, to: &str) {
    let path = fx.root.join(rel);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{rel} has no '{from}'");
    fs::write(path, text.replacen(from, to, 1)).unwrap();
}

fn reason(fx: &Fixture) -> Option<&'static str> {
    let assessment = revalidation::acceptance_assessment(&fx.project(), "F-0001").unwrap();
    if assessment.current {
        None
    } else {
        assessment.reason
    }
}

/// The recovery route the common assessment names for a semantic staleness.
fn route(fx: &Fixture) -> (String, ActionType) {
    let assessment = revalidation::acceptance_assessment(&fx.project(), "F-0001").unwrap();
    revalidation::semantic_route(&assessment)
}

fn valid(fx: &Fixture) -> bool {
    revalidation::current_acceptance_valid(&fx.project(), "F-0001").unwrap()
}

/// A pre-candidate project qualification declaring `additions`, as `qualify-project` records it:
/// the configuration it consumed, each constraint's status and the obligation meanings.
fn qualify(fx: &Fixture, additions: &[String], result: &str) {
    let project = fx.project();
    let subject = fx.subject("F-0001");
    let bindings =
        checker::qualification_bindings(&project, &subject, "candidate", additions).unwrap();
    let charter =
        obligations::parse_charter(&fs::read_to_string(project.charter()).unwrap()).unwrap();
    let configuration = codeos_workflow::hashing::file_sha256(&project.codeos_yaml())
        .unwrap()
        .unwrap();
    VerificationStore::at(&fx.root.join(".codeos"))
        .append(&VerificationRecord {
            workflow: "feature".into(),
            subject: "F-0001".into(),
            checkpoint: "candidate".into(),
            verification: "project_qualification".into(),
            result: result.into(),
            bindings,
            command: "qualify-project".into(),
            timestamp: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
            details: Some(serde_json::json!({
                "configuration_sha256": configuration,
                "constraints": [{"id": "C-1", "status": "pass"}],
                "obligation_meaning": {"C-1": charter["C-1"].meaning},
            })),
        })
        .unwrap();
}

fn additions(declared: bool) -> Vec<String> {
    if declared {
        vec![CHARTER.to_string()]
    } else {
        vec![]
    }
}

/// F-0001 owns R-1, contributes to R-2, and is accepted under `configuration`. With `declared`,
/// its Candidate Bundle declares the Charter as a dependency addition (as EvidenceAtlas does).
fn accepted_under(configuration: &str, declared: bool) -> Fixture {
    let fx = Fixture::under(configuration, SCOPES);
    fx.write(
        "claim-scopes.json",
        r#"{"F-0001": {"route": ["provider"]}}"#,
    );
    fx.spec("F-0001", ADVANCE, ROUTE);
    let charter = fs::read_to_string(fx.root.join(CHARTER)).unwrap();
    fx.write(CHARTER, &format!("{charter}{OBLIGATIONS}"));
    let contract = fs::read_to_string(fx.root.join(CONTRACT)).unwrap();
    fx.write(
        CONTRACT,
        &contract.replacen(
            "## Reality Basis",
            "## Scenarios\n\n### Route [S-1]\n\ncovers: R-1\ncontributes: R-2\n\n## Reality Basis",
            1,
        ),
    );
    commit(&fx, "spec");
    fx.check("F-0001");
    let evidence = fx.evidence("F-0001");
    fx.receipt("F-0001", "reconciliation", "completed", Some(&evidence));
    qualify(&fx, &additions(declared), "passed");
    candidate::prepare(
        &fx.project(),
        &fx.subject("F-0001"),
        &additions(declared),
        "ordinary",
        None,
    )
    .unwrap();
    fx.receipt("F-0001", "acceptance", "accepted", None);
    assert!(valid(&fx), "accepted snapshot is current");
    fx
}

fn accepted(declared: bool) -> Fixture {
    accepted_under("DBA-39", declared)
}

/// The supported route: stale verifications, the pre-candidate qualification with the accepted
/// declared additions, then the revalidation candidate.
fn revalidation_candidate(fx: &Fixture, declared: bool) -> String {
    run_checks_revalidation(fx);
    qualify(fx, &additions(declared), "passed");
    candidate::prepare(
        &fx.project(),
        &fx.subject("F-0001"),
        &[],
        "post_acceptance_revalidation",
        Some("HEAD"),
    )
    .unwrap()
    .0
}

fn review(fx: &Fixture, bundle: &str, outcome: &str) {
    fx.write(
        &format!(".codeos/05-review/reviews/codex/2026-12-06T{:06}Z-F-0001-stage-8-test.md", rand_suffix()),
        &format!("---\nreview_id: test\nreviewed:\n  source: codex\n  feature: F-0001\n  stage: 8\n  review_commit: abc\n  reviewed_packet_sha256: packet\n  effective_concern: NO OBJECTION\n  candidate_bundle: {bundle}\n  candidate_outcome: {outcome}\n---\n"),
    );
}

/// Review files are ordered by name; each later review must sort after the earlier ones.
fn rand_suffix() -> u32 {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst)
}

fn charter_change(fx: &Fixture, to: &str) {
    later();
    let text = fs::read_to_string(fx.root.join(CHARTER)).unwrap();
    let line = text
        .lines()
        .find(|l| l.starts_with("| C-1 |"))
        .unwrap()
        .to_string();
    edit(fx, CHARTER, &line, &format!("| C-1 | {to} |"));
    commit(fx, "Charter C-1 change");
}

/// A Charter change reaching the accepted bundle through a declared dependency addition is a
/// revalidation trigger; validity returns only with a PASSED review of the revalidation candidate.
#[test]
fn a_declared_charter_change_is_revalidated_and_restored_only_by_a_passed_review() {
    let fx = accepted(true);
    charter_change(&fx, "Governance uses DBA-40");
    assert_eq!(reason(&fx), Some("REVALIDATION_REQUIRED"));
    assert!(!matches!(
        revalidation::next_step(&fx.project(), &fx.subject("F-0001")),
        revalidation::RevalidationStep::Ineligible(_)
    ));
    let plan = checker::whole_path_plan(&fx.project(), &fx.subject("F-0001")).unwrap();
    assert!(
        plan.iter()
            .any(|s| s.kind == "review" && s.command.contains("--revalidation")),
        "{plan:?}"
    );
    assert!(
        plan.iter().all(|s| s.kind != "decision"),
        "no new F9: {plan:?}"
    );

    let bundle = revalidation_candidate(&fx, true);
    let stored = candidate::CandidateStore::at(&fx.root.join(".codeos"))
        .read(&bundle)
        .unwrap();
    assert!(stored.dependency_additions.contains(&CHARTER.to_string()));
    assert!(!valid(&fx), "missing review");
    review(&fx, &bundle, "BLOCKED");
    assert!(!valid(&fx), "a blocked review never restores");
    review(&fx, &bundle, "PASSED");
    assert!(valid(&fx));
}

/// A change after candidate preparation makes the candidate, and any review of it, unable to
/// restore validity.
#[test]
fn a_change_after_candidate_preparation_invalidates_the_candidate_and_its_review() {
    let fx = accepted(true);
    charter_change(&fx, "Governance uses DBA-40");
    let bundle = revalidation_candidate(&fx, true);
    charter_change(&fx, "Governance uses DBA-41");
    assert!(!candidate::current_for_review(&fx.project(), &bundle).unwrap());
    review(&fx, &bundle, "PASSED");
    assert!(!valid(&fx));
    assert_eq!(reason(&fx), Some("REVALIDATION_REQUIRED"));
}

/// A second change after a restored revalidation needs its own candidate and review.
#[test]
fn successive_revalidations_each_need_their_own_candidate_and_review() {
    let fx = accepted(true);
    charter_change(&fx, "Governance uses DBA-40");
    let first = revalidation_candidate(&fx, true);
    review(&fx, &first, "PASSED");
    assert!(valid(&fx));

    charter_change(&fx, "Governance uses DBA-41");
    assert_eq!(reason(&fx), Some("REVALIDATION_REQUIRED"));
    let second = revalidation_candidate(&fx, true);
    assert_ne!(first, second);
    assert!(
        !valid(&fx),
        "the first review does not cover the second change"
    );
    review(&fx, &second, "PASSED");
    assert!(valid(&fx));
}

/// A Charter change and an implementation change in one commit form one revalidation.
#[test]
fn a_combined_charter_and_implementation_change_is_one_revalidation() {
    let fx = accepted(true);
    later();
    let text = fs::read_to_string(fx.root.join(CHARTER)).unwrap();
    let line = text
        .lines()
        .find(|l| l.starts_with("| C-1 |"))
        .unwrap()
        .to_string();
    edit(&fx, CHARTER, &line, "| C-1 | Governance uses DBA-40 |");
    fx.write("backend/Cargo.lock", "# rustls 0.23.46\n");
    commit(&fx, "combined change");
    assert_eq!(reason(&fx), Some("REVALIDATION_REQUIRED"));
    let bundle = revalidation_candidate(&fx, true);
    review(&fx, &bundle, "PASSED");
    assert!(valid(&fx));
}

/// Doctrine v11: a changed, removed or newly clause-split owned obligation is a changed approved
/// meaning. It precedes the stale evidence the same change causes, and revalidation refuses it.
#[test]
fn a_changed_owned_obligation_requires_renewed_acceptance_not_revalidation() {
    for (declared, from, to) in [
        (
            false,
            "| R-1 | The driver sees one route |",
            "| R-1 | The driver sees two routes |",
        ),
        (
            true,
            "| R-1 | The driver sees one route |",
            "| R-1 | The driver sees two routes |",
        ),
        (false, "| R-1 | The driver sees one route |\n", ""),
        (
            false,
            "| R-1 | The driver sees one route |\n",
            "| R-1 | The driver sees one route |\n| R-1.1 | The route is current |\n",
        ),
    ] {
        let fx = accepted(declared);
        later();
        edit(&fx, CHARTER, from, to);
        commit(&fx, "owned obligation change");
        assert_eq!(reason(&fx), Some("SEMANTIC_CHANGE_REQUIRED"), "{to:?}");
        let refusal = revalidation::preflight(&fx.project(), "F-0001", "HEAD")
            .unwrap_err()
            .to_string();
        assert!(refusal.contains("obligation:R-1"), "{refusal}");
        let (text, action) = route(&fx);
        assert_eq!(action, ActionType::ReviseSpecification, "{text}");
        assert!(
            text.contains("revise or confirm the specification"),
            "{text}"
        );
        if declared {
            assert!(checker::run_revalidation_checks(
                &fx.project(),
                &fx.subject("F-0001"),
                "HEAD",
                None,
            )
            .is_err());
            qualify(&fx, &additions(true), "passed");
            assert!(candidate::prepare(
                &fx.project(),
                &fx.subject("F-0001"),
                &[],
                "post_acceptance_revalidation",
                Some("HEAD"),
            )
            .is_err());
        }
    }
}

/// Feature Workflow v16 as issued: a contribution establishes no state, so a contributed
/// obligation's change alone leaves the acceptance current (WO-02 is where that changes).
#[test]
fn a_contributed_obligation_change_alone_keeps_the_acceptance_under_issued_v17() {
    let fx = accepted(false);
    later();
    edit(
        &fx,
        CHARTER,
        "| R-2 | The route can be exported |",
        "| R-2 | The route can be printed |",
    );
    commit(&fx, "contributed obligation change");
    assert!(valid(&fx));
}

/// An unapproved Charter and a malformed Charter never let revalidation restore validity.
#[test]
fn unapproved_or_malformed_inputs_block_restoration() {
    let fx = accepted(true);
    later();
    edit(
        &fx,
        CHARTER,
        "approval:\n  by: Human\n  at: 2026-10-16\n",
        "approval: null\n",
    );
    commit(&fx, "Charter approval withdrawn for a draft");
    assert_eq!(reason(&fx), Some("REVALIDATION_REQUIRED"));
    let refusal = revalidation::preflight(&fx.project(), "F-0001", "HEAD").unwrap_err();
    assert!(
        refusal.to_string().contains("no recorded approval"),
        "{refusal}"
    );
    assert!(matches!(
        revalidation::next_step(&fx.project(), &fx.subject("F-0001")),
        revalidation::RevalidationStep::Ineligible(_)
    ));

    let fx = accepted(false);
    later();
    edit(
        &fx,
        CHARTER,
        "| R-2 | The route can be exported |\n",
        "| R-2 | The route can be exported |\n| R-2 | Duplicated |\n",
    );
    commit(&fx, "malformed Charter");
    assert_eq!(reason(&fx), Some("SEMANTIC_CHANGE_REQUIRED"));
    let refusal = revalidation::preflight(&fx.project(), "F-0001", "HEAD")
        .unwrap_err()
        .to_string();
    assert!(refusal.contains("correct the malformed input"), "{refusal}");
    let (text, action) = route(&fx);
    assert_eq!(action, ActionType::AuthorArtifact, "{text}");
    assert!(text.contains("more than once"), "{text}");
}

/// An acceptance whose obligation meanings were never recorded (accepted before v16) cannot be
/// shown unaffected, so it is not restored by revalidation after adopting DBA-39.
#[test]
fn missing_acceptance_time_meanings_block_restoration() {
    let fx = accepted_under("DBA-37", false);
    later();
    edit(
        &fx,
        ".codeos/00-project/codeos.yaml",
        "dba_configuration: DBA-37",
        "dba_configuration: DBA-39",
    );
    commit(&fx, "adopt DBA-39");
    assert_eq!(reason(&fx), Some("SEMANTIC_CHANGE_REQUIRED"));
    let assessment = revalidation::acceptance_assessment(&fx.project(), "F-0001").unwrap();
    assert!(
        assessment
            .comparisons
            .iter()
            .any(|c| c.surface == revalidation::UNRECORDED_MEANINGS && c.changed()),
        "{:?}",
        assessment.comparisons
    );
    let (text, action) = route(&fx);
    assert_eq!(action, ActionType::PrepareCandidate, "{text}");
    assert!(text.contains("renew acceptance"), "{text}");
}

/// A qualification check counts for an obligation only under the configuration it consumed; a
/// failed qualification never lets a revalidation candidate be prepared.
#[test]
fn qualification_evidence_follows_the_consumed_configuration() {
    let fx = accepted(true);
    let c1 = |fx: &Fixture| {
        obligations::report(&fx.project())
            .unwrap()
            .obligations
            .into_iter()
            .find(|row| row.id == "C-1")
            .unwrap()
    };
    assert_eq!(c1(&fx).state, obligations::State::Verified);
    let yaml = fs::read_to_string(fx.root.join(".codeos/00-project/codeos.yaml")).unwrap();
    fx.write(
        ".codeos/00-project/codeos.yaml",
        &format!("{yaml}# configuration changed\n"),
    );
    let row = c1(&fx);
    assert_ne!(row.state, obligations::State::Verified);
    assert!(
        row.notes.iter().any(|n| n.contains("qualify-project")),
        "{row:?}"
    );
    commit(&fx, "configuration change");

    charter_change(&fx, "Governance uses DBA-40");
    run_checks_revalidation(&fx);
    qualify(&fx, &additions(true), "failed");
    assert!(candidate::prepare(
        &fx.project(),
        &fx.subject("F-0001"),
        &[],
        "post_acceptance_revalidation",
        Some("HEAD"),
    )
    .is_err());
}
