use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use codeos_workflow::candidate;
use codeos_workflow::checker::{self, Subject};
use codeos_workflow::contract::Workflow;
use codeos_workflow::event_evidence::{self, VerifyEventArgs};
use codeos_workflow::observations::{ClosureEvidence, ObservationStore};
use codeos_workflow::project::Project;
use codeos_workflow::receipts::{Receipt, ReceiptStore, RECEIPT_CHECKPOINTS};
use codeos_workflow::revalidation;
use codeos_workflow::verification::{VerificationRecord, VerificationStore};
use codeos_workflow::{monitor, report, EXIT_BLOCKED, EXIT_ERROR, EXIT_SUCCESS, EXIT_USAGE};
use std::path::PathBuf;
use std::process;

mod release_identity;

#[derive(Parser)]
#[command(name = "codeos-workflow", version)]
#[command(about = "Mechanical checkpoint governance for the three DBA workflows")]
struct Cli {
    /// Project directory to resolve from (default: current directory).
    #[arg(long, global = true, value_name = "DIR")]
    project: Option<PathBuf>,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Record one immutable post-acceptance observation and issue its OBS identity.
    Observe(ObserveArgs),
    /// Route one Observation v2 identity to an explicit target.
    RouteObservation(RouteObservationArgs),
    /// Close one routed Observation v2 identity with validated evidence.
    CloseObservation(CloseObservationArgs),
    /// Run the project-owned qualification protocol without adding a lifecycle checkpoint.
    QualifyProject(QualifyProjectArgs),
    /// Report every checkpoint's state for a subject. Read-only; never executes a test.
    Status(StatusArgs),
    /// Report the first blocked or waiting checkpoint and its next action. Read-only.
    Next(Target),
    /// Execute the pending mechanical verifications for a subject and persist a record per pass,
    /// then report state. The only command that runs a verification.
    Check(CheckArgs),
    /// Append a decision receipt for one of the seven receipt-bearing checkpoints.
    Decide(DecideArgs),
    /// Show the primary journey, accepted/candidate frontiers, and first broken transition.
    Journey(JourneyArgs),
    /// Execute one verification command and canonically record its exact appended runtime events.
    VerifyEvents(VerifyEventsCli),
    /// Build the bounded packet for post-acceptance dependency revalidation.
    RevalidationPlan(RevalidationPlanArgs),
    /// Record one independent post-acceptance revalidation assessment.
    RevalidationRecord(RevalidationRecordArgs),
    /// Materialize the immutable, content-addressed candidate used by F7 through F9.
    PrepareCandidate(PrepareCandidateArgs),
    /// Report deterministic feature impact for an architecture proposal. Read-only.
    ArchitectureImpact(ArchitectureImpactArgs),
    /// Report cheap, provable defects of a feature before spec approval or F4: its Specification
    /// Package, claims and journey contribution, and the state of its project qualification.
    /// Read-only; runs nothing and records nothing.
    Preflight(PreflightArgs),
    /// Print the whole remaining path of one or more features: every checkpoint still to pass, its
    /// verifications (reuse or rerun), production runs, reviews and human gates with the claims
    /// they judge, and which consents can be given now. Read-only; it executes nothing.
    Plan(PlanArgs),
    /// Feature Workflow v13: list the human questions the named features wait on, or seal one
    /// Human Validation Session over exactly the outcomes stated.
    Session(SessionArgs),
    /// Feature Workflow v16: report each Charter obligation's owner, mandatory checks and state
    /// (UNASSESSED, ALLOCATED, SPECIFIED, VERIFIED), derived from the Charter, Contracts and
    /// records. Read-only; exits non-zero when there are allocation findings.
    Obligations(ObligationsArgs),
}

#[derive(clap::Args)]
struct ObligationsArgs {
    /// Emit the report as JSON.
    #[arg(long)]
    json: bool,
}

#[derive(clap::Args)]
struct SessionArgs {
    /// A feature whose waiting F4/F8 question to list. May be repeated.
    #[arg(long = "subject")]
    subjects: Vec<String>,
    /// FEATURE:CHECKPOINT:RESULT, e.g. F-0001:early_preview:direction_confirmed. May be repeated.
    #[arg(long = "outcome")]
    outcomes: Vec<String>,
    /// CLAIM=met|not-met for an observation:human claim of an outcome's feature. May be repeated.
    #[arg(long = "claim")]
    claims: Vec<String>,
    #[arg(long)]
    rationale: Option<String>,
}

#[derive(clap::Args)]
struct ObserveArgs {
    /// Observation text, or @path to read it from a file.
    #[arg(long)]
    statement: String,
    /// Source or evidence reference. May be repeated.
    #[arg(long = "source")]
    sources: Vec<String>,
}

#[derive(clap::Args)]
struct RouteObservationArgs {
    #[arg(long)]
    observation: String,
    #[arg(long)]
    route: String,
    #[arg(long)]
    target_type: Option<String>,
    #[arg(long)]
    target_id: Option<String>,
}

#[derive(clap::Args)]
struct CloseObservationArgs {
    #[arg(long)]
    observation: String,
    /// Evidence in KIND=REFERENCE form. May be repeated.
    #[arg(long = "evidence")]
    evidence: Vec<String>,
    #[arg(long)]
    rationale: Option<String>,
}

#[derive(clap::Args)]
struct PlanArgs {
    /// A feature id. May be repeated.
    #[arg(long = "subject", required = true)]
    subjects: Vec<String>,
    /// Print JSON instead of text.
    #[arg(long)]
    json: bool,
}

#[derive(clap::Args)]
struct PreflightArgs {
    /// The feature id.
    #[arg(long)]
    subject: String,
}

#[derive(clap::Args)]
struct QualifyProjectArgs {
    #[arg(long, value_parser = ["acceptance", "deployment"])]
    mode: String,
    /// Feature whose current evidence identity the pre-candidate qualification is bound to.
    #[arg(long)]
    subject: Option<String>,
    /// A dependency addition the candidate will declare with the same --include. May be repeated.
    #[arg(long = "include", value_name = "PROJECT_RELATIVE_PATH")]
    include: Vec<String>,
}

#[derive(clap::Args)]
struct ArchitectureImpactArgs {
    /// Accepted Git tree used as the comparison baseline.
    #[arg(long)]
    base: String,
    /// Proposed Git tree, or WORKTREE for the current filesystem.
    #[arg(long, default_value = "WORKTREE")]
    proposed: String,
}

#[derive(clap::Args)]
struct PrepareCandidateArgs {
    #[arg(long)]
    subject: String,
    /// Add a dynamic dependency that cannot be derived mechanically. May be repeated.
    #[arg(long = "include", value_name = "PROJECT_RELATIVE_PATH")]
    include: Vec<String>,
    /// Build a post-acceptance revalidation candidate rather than an ordinary F7 candidate.
    #[arg(long)]
    revalidation: bool,
    /// Latest commit changing the accepted surface; required with --revalidation.
    #[arg(long, requires = "revalidation")]
    trigger: Option<String>,
}

#[derive(clap::Args)]
struct RevalidationPlanArgs {
    #[arg(long)]
    subject: String,
    /// The latest commit changing the accepted surface; later commits must leave it unchanged.
    #[arg(long)]
    trigger: String,
    #[arg(long)]
    output: PathBuf,
}

#[derive(clap::Args)]
struct RevalidationRecordArgs {
    #[arg(long)]
    subject: String,
    #[arg(long)]
    trigger: String,
    /// Independent JSON assessment containing only `decision` and `summary`.
    #[arg(long)]
    assessment: PathBuf,
}

#[derive(clap::Args)]
struct StatusArgs {
    /// bootstrap | feature | operation; omit together with --subject for a project-wide summary.
    #[arg(long, requires = "subject", conflicts_with = "json")]
    workflow: Option<String>,
    /// The workflow subject; omit together with --workflow for a project-wide summary.
    #[arg(long, requires = "workflow", conflicts_with = "json")]
    subject: Option<String>,
    /// Emit the project-wide status projection as JSON.
    #[arg(long)]
    json: bool,
    /// Show read-only Platform Assurance detail for the project.
    #[arg(
        long,
        conflicts_with_all = ["workflow", "subject", "history", "json", "since"]
    )]
    platform: bool,
    /// Show process history: counts and elapsed durations derived from existing records.
    #[arg(long, conflicts_with = "workflow")]
    history: bool,
    /// History window start, inclusive from 00:00:00 UTC (YYYY-MM-DD), or `all`. Default: the
    /// last 30 days.
    #[arg(long, requires = "history")]
    since: Option<String>,
}

#[derive(clap::Args)]
struct VerifyEventsCli {
    #[arg(long)]
    subject: String,
    #[arg(long, value_name = "PROJECT_RELATIVE_JSONL")]
    event_log: String,
    #[arg(long, value_name = "PROJECT_RELATIVE_JQ")]
    validator: String,
    /// Verification command and arguments, following `--`.
    #[arg(last = true, required = true)]
    command: Vec<String>,
}

#[derive(clap::Args)]
struct JourneyArgs {
    /// Restrict candidate reporting to one feature; accepted reachability is always shown.
    #[arg(long)]
    subject: Option<String>,
}

#[derive(clap::Args)]
struct Target {
    /// bootstrap | feature | operation
    #[arg(long)]
    workflow: String,
    /// The subject: a feature id for `feature`, an observation slug for `operation`, `solution` for `bootstrap`.
    #[arg(long)]
    subject: String,
}

#[derive(clap::Args)]
struct CheckArgs {
    #[arg(long)]
    workflow: String,
    /// Feature Workflow v13: repeat to check several features; a production check then observes
    /// their claims in one shared run.
    #[arg(long, required = true)]
    subject: Vec<String>,
    /// Execute only stale post-acceptance verification without reopening F1-F9.
    #[arg(long)]
    revalidation: bool,
    /// Latest commit changing the accepted surface; required with --revalidation.
    #[arg(long, requires = "revalidation")]
    trigger: Option<String>,
    /// Print the plan `check --revalidation` would execute, as JSON, and execute nothing.
    #[arg(long, requires = "revalidation")]
    plan: bool,
    /// Feature Workflow v13: the execution environment this run serves (default deterministic).
    /// Only verifications it authorizes are started; Codeos never changes the provider mode.
    #[arg(long, value_parser = ["deterministic", "production"])]
    environment: Option<String>,
}

#[derive(clap::Args)]
struct DecideArgs {
    #[arg(long)]
    workflow: String,
    #[arg(long)]
    subject: String,
    /// One of: initial_product_preview, early_preview, reconciliation, final_ux_validation, acceptance, operation_route, no_action_closure, retirement, semantic_equivalence
    #[arg(long)]
    checkpoint: String,
    /// The recorded outcome (e.g. direction_confirmed, completed, accepted, new_feature, no_action).
    #[arg(long)]
    result: String,
    /// Required for no_action_closure / a no_action result / retirement.
    #[arg(long)]
    rationale: Option<String>,
    /// The observation statement (or @path to a file). Required for operation_route / no_action_closure;
    /// its hash becomes the receipt's `observation` binding and the text is stored in the receipt.
    #[arg(long)]
    observation: Option<String>,
    /// Extra bindings as name=hash, repeatable.
    #[arg(long = "bind", value_name = "NAME=HASH")]
    bind: Vec<String>,
    /// Content identity of the production-source evidence explicitly selected by F6.
    #[arg(long, value_name = "SHA256")]
    production_evidence: Option<String>,
    /// semantic_equivalence: the artifact (intent, contract or event_schema).
    #[arg(long)]
    artifact: Option<String>,
    /// semantic_equivalence: the artifact's previous meaning identity, which a receipt binds.
    #[arg(long = "from", value_name = "SHA256")]
    from_identity: Option<String>,
}

fn main() {
    if let Err(error) = release_identity::verify_release_binary("codeos-workflow") {
        eprintln!("error: {error:#}");
        process::exit(EXIT_ERROR);
    }
    let cli = Cli::parse();
    let start = cli.project.clone().unwrap_or_else(|| PathBuf::from("."));
    let code = match run(&cli, &start) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e:#}");
            EXIT_ERROR
        }
    };
    codeos_workflow::instrument::write_if_requested();
    process::exit(code);
}

fn run(cli: &Cli, start: &std::path::Path) -> Result<i32> {
    match &cli.command {
        Cmd::Observe(args) => {
            let project = Project::discover(start)?;
            anyhow::ensure!(
                project.operation_workflow_version()? >= 2,
                "Observation identities require Operation workflow v2"
            );
            let statement = if let Some(path) = args.statement.strip_prefix('@') {
                std::fs::read_to_string(path)?
            } else {
                args.statement.clone()
            };
            let item = ObservationStore::at(&project.codeos_dir())
                .observe(statement, args.sources.clone())?;
            println!("{}", item.id);
            Ok(EXIT_SUCCESS)
        }
        Cmd::RouteObservation(args) => {
            let project = Project::discover(start)?;
            anyhow::ensure!(
                project.operation_workflow_version()? >= 2,
                "Observation routing requires Operation workflow v2"
            );
            let item = ObservationStore::at(&project.codeos_dir()).route_observation(
                &project,
                &args.observation,
                &args.route,
                args.target_type.clone(),
                args.target_id.clone(),
            )?;
            println!(
                "routed {} -> {} {}",
                item.observation,
                item.route,
                item.target_id.as_deref().unwrap_or("")
            );
            Ok(EXIT_SUCCESS)
        }
        Cmd::CloseObservation(args) => {
            let project = Project::discover(start)?;
            anyhow::ensure!(
                project.operation_workflow_version()? >= 2,
                "Observation closure requires Operation workflow v2"
            );
            let evidence = args
                .evidence
                .iter()
                .map(|item| {
                    let (kind, reference) = item
                        .split_once('=')
                        .context("--evidence expects KIND=REFERENCE")?;
                    anyhow::ensure!(
                        !kind.is_empty() && !reference.is_empty(),
                        "--evidence expects non-empty KIND=REFERENCE"
                    );
                    Ok(ClosureEvidence {
                        kind: kind.into(),
                        reference: reference.into(),
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            let item = ObservationStore::at(&project.codeos_dir()).close(
                &project,
                &args.observation,
                evidence,
                args.rationale.clone(),
            )?;
            println!("closed {} ({})", item.observation, item.route);
            Ok(EXIT_SUCCESS)
        }
        Cmd::Plan(args) => {
            let project = Project::discover(start)?;
            let mut all = Vec::new();
            for id in &args.subjects {
                let subject = Subject::resolve(&project, Workflow::Feature, id)?;
                all.push((id.clone(), checker::whole_path_plan(&project, &subject)?));
            }
            if args.json {
                let value: serde_json::Map<_, _> = all
                    .iter()
                    .map(|(id, steps)| (id.clone(), serde_json::to_value(steps).unwrap()))
                    .collect();
                println!("{}", serde_json::to_string_pretty(&value)?);
                return Ok(EXIT_SUCCESS);
            }
            for (id, steps) in &all {
                println!("{id}");
                if steps.is_empty() {
                    println!("  nothing remains");
                }
                for s in steps {
                    let mut line = format!(
                        "  {} {:8} {:13} {:9} {}",
                        s.checkpoint, s.state, s.kind, s.action, s.item
                    );
                    if !s.claims.is_empty() {
                        line.push_str(&format!("  claims: {}", s.claims.join(", ")));
                    }
                    if let Some(calls) = &s.last_provider_calls {
                        line.push_str(&format!("  last run calls: {calls}"));
                    }
                    println!("{line}");
                }
            }
            let gates = |when: &str| -> Vec<String> {
                all.iter()
                    .flat_map(|(id, steps)| {
                        steps
                            .iter()
                            .filter(move |s| s.kind == "decision" && s.consent == when)
                            .map(move |s| format!("{id} {} ({})", s.checkpoint, s.item))
                    })
                    .collect()
            };
            println!(
                "\nConsents the human can give now: {}",
                gates("now").join("; ")
            );
            println!("Later decisions: {}", gates("later").join("; "));
            let production: Vec<String> = all
                .iter()
                .flat_map(|(id, steps)| {
                    steps
                        .iter()
                        .filter(|s| s.kind == "production" && s.action == "rerun")
                        .map(move |_| id.clone())
                })
                .collect();
            println!(
                "Production runs needed: {}",
                if production.is_empty() {
                    "none".into()
                } else {
                    production.join(", ")
                }
            );
            Ok(EXIT_SUCCESS)
        }
        Cmd::Obligations(args) => {
            let project = Project::discover(start)?;
            let report = codeos_workflow::obligations::report(&project)?;
            if args.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                for row in &report.obligations {
                    let state = serde_json::to_value(row.state)?;
                    let mut line = format!("{} {}", state.as_str().unwrap_or("?"), row.id);
                    if let Some(owner) = &row.owner {
                        line.push_str(&format!(" owner={owner}"));
                    }
                    if !row.checks.is_empty() {
                        line.push_str(&format!(" checks=[{}]", row.checks.join(", ")));
                    }
                    if !row.contributors.is_empty() {
                        line.push_str(&format!(" contributors=[{}]", row.contributors.join(", ")));
                    }
                    if !row.notes.is_empty() {
                        line.push_str(&format!(" — {}", row.notes.join("; ")));
                    }
                    println!("{line}");
                }
                for finding in &report.findings {
                    println!("FINDING {finding}");
                }
            }
            Ok(if report.findings.is_empty() {
                EXIT_SUCCESS
            } else {
                EXIT_BLOCKED
            })
        }
        Cmd::Preflight(args) => {
            let project = Project::discover(start)?;
            let findings = codeos_workflow::preflight::run(&project, &args.subject);
            for f in &findings {
                let status = match &f.status {
                    codeos_workflow::preflight::Status::Pass => "PASS".to_string(),
                    codeos_workflow::preflight::Status::Blocked(reason) => {
                        format!("BLOCKED({reason})")
                    }
                    codeos_workflow::preflight::Status::NotApplicable(reason) => {
                        format!("NOT_APPLICABLE({reason})")
                    }
                };
                println!("{status} {}: {}", f.check, f.detail);
            }
            Ok(if !findings.iter().any(|f| f.blocked()) {
                EXIT_SUCCESS
            } else {
                EXIT_BLOCKED
            })
        }
        Cmd::QualifyProject(args) => {
            let project = Project::discover(start)?;
            anyhow::ensure!(
                args.include.is_empty() || args.mode == "acceptance",
                "--include applies only to acceptance qualification"
            );
            let additions = candidate::validate_additions(&project, &args.include)?;
            anyhow::ensure!(
                project.feature_workflow_version()? >= 9,
                "project qualification requires Feature workflow v9"
            );
            // Feature Workflow v13: an acceptance qualification is a shared verification.
            let shared = match (args.mode.as_str(), args.subject.as_deref()) {
                ("acceptance", Some(id)) if project.feature_workflow_version()? >= 13 => {
                    Some(Subject::resolve(&project, Workflow::Feature, id)?)
                }
                _ => None,
            };
            let outcome = match &shared {
                Some(subject) => checker::run_shared(
                    &project,
                    subject,
                    "project_qualification",
                    Some(codeos_workflow::execution::Environment::Deterministic),
                    &additions,
                )?,
                None => codeos_workflow::qualification::run(&project, &args.mode),
            };
            if args.mode == "acceptance" {
                let id = args
                    .subject
                    .as_deref()
                    .context("acceptance qualification requires --subject for candidate binding")?;
                let subject = Subject::resolve(&project, Workflow::Feature, id)?;
                let bindings =
                    checker::qualification_bindings(&project, &subject, "candidate", &additions)?;
                VerificationStore::at(&project.codeos_dir()).append(&VerificationRecord {
                    workflow: "feature".into(),
                    subject: subject.id.clone(),
                    checkpoint: "candidate".into(),
                    verification: "project_qualification".into(),
                    result: if outcome.ok { "passed" } else { "failed" }.into(),
                    bindings,
                    command: outcome.command.clone(),
                    timestamp: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
                    details: codeos_workflow::obligations::stamp(
                        &project,
                        &subject.id,
                        "project_qualification",
                        outcome.details.clone(),
                    )?,
                })?;
            }
            println!("{}", outcome.summary);
            if let Some(details) = outcome.details {
                println!("{}", serde_json::to_string_pretty(&details)?);
            }
            Ok(if outcome.ok {
                EXIT_SUCCESS
            } else {
                EXIT_BLOCKED
            })
        }
        Cmd::Session(args) => {
            let project = Project::discover(start)?;
            if args.outcomes.is_empty() {
                anyhow::ensure!(
                    args.claims.is_empty() && args.rationale.is_none(),
                    "--claim and --rationale need --outcome"
                );
                let mut questions = Vec::new();
                for id in &args.subjects {
                    let subject = Subject::resolve(&project, Workflow::Feature, id)?;
                    questions.extend(codeos_workflow::session::question(&project, &subject)?);
                }
                println!("{}", serde_json::to_string_pretty(&questions)?);
                return Ok(EXIT_SUCCESS);
            }
            anyhow::ensure!(
                args.subjects.is_empty(),
                "--outcome names its feature; --subject only lists questions"
            );
            let mut outcomes = Vec::new();
            for text in &args.outcomes {
                let parts: Vec<&str> = text.splitn(3, ':').collect();
                let [feature, checkpoint, result] = parts[..] else {
                    anyhow::bail!("--outcome expects FEATURE:CHECKPOINT:RESULT, got '{text}'");
                };
                outcomes.push(codeos_workflow::session::Outcome {
                    feature: feature.into(),
                    checkpoint: checkpoint.into(),
                    result: result.into(),
                    claims: Default::default(),
                });
            }
            for text in &args.claims {
                let Some((claim, value)) = text.split_once('=') else {
                    anyhow::bail!("--claim expects CLAIM=met|not-met, got '{text}'");
                };
                let owner = claim.split('/').next().unwrap_or_default();
                let outcome = outcomes
                    .iter_mut()
                    .find(|o| o.feature == owner)
                    .with_context(|| format!("claim {claim} belongs to no stated outcome"))?;
                anyhow::ensure!(
                    outcome.claims.insert(claim.into(), value.into()).is_none(),
                    "claim {claim} is stated twice"
                );
            }
            let id = codeos_workflow::session::record(
                &project,
                outcomes,
                args.rationale.as_deref().unwrap_or_default(),
            )?;
            println!("Human Validation Session {id} sealed");
            Ok(EXIT_SUCCESS)
        }
        Cmd::ArchitectureImpact(args) => {
            let project = Project::discover(start)?;
            let impact =
                codeos_workflow::architecture::impact(&project, &args.base, &args.proposed)?;
            println!("{}", serde_json::to_string_pretty(&impact)?);
            Ok(EXIT_SUCCESS)
        }
        Cmd::PrepareCandidate(args) => {
            let project = Project::discover(start)?;
            let subject = Subject::resolve(&project, Workflow::Feature, &args.subject)?;
            let kind = if args.revalidation {
                "post_acceptance_revalidation"
            } else {
                "ordinary"
            };
            let (id, _) = candidate::prepare(
                &project,
                &subject,
                &args.include,
                kind,
                args.trigger.as_deref(),
            )?;
            println!("candidate bundle: {id}");
            Ok(EXIT_SUCCESS)
        }
        Cmd::RevalidationPlan(args) => {
            let project = Project::discover(start)?;
            anyhow::ensure!(
                project.feature_workflow_version()? < 8,
                "legacy revalidation packets are read-only under DBA-24; use check --revalidation and prepare-candidate --revalidation"
            );
            let case = revalidation::build_case(&project, &args.subject, &args.trigger)?;
            let packet = revalidation::packet(&project, &case)?;
            if let Some(parent) = args.output.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&args.output, packet)?;
            println!(
                "POST_ACCEPTANCE_REVALIDATION packet: {}",
                args.output.display()
            );
            Ok(EXIT_SUCCESS)
        }
        Cmd::RevalidationRecord(args) => {
            let project = Project::discover(start)?;
            anyhow::ensure!(
                project.feature_workflow_version()? < 8,
                "legacy revalidation records are read-only under DBA-24; assess the immutable revalidation Candidate Bundle"
            );
            let case = revalidation::build_case(&project, &args.subject, &args.trigger)?;
            let record = revalidation::record(&project, case, &args.assessment)?;
            println!(
                "recorded {} / {} = {} -> {}",
                record.operation,
                record.subject,
                record.decision,
                revalidation::RevalidationStore::at(&project.codeos_dir())
                    .path()
                    .display()
            );
            Ok(if record.decision == "REVALIDATED" {
                EXIT_SUCCESS
            } else {
                EXIT_BLOCKED
            })
        }
        Cmd::VerifyEvents(args) => {
            let project = Project::discover(start)?;
            let subject = Subject::resolve(&project, Workflow::Feature, &args.subject)?;
            let record = event_evidence::verify(
                &project,
                VerifyEventArgs {
                    subject: &subject,
                    event_log: &args.event_log,
                    validator: &args.validator,
                    command: &args.command,
                },
            )?;
            let details = record
                .details
                .as_ref()
                .expect("event evidence always has details");
            println!(
                "runtime-event evidence recorded: {} events, sha256 {}, semantic {}",
                details["event_count"],
                details["event_set_sha256"].as_str().unwrap_or_default(),
                details["semantic_sha256"].as_str().unwrap_or_default()
            );
            Ok(EXIT_SUCCESS)
        }
        Cmd::Journey(args) => {
            let project = Project::discover(start)?;
            let text = project
                .consistent(|| checker::render_journey(&project, args.subject.as_deref()))?;
            println!("{text}");
            Ok(EXIT_SUCCESS)
        }
        Cmd::Status(args) => {
            let project = Project::discover(start)?;
            if let (Some(workflow), Some(subject_id)) =
                (args.workflow.as_deref(), args.subject.as_deref())
            {
                let Some(workflow) = Workflow::parse(workflow) else {
                    eprintln!("workflow must be bootstrap | feature | operation");
                    return Ok(EXIT_USAGE);
                };
                let (text, code) = project.consistent(|| {
                    if workflow == Workflow::Feature && project.workflow_governance_version()? >= 3
                    {
                        let status = monitor::ProjectStatus::derive(&project)?;
                        let feature = status
                            .features
                            .iter()
                            .find(|feature| feature.id == subject_id)
                            .with_context(|| format!("unknown feature {subject_id}"))?;
                        return Ok((
                            monitor::render_targeted_feature(feature),
                            if feature.workflow.status == monitor::DisplayStatus::Complete {
                                EXIT_SUCCESS
                            } else {
                                EXIT_BLOCKED
                            },
                        ));
                    }
                    let subject = Subject::resolve(&project, workflow, subject_id)?;
                    let reports = checker::evaluate(&project, &subject)?;
                    Ok((
                        report::render_status(workflow.slug(), subject_id, &reports),
                        report::overall_exit(&reports),
                    ))
                })?;
                println!("{text}");
                Ok(code)
            } else {
                let (text, code) = project.consistent(|| {
                    let mut status = monitor::ProjectStatus::derive(&project)?;
                    if args.history {
                        let start = codeos_workflow::history::window_start(
                            args.since.as_deref(),
                            chrono::Utc::now().date_naive(),
                        )?;
                        status.history = Some(codeos_workflow::history::derive(&project, start)?);
                    }
                    let text = if args.json {
                        serde_json::to_string_pretty(&status)?
                    } else if args.platform {
                        codeos_workflow::platform_assurance::render(&status.platform_assurance)
                    } else if let Some(history) = &status.history {
                        codeos_workflow::history::render(history)
                    } else {
                        monitor::render(&status)
                    };
                    Ok((
                        text,
                        if status.is_blocked() {
                            EXIT_BLOCKED
                        } else {
                            EXIT_SUCCESS
                        },
                    ))
                })?;
                println!("{text}");
                Ok(code)
            }
        }
        Cmd::Next(t) => {
            let Some(workflow) = Workflow::parse(&t.workflow) else {
                eprintln!("workflow must be bootstrap | feature | operation");
                return Ok(EXIT_USAGE);
            };
            let project = Project::discover(start)?;
            let (text, code) = project.consistent(|| {
                if workflow == Workflow::Feature && project.workflow_governance_version()? >= 3 {
                    let status = monitor::ProjectStatus::derive(&project)?;
                    let feature = status
                        .features
                        .iter()
                        .find(|feature| feature.id == t.subject)
                        .with_context(|| format!("unknown feature {}", t.subject))?;
                    let text = match feature.workflow.next_action.as_deref() {
                        Some(action) => format!(
                            "{}\n{}",
                            feature
                                .workflow
                                .current_checkpoint
                                .as_deref()
                                .unwrap_or("CURRENT VALIDITY"),
                            action
                        ),
                        None => "nothing blocked — accepted snapshot is current".to_string(),
                    };
                    return Ok((
                        text,
                        if feature.workflow.status == monitor::DisplayStatus::Complete {
                            EXIT_SUCCESS
                        } else {
                            EXIT_BLOCKED
                        },
                    ));
                }
                let subject = Subject::resolve(&project, workflow, &t.subject)?;
                let reports = checker::evaluate(&project, &subject)?;
                Ok((
                    report::render_next(&reports),
                    report::overall_exit(&reports),
                ))
            })?;
            println!("{text}");
            Ok(code)
        }
        Cmd::Check(t) => {
            let Some(workflow) = Workflow::parse(&t.workflow) else {
                eprintln!("workflow must be bootstrap | feature | operation");
                return Ok(EXIT_USAGE);
            };
            let project = Project::discover(start)?;
            let environment = t
                .environment
                .as_deref()
                .and_then(codeos_workflow::execution::Environment::parse);
            if t.subject.len() > 1 {
                anyhow::ensure!(
                    t.environment.is_some() && !t.plan,
                    "several --subject values need --environment and no --plan"
                );
                anyhow::ensure!(
                    !t.revalidation
                        || environment == Some(codeos_workflow::execution::Environment::Production),
                    "a revalidation names several features only for one shared production run"
                );
                let subjects = t
                    .subject
                    .iter()
                    .map(|id| Subject::resolve(&project, workflow, id))
                    .collect::<Result<Vec<_>>>()?;
                let log = if t.revalidation {
                    checker::run_shared_revalidation_production(
                        &project,
                        &subjects,
                        t.trigger.as_deref().expect("clap requires trigger"),
                    )?
                } else if environment == Some(codeos_workflow::execution::Environment::Production) {
                    checker::run_shared_production_check(&project, &subjects)?
                } else {
                    let mut log = Vec::new();
                    for subject in &subjects {
                        log.extend(checker::run_checks(&project, subject, environment)?);
                    }
                    log
                };
                for line in &log {
                    println!("{line}");
                }
                let mut exit = EXIT_SUCCESS;
                for subject in &subjects {
                    let reports = checker::evaluate(&project, subject)?;
                    println!();
                    println!(
                        "{}",
                        report::render_status(workflow.slug(), &subject.id, &reports)
                    );
                    exit = exit.max(report::overall_exit(&reports));
                }
                return Ok(exit);
            }
            let subject_id = t.subject[0].clone();
            let subject = Subject::resolve(&project, workflow, &subject_id)?;
            if t.plan {
                let plan = checker::revalidation_check_plan(
                    &project,
                    &subject,
                    t.trigger.as_deref().expect("clap requires trigger"),
                )?;
                println!("{}", serde_json::to_string_pretty(&plan)?);
                return Ok(EXIT_SUCCESS);
            }
            let log = if t.revalidation {
                checker::run_revalidation_checks(
                    &project,
                    &subject,
                    t.trigger.as_deref().expect("clap requires trigger"),
                    environment,
                )?
            } else {
                checker::run_checks(&project, &subject, environment)?
            };
            for line in &log {
                println!("{line}");
            }
            if !log.is_empty() {
                println!();
            }
            // IMPACT WO-01: a revalidation run reports the revalidation's next step from the common
            // assessment, not the ordinary F1-F9 path it deliberately does not reopen.
            if t.revalidation {
                let plan = checker::whole_path_plan(&project, &subject)?;
                println!("NEXT (post-acceptance revalidation)");
                match plan.first() {
                    Some(step) => println!("  {}", step.command),
                    None => println!("  nothing blocked — accepted snapshot is current"),
                }
                return Ok(if plan.is_empty() {
                    EXIT_SUCCESS
                } else {
                    EXIT_BLOCKED
                });
            }
            let reports = checker::evaluate(&project, &subject)?;
            println!(
                "{}",
                report::render_status(workflow.slug(), &subject_id, &reports)
            );
            Ok(report::overall_exit(&reports))
        }
        Cmd::Decide(a) => {
            if Workflow::parse(&a.workflow).is_none() {
                eprintln!("workflow must be bootstrap | feature | operation");
                return Ok(EXIT_USAGE);
            }
            if !RECEIPT_CHECKPOINTS.contains(&a.checkpoint.as_str()) {
                eprintln!(
                    "checkpoint must be one of: {}",
                    RECEIPT_CHECKPOINTS.join(", ")
                );
                return Ok(EXIT_USAGE);
            }
            let project = Project::discover(start)?;
            let workflow = Workflow::parse(&a.workflow).unwrap();
            let subject = Subject::resolve(&project, workflow, &a.subject)?;

            // DBA-9 acceptance establishes an advancing feature's proposed frontier. Re-evaluate
            // every preceding checkpoint immediately before appending that receipt so a competing
            // acceptance cannot silently create a branched frontier.
            if workflow == Workflow::Feature
                && project.feature_workflow_version()? >= 2
                && a.checkpoint == "acceptance"
                && a.result == "accepted"
            {
                let reports = checker::evaluate(&project, &subject)?;
                let unresolved: Vec<_> = reports
                    .iter()
                    .take_while(|report| report.id != "F9")
                    .filter(|report| {
                        !matches!(
                            report.state,
                            codeos_workflow::checker::State::Pass
                                | codeos_workflow::checker::State::NotApplicable
                        )
                    })
                    .map(|report| report.id.as_str())
                    .collect();
                if !unresolved.is_empty() {
                    anyhow::bail!(
                        "cannot record DBA-9 acceptance while earlier checkpoints are unresolved: {}",
                        unresolved.join(", ")
                    );
                }
            }

            // An observation-bearing checkpoint must carry the observation statement; its hash is
            // the durable binding, since an Operational Observation has no other durable home.
            let needs_observation = matches!(
                a.checkpoint.as_str(),
                "operation_route" | "no_action_closure"
            );
            let observation_text = match &a.observation {
                Some(v) if v.starts_with('@') => Some(std::fs::read_to_string(&v[1..])?),
                Some(v) => Some(v.clone()),
                None => None,
            };
            if needs_observation
                && observation_text
                    .as_deref()
                    .map(str::trim)
                    .unwrap_or("")
                    .is_empty()
            {
                eprintln!(
                    "checkpoint '{}' requires --observation <text|@file>",
                    a.checkpoint
                );
                return Ok(EXIT_USAGE);
            }

            // Compute the bindings the checker will later evaluate this receipt against, plus any
            // explicit --bind pairs.
            let retirement = a.checkpoint == "retirement";
            if retirement
                && (workflow != Workflow::Feature
                    || a.result != "retired"
                    || a.rationale
                        .as_deref()
                        .map(str::trim)
                        .unwrap_or("")
                        .is_empty())
            {
                eprintln!(
                    "retirement requires --workflow feature, --result retired, and --rationale"
                );
                return Ok(EXIT_USAGE);
            }
            let equivalence = a.checkpoint == codeos_workflow::validity::EQUIVALENCE;
            if equivalence
                && (workflow != Workflow::Feature
                    || a.result != "equivalent"
                    || a.artifact.is_none()
                    || a.from_identity.is_none()
                    || a.rationale
                        .as_deref()
                        .map(str::trim)
                        .unwrap_or("")
                        .is_empty())
            {
                eprintln!(
                    "semantic_equivalence requires --workflow feature, --result equivalent, --artifact, --from and --rationale"
                );
                return Ok(EXIT_USAGE);
            }
            let mut bindings = if retirement {
                codeos_workflow::retirement::decision_bindings(&project, &a.subject)?
            } else if equivalence {
                codeos_workflow::validity::equivalence_bindings(
                    &project,
                    &a.subject,
                    a.artifact.as_deref().unwrap_or_default(),
                    a.from_identity.as_deref().unwrap_or_default(),
                )?
            } else {
                checker::bindings_for_decision(&project, &subject, &a.checkpoint)?
            };
            if a.checkpoint == "reconciliation" && !subject.reality_claims.is_empty() {
                let Some(identity) = a.production_evidence.as_deref() else {
                    eprintln!("reconciliation for reality-dependent claims requires --production-evidence <sha256>");
                    return Ok(EXIT_USAGE);
                };
                checker::validate_production_evidence_selection(&project, &subject, identity)?;
                bindings.insert("production_evidence".into(), identity.to_string());
            } else if a.production_evidence.is_some() {
                eprintln!("--production-evidence is valid only for reconciliation");
                return Ok(EXIT_USAGE);
            }
            if let Some(text) = &observation_text {
                bindings.insert(
                    "observation".into(),
                    codeos_workflow::hashing::text_sha256(text),
                );
            }
            for pair in &a.bind {
                let Some((k, v)) = pair.split_once('=') else {
                    eprintln!("--bind expects NAME=HASH, got '{pair}'");
                    return Ok(EXIT_USAGE);
                };
                bindings.insert(k.to_string(), v.to_string());
            }

            let receipt = Receipt {
                workflow: workflow.slug().to_string(),
                subject: a.subject.clone(),
                checkpoint: a.checkpoint.clone(),
                result: a.result.clone(),
                bindings,
                timestamp: chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
                rationale: a.rationale.clone(),
                observation: observation_text,
            };
            let store = ReceiptStore::at(&project.codeos_dir());
            store.append(&receipt)?;
            println!(
                "recorded {} / {} / {} = {} ({} bindings) -> {}",
                receipt.workflow,
                receipt.subject,
                receipt.checkpoint,
                receipt.result,
                receipt.bindings.len(),
                store.path().display()
            );
            Ok(EXIT_SUCCESS)
        }
    }
}
