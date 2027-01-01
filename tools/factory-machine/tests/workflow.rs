//! Fixture-sized CLI workflows. The Quire integration tests run in Docker.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use factory_machine::cases::{Manifest, Observations};
use factory_machine::catalogue::Catalogue;
use factory_machine::model::{Decision, Outcome, Resume, SelectionInput, Truth};
use ix_trace_rs::trace;
use serde_json::{Value, json};

const FIXTURES: &str = "tools/factory-machine/tests/fixtures";
const COMMON: &str = "aba3ce767b18eb268c1bbbb18876d9297d0da7a9";
const CATALOGUE: &str = "0255280b61269007e2edd7c61f055f7f66c5e2d2";
const E010: &str = "ix://agent-ix/dev-team/E010";
const E141: &str = "ix://agent-ix/dev-team/E141";
const EFFECT: &str = "ix://factory-fixture/launcher/launcher_request";

static SEQUENCE: AtomicUsize = AtomicUsize::new(0);

#[test]
#[trace("FR-021-AC-2")]
fn published_catalogue_is_independent_of_endpoints() {
    let catalogue = Catalogue::parse(
        include_str!("../../../spec/functional/FR-1546-factory-event-catalogue.md"),
        "FR-1546",
    )
    .expect("published catalogue grammar");
    assert!(catalogue.admit(E141, "1").is_ok());
    assert!(catalogue.admit("ix://agent-ix/ix-build/E163", "2").is_ok());
    assert!(
        catalogue
            .admit("ix://agent-ix/ix-runtime/E333", "1")
            .is_ok()
    );
    assert!(
        catalogue
            .admit("ix://agent-ix/ix-runtime/E333", "2")
            .is_err()
    );
    assert!(
        catalogue
            .admit("ix://agent-ix/ix-runtime/E332", "1")
            .is_err()
    );
    assert!(catalogue.admit("ix://agent-ix/dev-team/E334", "1").is_err());
    assert!(
        catalogue
            .admit("ix://agent-ix/ix-runtime/E141", "1")
            .is_err()
    );
}

struct Workflow {
    directory: PathBuf,
    revision: String,
    corpus: PathBuf,
    producer: PathBuf,
    consumer: PathBuf,
}

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .expect("git");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("utf8 git stdout")
        .trim()
        .into()
}

fn artifact(repository: &str, path: &str, id: &str) -> Value {
    json!({"repository": repository, "path": path, "id": id})
}

fn body(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "{error}: {:?}\n{}",
            output,
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn success(output: &Output) -> Value {
    assert!(output.status.success(), "{}", body(output));
    body(output)
}

fn diagnostic(output: &Output, code: &str) -> Value {
    assert!(
        !output.status.success(),
        "expected {code}, got {}",
        body(output)
    );
    let value = body(output);
    value["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .find(|finding| finding["code"] == code)
        .unwrap_or_else(|| panic!("expected {code}: {value}"))
        .clone()
}

impl Workflow {
    fn new() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("repository root");
        let revision = git(root, &["rev-parse", "HEAD"]);
        let directory = std::env::temp_dir().join(format!(
            "factory-workflow-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&directory).expect("temporary input directory");
        let node = PathBuf::from(
            std::env::var_os("FACTORY_QUIRE_NODE_MODULES").expect("pin the Quire distribution"),
        );
        let business = PathBuf::from(
            std::env::var_os("FACTORY_QUIRE_BUSINESS_MODULE").expect("pin the business module"),
        );
        let mut modules: Vec<_> = [
            ("spec-artifacts-iso", "0.3.0"),
            ("spec-artifacts-process", "0.3.0"),
            ("spec-objects-enterprise", "0.2.0"),
            ("spec-objects-governance", "0.2.0"),
        ]
        .into_iter()
        .map(|(name, version)| json!({"root":node.join("@agent-ix").join(name), "version":version}))
        .collect();
        modules.push(json!({"root": business, "version": "0.12.0"}));
        let mut common = artifact(
            "agent-ix/dev-team",
            "spec/functional/FR-020-factory-operating-contract.md",
            "FR-020",
        );
        common["revision"] = json!(COMMON);
        let mut catalogue = artifact(
            "agent-ix/dev-team",
            "spec/functional/FR-1546-factory-event-catalogue.md",
            "FR-1546",
        );
        catalogue["revision"] = json!(CATALOGUE);
        let mut suite = Self {
            directory,
            revision,
            corpus: PathBuf::new(),
            producer: PathBuf::new(),
            consumer: PathBuf::new(),
        };
        suite.corpus = suite.write("corpus", &json!({
            "quire": node.join("@agent-ix/quire-cli-linux-x64/bin/quire"), "cli_version": "0.62.1", "engine_version": "0.75.0", "modules":modules,
            "repositories": [
                {"identity":"agent-ix/dev-team","root":root,"revision":suite.revision},
                {"identity":"factory-fixture/launcher","root":root.join(FIXTURES).join("launcher"),"revision":suite.revision},
                {"identity":"factory-fixture/consumer","root":root.join(FIXTURES).join("consumer"),"revision":suite.revision}
            ],
            "catalogue":catalogue, "common_contract":common,
            "envelope": artifact("agent-ix/dev-team","spec/contracts/factory-event-envelope.md","factory-event-envelope")
        }));
        suite.producer = suite.write("producer", &json!({
            "artifact":artifact("factory-fixture/launcher","spec/machine.md","M25"),
            "obligations":artifact("factory-fixture/launcher","obligations.json","fixture-obligations")
        }));
        suite.consumer = suite.machine("machine", "M26");
        suite
    }

    fn machine(&self, file: &str, id: &str) -> PathBuf {
        self.write(
            file,
            &json!({"artifact":artifact("factory-fixture/consumer",&format!("spec/{file}.md"),id)}),
        )
    }

    fn write(&self, name: &str, value: &Value) -> PathBuf {
        let path = self.directory.join(format!("{name}.json"));
        std::fs::write(&path, serde_json::to_vec(value).expect("serialize")).expect("write input");
        path
    }

    fn command(&self, action: &str) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_factory-machine"));
        command.arg("--corpus").arg(&self.corpus).arg(action);
        command
    }

    fn pin(&self, repo: &str, machine: &str) -> Value {
        json!({"machine": format!("ix://factory-fixture/{repo}/{machine}"),"revision":self.revision,"common_revision":COMMON})
    }

    fn exchange(&self) -> Value {
        let fields: Vec<_> = [("occurred_at","Timestamp"),("principal","JsonObject"),("role","JsonObject"),("case","JsonObject"),("resource","JsonObject")]
            .iter().map(|(name, kind)| json!({"name":name,"type":{"target":{"kind":"KernelScalar","value":kind},"multiplicity":{"lower":1,"upper":1,"ordered":false,"unique":false}}})).collect();
        let codec = artifact(
            "agent-ix/dev-team",
            &format!("{FIXTURES}/authority/e141-v1.md"),
            "fixture-seat-v1",
        );
        let endpoint = |repo, machine, row| {
            json!({
                "machine":self.pin(repo,machine),"row":row,"event":E141,"version":"1","issuer":"fixture-launcher","codec":codec,"payload":fields
            })
        };
        json!({
            "producer":endpoint("launcher","M25","M25-T01"), "consumer":endpoint("consumer","M26","M26-T01"),
            "authority":artifact("agent-ix/dev-team",&format!("{FIXTURES}/authority/e141.json"),"fixture-e141")
        })
    }
}

impl Drop for Workflow {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

#[test]
#[ignore = "requires the pinned Docker Quire fixture workflow"]
#[trace("FR-021-AC-1")]
fn validate_reads_real_quire_and_checks_both_sides_of_the_join() {
    let suite = Workflow::new();
    success(
        &suite
            .command("validate")
            .arg(&suite.producer)
            .output()
            .expect("validate"),
    );
    let bad = suite.machine("bad-reference", "FixtureBadReference");
    assert_eq!(
        diagnostic(
            &suite
                .command("validate")
                .arg(bad)
                .output()
                .expect("invalid reference"),
            "declaration"
        )["row"],
        "M26-T01"
    );
    let graph = suite.machine("graph", "FixtureGraph");
    let output = suite
        .command("validate")
        .arg(graph)
        .output()
        .expect("invalid graph");
    diagnostic(&output, "unreachable");
    diagnostic(&output, "stranded");
    let unbound = suite.machine("unbound", "FixtureUnbound");
    assert_eq!(
        diagnostic(
            &suite
                .command("validate")
                .arg(unbound)
                .output()
                .expect("unbound row"),
            "declaration"
        )["row"],
        "hold"
    );
}

#[test]
#[ignore = "requires the pinned Docker Quire fixture workflow"]
#[trace("FR-021-AC-2")]
fn exchange_resolves_the_real_catalogue_and_owner_event() {
    let suite = Workflow::new();
    let run = |exchange| {
        suite
            .command("xref")
            .args([
                &suite.producer,
                &suite.consumer,
                &suite.write("exchange", &exchange),
            ])
            .output()
            .expect("xref")
    };
    success(&run(suite.exchange()));
    let mut unknown = suite.exchange();
    unknown["consumer"]["row"] = json!("missing-row");
    diagnostic(&run(unknown), "reference");
    let mut incompatible = suite.exchange();
    incompatible["consumer"]["payload"][0]["type"]["target"]["value"] = json!("Boolean");
    diagnostic(&run(incompatible), "payload");
    let mut constraint = suite.exchange();
    constraint["consumer"]["payload"][0]["nullable"] = json!(true);
    diagnostic(&run(constraint), "payload");
    let mut conflicting = suite.exchange();
    conflicting["consumer"]["issuer"] = json!("other-issuer");
    diagnostic(&run(conflicting), "authority");
    let mut stale = suite.exchange();
    stale["consumer"]["machine"]["revision"] = json!(COMMON);
    diagnostic(&run(stale), "reference");
    for (kind, version) in [
        ("ix://agent-ix/dev-team/E334", "1"),
        ("ix://agent-ix/ix-runtime/E333", "2"),
    ] {
        let mut agreed = suite.exchange();
        for endpoint in ["producer", "consumer"] {
            agreed[endpoint]["event"] = json!(kind);
            agreed[endpoint]["version"] = json!(version);
        }
        diagnostic(&run(agreed), "catalogue");
    }
}

fn independent_reducer(input: &SelectionInput) -> Outcome {
    let mut outcome = Outcome {
        decision: Decision::Unknown,
        state: input.state.clone(),
        row: None,
        effects: BTreeSet::new(),
        emitted_events: Vec::new(),
        obligations: input.obligations.clone(),
    };
    if input.authority == Truth::Unknown {
        return outcome;
    }
    if input.state == "Ready" && input.event == E010 {
        match (input.guards["SeatGranted"], input.guards["NeedsReview"]) {
            (Truth::Unknown, _) | (_, Truth::Unknown) => (),
            (Truth::True, Truth::True) => outcome.decision = Decision::Ambiguous,
            (Truth::True, Truth::False) => {
                outcome.decision = Decision::Move;
                outcome.row = Some("M25-T01".into());
                outcome.state = "Requested".into();
                outcome.effects.insert(EFFECT.into());
                outcome.emitted_events.push(E141.into());
                outcome.obligations.remove("review-due");
                outcome.obligations.insert("seat-receipt".into());
            }
            (Truth::False, Truth::True) => {
                outcome.decision = Decision::Move;
                outcome.row = Some("M25-T02".into());
                outcome.state = "Reviewed".into();
            }
            (Truth::False, Truth::False) => outcome.decision = Decision::Blocked,
        }
    } else {
        outcome.decision = match input.resume {
            Resume::Unknown => Decision::Unknown,
            Resume::Registered => Decision::Waiting,
            Resume::Absent if input.terminal == Truth::True && input.state != "Ready" => {
                Decision::Terminal
            }
            Resume::Absent => Decision::NoApplicableTransition,
        };
    }
    outcome
}

#[test]
#[ignore = "requires the pinned Docker Quire fixture workflow"]
#[trace("FR-021-AC-3", "FR-021-AC-4")]
fn generated_cases_accept_an_independent_reducer_and_find_omissions() {
    let suite = Workflow::new();
    let generate = || {
        success(
            &suite
                .command("cases")
                .arg(&suite.producer)
                .output()
                .expect("generate"),
        )
    };
    let generated = generate();
    assert_eq!(generated, generate());
    let manifest: Manifest = serde_json::from_value(generated).expect("case adapter wire format");
    assert_eq!(
        manifest.coverage,
        BTreeSet::from(["M25-T01".into(), "M25-T02".into()])
    );
    assert!(manifest.unexercised.is_empty());
    let decisions: Vec<_> = manifest
        .cases
        .iter()
        .map(|case| case.expected.decision)
        .collect();
    for required in [
        Decision::Unknown,
        Decision::Ambiguous,
        Decision::Move,
        Decision::Terminal,
        Decision::Waiting,
        Decision::Blocked,
        Decision::NoApplicableTransition,
    ] {
        assert!(decisions.contains(&required), "{required:?}");
    }
    assert!(manifest.cases.iter().any(|case| {
        case.input
            .guards
            .values()
            .any(|truth| *truth == Truth::True)
            && case
                .input
                .guards
                .values()
                .any(|truth| *truth == Truth::Unknown)
            && case.expected.decision == Decision::Unknown
    }));
    let mut observed = Observations {
        model: manifest.model,
        results: manifest
            .cases
            .into_iter()
            .map(|case| (case.id, independent_reducer(&case.input)))
            .collect(),
    };
    let run = |observed: &Observations| {
        suite
            .command("cases")
            .arg(&suite.producer)
            .arg("--observations")
            .arg(suite.write("observations", &json!(observed)))
            .output()
            .expect("compare cases")
    };
    success(&run(&observed));
    let id = observed
        .results
        .iter()
        .find(|(_, result)| result.row.as_deref() == Some("M25-T01"))
        .map(|(id, _)| id.clone())
        .expect("move case");
    let mut missing = observed.results.remove(&id).expect("previously observed");
    diagnostic(&run(&observed), "conformance");
    missing.state = "WrongTarget".into();
    observed.results.insert(id, missing);
    diagnostic(&run(&observed), "conformance");
}

#[test]
#[ignore = "requires the pinned Docker Quire fixture workflow"]
#[trace("FR-021-AC-5")]
fn boundary_discovers_protected_sites_in_adjacent_modules() {
    let suite = Workflow::new();
    let run = |variant| {
        let prefix = format!("{FIXTURES}/rust-{variant}/src");
        let source = format!("{prefix}/lifecycle.rs");
        suite.command("boundary").arg(&suite.producer).arg(suite.write("boundary",&json!({
            "model":suite.pin("launcher","M25"), "repository":"agent-ix/dev-team",
            "roots":[prefix], "targets":[format!("{prefix}/lib.rs")],
            "state_types":{"State":"FR-020"}, "state_fields":{"state":"M25-T01"}, "effect_ports":{"allocate":"M25-T01"},
            "allowed":[
                {"file":source,"item":"State","surface":"state_type","symbol":"State"},
                {"file":source,"item":"transition","surface":"state_write","symbol":"state"},
                {"file":source,"item":"transition","surface":"effect_call","symbol":"allocate"}
            ]
        }))).output().expect("scan source")
    };
    success(&run("good"));
    let output = run("bad");
    diagnostic(&output, "boundary");
    diagnostic(&output, "uncovered");
    let findings = body(&output);
    for expected in ["StateType", "StateWrite", "EffectCall"] {
        assert!(
            findings["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .any(|finding| finding["artifact"]
                    .as_str()
                    .is_some_and(|path| path.ends_with("adjacent.rs"))
                    && finding["line"].as_u64().is_some_and(|line| line > 0)
                    && finding["detail"]
                        .as_str()
                        .is_some_and(|detail| detail.contains(expected)))
        );
    }
}

#[test]
#[ignore = "requires the pinned Docker Quire fixture workflow"]
#[trace("FR-021-AC-6")]
fn replay_compares_the_original_occurrence_before_version_or_selection() {
    let suite = Workflow::new();
    let observed = independent_reducer(&SelectionInput {
        state: "Ready".into(),
        actor: "launcher".into(),
        event: E010.into(),
        authority: Truth::True,
        guards: BTreeMap::from([
            ("SeatGranted".into(), Truth::True),
            ("NeedsReview".into(), Truth::False),
        ]),
        terminal: Truth::False,
        resume: Resume::Absent,
        obligations: BTreeSet::from(["review-due".into()]),
    });
    let first = json!({
        "sequence":11, "consumer_scope":"fixture-case", "verified_issuer":"source-fixture", "evidence_cut":"cut-11", "delivery_attempt":"first",
        "envelope":{"event_id":{"kind":"event","issuer":"source-fixture","issued_id":"identity-1"},
                    "event_kind":E010,"schema_version":"1","payload":{"request": {"id":1}}},
        "actor":"launcher", "authority":"true", "guards":{"SeatGranted":"true","NeedsReview":"false"},
        "terminal":"false", "resume":"absent", "observed":observed,
        "new_move":"M25-T01", "new_effects":[EFFECT]
    });
    let mut exact = first.clone();
    exact["sequence"] = json!(12);
    exact["delivery_attempt"] = json!("redelivered");
    exact["authority"] = json!("false");
    exact["new_move"] = Value::Null;
    exact["new_effects"] = json!([]);
    let run = |rows| {
        suite.command("replay").arg(&suite.producer).arg(suite.write("trace",&json!({
        "model":suite.pin("launcher","M25"),"stream":"fixture/one","consumer_scope":"fixture-case","evidence_source":"sealed fixture recorder",
        "initial_state":"Ready","initial_obligations":["review-due"],"rows":rows
    }))).output().expect("replay")
    };
    assert_eq!(
        success(&run(vec![first.clone(), exact.clone()])),
        json!({"selected":1,"redelivered":1})
    );
    let mut issued_again = exact.clone();
    issued_again["new_effects"] = json!([EFFECT]);
    assert_eq!(
        diagnostic(&run(vec![first.clone(), issued_again]), "divergence")["line"],
        2
    );
    for (field, content) in [
        ("payload", json!({"changed":true})),
        ("schema_version", json!("99")),
    ] {
        let mut conflict = exact.clone();
        conflict["envelope"][field] = content;
        let finding = diagnostic(&run(vec![first.clone(), conflict]), "identity_conflict");
        assert_eq!(finding["line"], 2);
    }
    let mut bad = first;
    bad["observed"]["obligations"] = json!([]);
    let finding = diagnostic(&run(vec![bad, exact]), "divergence");
    assert_eq!(finding["line"], 1);
    assert!(
        finding["detail"]
            .as_str()
            .expect("detail")
            .contains("outstanding obligations")
    );
}
