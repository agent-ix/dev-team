//! Fixture-sized CLI workflows. The Quire integration tests run in Docker.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use factory_machine::cases::{Manifest, Observations};
use factory_machine::catalogue::Catalogue;
use factory_machine::evidence::{Resume, SelectionInput, Truth};
use factory_machine::model::{Decision, Outcome};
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
                {"identity":"factory-fixture/consumer","root":root.join(FIXTURES).join("consumer"),"revision":suite.revision},
                {"identity":"agent-ix/ix-build","root":root.join(FIXTURES).join("build"),"revision":suite.revision}
            ],
            "catalogue":catalogue, "common_contract":common,
            "envelope": artifact("agent-ix/dev-team","spec/contracts/factory-event-envelope.md","factory-event-envelope")
        }));
        suite.producer = suite.write("producer", &json!({
            "artifact":artifact("factory-fixture/launcher","spec/machine.md","M25"),
            "policy":artifact("factory-fixture/launcher","obligations.json","fixture-obligations")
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
            &format!("{FIXTURES}/authority/e141-v1.json"),
            "fixture-e141-v1",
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
    let run = |machine: &Path| {
        suite
            .command("validate")
            .arg(machine)
            .output()
            .expect("validate")
    };
    success(&run(&suite.producer));
    let mut historical: Value =
        serde_json::from_slice(&std::fs::read(&suite.corpus).unwrap()).unwrap();
    historical["repositories"][0]["revision"] = json!(CATALOGUE);
    // This commit has no FR-021 in its tree, although the supplied working
    // directory does. The authorized foreign references still resolve.
    success(
        &Command::new(env!("CARGO_BIN_EXE_factory-machine"))
            .arg("--corpus")
            .arg(suite.write("historical-corpus", &historical))
            .arg("validate")
            .arg(&suite.producer)
            .output()
            .expect("validate historical snapshot"),
    );
    let malformed = suite.write(
        "unsafe-machine",
        &json!({
            "artifact":artifact("factory-fixture/launcher","spec/../spec/machine.md","M25")
        }),
    );
    assert!(
        diagnostic(&run(&malformed), "input")["detail"]
            .as_str()
            .unwrap()
            .contains("unsafe")
    );
    let bad = suite.machine("bad-reference", "FixtureBadReference");
    assert_eq!(diagnostic(&run(&bad), "declaration")["row"], "M26-T01");
    let graph = suite.machine("graph", "FixtureGraph");
    diagnostic(&run(&graph), "unreachable");
    diagnostic(&run(&graph), "stranded");
    let unbound = suite.machine("unbound", "FixtureUnbound");
    assert_eq!(diagnostic(&run(&unbound), "declaration")["row"], "hold");
    let missing = suite.write("missing-effect", &json!({"artifact":artifact("factory-fixture/launcher","spec/missing-effect.md","MissingEffect")}));
    let effect = diagnostic(&run(&missing), "reference");
    assert_eq!(effect["row"], "M25-T01");
    assert!(
        effect["detail"]
            .as_str()
            .unwrap()
            .contains("missing-effect")
    );

    let foreign = suite.write("foreign-effect", &json!({"artifact":artifact("factory-fixture/launcher","spec/foreign-effect.md","ForeignEffect")}));
    success(&run(&foreign));
    let mut stale: Value = serde_json::from_slice(&std::fs::read(&suite.corpus).unwrap()).unwrap();
    stale["repositories"][2]["revision"] = json!(CATALOGUE);
    let mut command = Command::new(env!("CARGO_BIN_EXE_factory-machine"));
    let report = command
        .arg("--corpus")
        .arg(suite.write("stale-corpus", &stale))
        .arg("validate")
        .arg(foreign)
        .output()
        .expect("pinned reference");
    let target = diagnostic(&report, "reference");
    assert_eq!(target["row"], "M25-T01");
    assert!(target["line"].as_u64().is_some_and(|line| line > 0));
    assert!(
        target["detail"]
            .as_str()
            .unwrap()
            .contains("aaa-cross-effect")
    );
    assert!(
        target["artifact"]
            .as_str()
            .unwrap()
            .contains("foreign-effect.md")
    );
}

#[test]
#[ignore = "requires the pinned Docker Quire fixture workflow"]
#[trace("FR-021-AC-2")]
fn exchange_resolves_the_real_catalogue_and_owner_event() {
    let suite = Workflow::new();
    let run = |producer: &Path, consumer: &Path, exchange: Value| {
        suite
            .command("xref")
            .arg(producer)
            .arg(consumer)
            .arg(suite.write("exchange", &exchange))
            .output()
            .expect("xref")
    };
    let current = |exchange| run(&suite.producer, &suite.consumer, exchange);
    success(&current(suite.exchange()));
    let mut unknown = suite.exchange();
    unknown["consumer"]["row"] = json!("missing-row");
    diagnostic(&current(unknown), "reference");
    let mut incompatible = suite.exchange();
    incompatible["consumer"]["payload"][0]["type"]["target"]["value"] = json!("Boolean");
    diagnostic(&current(incompatible), "payload");
    let mut constraint = suite.exchange();
    constraint["consumer"]["payload"][0]["nullable"] = json!(true);
    diagnostic(&current(constraint), "payload");
    let mut conflicting = suite.exchange();
    conflicting["consumer"]["issuer"] = json!("other-issuer");
    diagnostic(&current(conflicting), "authority");
    let mut stale = suite.exchange();
    stale["consumer"]["machine"]["revision"] = json!(COMMON);
    diagnostic(&current(stale), "reference");
    for (kind, version) in [
        ("ix://agent-ix/dev-team/E334", "1"),
        ("ix://agent-ix/ix-runtime/E333", "2"),
    ] {
        let mut agreed = suite.exchange();
        for endpoint in ["producer", "consumer"] {
            agreed[endpoint]["event"] = json!(kind);
            agreed[endpoint]["version"] = json!(version);
        }
        diagnostic(&current(agreed), "catalogue");
    }
    let producer = suite.write("build-producer", &json!({"artifact":artifact("factory-fixture/launcher","spec/build-producer.md","M36Fixture")}));
    let consumer = suite.machine("build-consumer", "M43Fixture");
    let build = |version: &str, field: &str| {
        let codec = artifact(
            "agent-ix/ix-build",
            &format!("authority/e163-v{version}.json"),
            &format!("fixture-e163-v{version}"),
        );
        let fields: Vec<_> = [("occurred_at","Timestamp",1),(field,"String",0)].iter().map(|(name, kind, lower)|
            json!({"name":name,"type":{"target":{"kind":"KernelScalar","value":kind},"multiplicity":{"lower":lower,"upper":1,"ordered":false,"unique":false}}})).collect();
        let endpoint = |repo, machine, row| {
            json!({
                "machine":suite.pin(repo,machine),"row":row,"event":"ix://agent-ix/ix-build/E163","version":version,
                "issuer":"fixture-build","codec":codec,"payload":fields
            })
        };
        json!({"producer":endpoint("launcher","M36Fixture","M36-T01"),"consumer":endpoint("consumer","M43Fixture","M43-T01"),
            "authority":artifact("agent-ix/ix-build",&format!("authority/e163-authority-v{version}.json"),"fixture-build-authority")})
    };
    success(&run(&producer, &consumer, build("1", "ticket")));
    success(&run(&producer, &consumer, build("2", "case_binding")));
    diagnostic(
        &run(&producer, &consumer, build("1", "case_binding")),
        "payload",
    );
    let mut wrong_codec = build("2", "case_binding");
    let older = build("1", "ticket");
    for endpoint in ["producer", "consumer"] {
        wrong_codec[endpoint]["codec"] = older[endpoint]["codec"].clone();
    }
    diagnostic(&run(&producer, &consumer, wrong_codec), "authority");

    let producer = suite.write("fallback-producer", &json!({"artifact":artifact(
        "factory-fixture/launcher","spec/version-fallback-producer.md","VersionFallbackProducer")} ));
    let consumer = suite.machine("version-fallback-consumer", "VersionFallbackConsumer");
    let codec = artifact(
        "agent-ix/dev-team",
        &format!("{FIXTURES}/authority/unmarked-e318-codec.json"),
        "unmarked-e318-codec",
    );
    let fields: Vec<_> = [
        ("occurred_at", "Timestamp", 1, Some(1)),
        ("run_id", "JsonObject", 1, Some(1)),
        ("plan_id", "JsonObject", 1, Some(1)),
        ("plan_revision", "JsonObject", 1, Some(1)),
        ("subject", "JsonObject", 1, Some(1)),
        ("subject_revision", "JsonObject", 1, Some(1)),
        ("model_revision", "JsonObject", 1, Some(1)),
        ("implementation_revision", "JsonObject", 1, Some(1)),
        ("generator", "JsonObject", 1, Some(1)),
        ("fixtures", "JsonObject", 1, Some(1)),
        ("comparator_cut", "JsonObject", 1, Some(1)),
        ("outcome", "String", 1, Some(1)),
        ("row_results", "JsonObject", 0, None),
        ("negative_controls", "JsonObject", 0, None),
        ("coverage", "JsonObject", 1, Some(1)),
        ("evidence", "JsonObject", 1, None),
    ].into_iter().map(|(name, kind, lower, upper)| json!({"name":name,"type":{
        "target":{"kind":"KernelScalar","value":kind},"multiplicity":{"lower":lower,"upper":upper,"ordered":false,"unique":false}
    }})).collect();
    let endpoint = |repo, machine, row| {
        json!({
            "machine":suite.pin(repo,machine),"row":row,"event":"ix://agent-ix/dev-team/E318","version":"1",
            "issuer":"fixture-comparator","codec":codec,"payload":fields
        })
    };
    let fallback = diagnostic(
        &run(
            &producer,
            &consumer,
            json!({
                "producer":endpoint("launcher","VersionFallbackProducer","M36-T01"),
                "consumer":endpoint("consumer","VersionFallbackConsumer","M43-T01"),
                "authority":artifact("agent-ix/dev-team",&format!("{FIXTURES}/authority/unmarked-e318.json"),"unmarked-e318")
            }),
        ),
        "payload",
    );
    assert!(
        fallback["detail"]
            .as_str()
            .unwrap()
            .contains("does not declare the selected kind and version")
    );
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
    let Some(authority) = &input.evidence.authority else {
        return outcome;
    };
    if authority.owner != EFFECT || authority.cut != input.cut || authority.value != Truth::True {
        return outcome;
    }
    let resume = input
        .evidence
        .resume
        .as_ref()
        .filter(|claim| claim.owner == EFFECT && claim.cut == input.cut)
        .map(|claim| &claim.value);
    if input.state == "Ready" && input.event == E010 {
        let truth = |name: &str| {
            let claim = &input.evidence.guards[name];
            if claim.owner == EFFECT && claim.cut == input.cut && claim.value.facts.len() == 1 {
                let fact = &claim.value.facts[0];
                if fact.owner == EFFECT && fact.value.fact == E010 && fact.cut == input.cut {
                    return claim.value.truth;
                }
            }
            Truth::Unknown
        };
        match (truth("SeatGranted"), truth("NeedsReview")) {
            (Truth::Unknown, _) | (_, Truth::Unknown) => (),
            (Truth::True, Truth::True) => outcome.decision = Decision::Ambiguous,
            (Truth::True, Truth::False) => {
                let Some(assertion) = input.evidence.effects.get("M25-T01") else {
                    return outcome;
                };
                if assertion.cut != input.cut
                    || assertion.owner != EFFECT
                    || assertion.value.row != "M25-T01"
                    || assertion
                        .value
                        .effects
                        .iter()
                        .any(|effect| effect != EFFECT)
                {
                    return outcome;
                }
                outcome.decision = Decision::Move;
                outcome.row = Some("M25-T01".into());
                outcome.state = "Requested".into();
                outcome.effects = assertion.value.effects.clone();
                outcome.emitted_events.push(E141.into());
                outcome.obligations.remove("review-due");
                outcome.obligations.insert("seat-receipt".into());
            }
            (Truth::False, Truth::True) => {
                outcome.decision = Decision::Move;
                outcome.row = Some("M25-T02".into());
                outcome.state = "Reviewed".into();
            }
            (Truth::False, Truth::False) => {
                outcome.decision = match resume {
                    Some(Resume::Absent) => Decision::Blocked,
                    Some(Resume::Registered {
                        rule,
                        registration,
                        event,
                    }) if rule == "fixture-wait"
                        && registration.kind == "wait"
                        && registration.issuer == EFFECT
                        && event == "ix://agent-ix/dev-team/E008" =>
                    {
                        Decision::Waiting
                    }
                    _ => Decision::Unknown,
                };
            }
        }
    } else if matches!(resume, Some(Resume::Absent)) {
        outcome.decision = if input.state != "Ready"
            && input
                .evidence
                .terminal
                .as_ref()
                .is_some_and(|claim| claim.value == Truth::True)
        {
            Decision::Terminal
        } else {
            Decision::NoApplicableTransition
        };
    }
    outcome
}

#[test]
#[ignore = "requires the pinned Docker Quire fixture workflow"]
#[trace("FR-021-AC-3", "FR-021-AC-4")]
fn generated_cases_accept_independent_evidence_and_refuse_stale_inputs() {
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
    for required in [
        Decision::Unknown,
        Decision::Ambiguous,
        Decision::Move,
        Decision::Terminal,
        Decision::Waiting,
        Decision::Blocked,
        Decision::NoApplicableTransition,
    ] {
        assert!(
            manifest
                .cases
                .iter()
                .any(|case| case.expected.decision == required),
            "{required:?}"
        );
    }
    for (name, expected) in [
        ("current-wait", Decision::Waiting),
        ("stale-wait", Decision::Unknown),
        ("unrelated-wait", Decision::Unknown),
        ("missing-wait", Decision::Unknown),
        ("stale-fact/SeatGranted", Decision::Unknown),
        ("authority-unqualified", Decision::Unknown),
    ] {
        let case = manifest
            .cases
            .iter()
            .find(|case| case.id.ends_with(name))
            .expect(name);
        assert_eq!(case.input.event, E010);
        assert_eq!(case.expected.decision, expected);
        assert_eq!(independent_reducer(&case.input).decision, expected);
    }
    let mut observed = Observations {
        identity: manifest.identity,
        results: manifest
            .cases
            .into_iter()
            .map(|case| (case.id, independent_reducer(&case.input)))
            .collect(),
    };
    let run = |machine: &Path, observations: &Observations| {
        suite
            .command("cases")
            .arg(machine)
            .arg("--observations")
            .arg(suite.write("observations", &json!(observations)))
            .output()
            .expect("compare cases")
    };
    success(&run(&suite.producer, &observed));
    let alternative = suite.write("alternate-policy",&json!({
        "artifact":artifact("factory-fixture/launcher","spec/machine.md","M25"),
        "policy":artifact("factory-fixture/launcher","other-obligations.json","other-obligations")
    }));
    let identity_failure = diagnostic(&run(&alternative, &observed), "conformance");
    assert!(
        identity_failure["detail"]
            .as_str()
            .unwrap()
            .contains("conformance identity")
    );
    let id = observed
        .results
        .iter()
        .find(|(_, result)| result.row.as_deref() == Some("M25-T01"))
        .map(|(id, _)| id.clone())
        .expect("move case");
    let mut omitted = observed.results.remove(&id).expect("previously observed");
    diagnostic(&run(&suite.producer, &observed), "conformance");
    omitted.state = "WrongTarget".into();
    observed.results.insert(id, omitted);
    diagnostic(&run(&suite.producer, &observed), "conformance");
}

#[test]
#[ignore = "requires the pinned Docker Quire fixture workflow"]
#[trace("FR-021-AC-5")]
fn boundary_finds_adjacent_renames_and_colliding_impl_methods() {
    let suite = Workflow::new();
    let run = |variant| {
        let prefix = format!("{FIXTURES}/rust-{variant}/src");
        let source = format!("{prefix}/lifecycle.rs");
        let mut allowed = vec![
            json!({"file":source,"item":"State","surface":"state_type","symbol":"State"}),
            json!({"file":source,"item":"transition","surface":"state_write","symbol":"state"}),
            json!({"file":source,"item":"transition","surface":"effect_call","symbol":"allocate"}),
        ];
        if variant == "bad" {
            allowed.push(json!({"file":format!("{prefix}/colliding.rs"),"item":"<Expected>::update","surface":"state_write","symbol":"state"}));
        }
        suite.command("boundary").arg(&suite.producer).arg(suite.write("boundary",&json!({
            "model":suite.pin("launcher","M25"), "repository":"agent-ix/dev-team",
            "roots":[prefix], "targets":[format!("{prefix}/lib.rs")],
            "state_types":{"State":"FR-020"}, "state_fields":{"state":"M25-T01"}, "effect_ports":{"allocate":"M25-T01"},
            "allowed":allowed,
        }))).output().expect("scan source")
    };
    success(&run("good"));
    let output = run("bad");
    diagnostic(&output, "boundary");
    let findings = body(&output);
    let has = |file: &str, code: &str, detail: &str| {
        findings["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| {
                finding["artifact"]
                    .as_str()
                    .is_some_and(|path| path.ends_with(file))
                    && finding["line"].as_u64().is_some_and(|line| line > 0)
                    && finding["code"] == code
                    && finding["detail"]
                        .as_str()
                        .is_some_and(|text| text.contains(detail))
            })
    };
    for expected in ["StateType", "StateWrite", "EffectCall"] {
        assert!(has("adjacent.rs", "boundary", expected));
    }
    assert!(has(
        "adjacent.rs",
        "uncovered",
        "renamed import allocate as invoke"
    ));
    assert!(has("colliding.rs", "boundary", "<Other>::update"));
    assert!(!has("colliding.rs", "boundary", "<Expected>::update"));
}

#[test]
#[ignore = "requires the pinned Docker Quire fixture workflow"]
#[trace("FR-021-AC-6")]
fn replay_admits_novel_envelopes_and_preserves_original_reconciliation() {
    let suite = Workflow::new();
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/launcher/evidence.json")).unwrap();
    let original = &fixture["cuts"]["cut-11"];
    let observed = json!({"decision":"move","row":"M25-T01","state":"Ready","effects":[EFFECT],
        "emitted_events":[],"obligations":["review-due","unrelated-obligation"]});
    let first = json!({
        "sequence":11,"consumer_scope":"fixture-case","evidence_cut":"cut-11","delivery_attempt":"first",
        "envelope":{
            "event_id":original["cut"]["occurrence"], "event_kind":E010, "schema_version":"1",
            "producer":"Owner, requester or reporting lead", "producer_identity":original["producer"],
            "subject_kind":"work_request","subject_id":original["subject"],"subject_revision":original["subject_revision"],
            "occurred_at":original["occurred_at"],"observed_at":"2026-01-01T00:00:01Z",
            "authority_reference":original["event_authority"],
            "model_revision":{"kind":"model_revision","issuer":"ix://factory-fixture/launcher/M25","issued_id":suite.revision},
            "correlation_id":"fixture-correlation", "evidence_references":[original["event_authority"]],
            "payload":{"occurred_at":"2026-01-01T00:00:00Z","request":{"id":"fixture-request"},"origin":{"source":"fixture-origin"},"scope":{"id":"fixture-scope"}}
        },
        "observed":observed, "new_move":null, "new_effects":[EFFECT],
        "reconciliation":original["original_intent"],
    });
    let mut exact = first.clone();
    exact["sequence"] = json!(12);
    exact["delivery_attempt"] = json!("redelivered");
    exact["new_move"] = Value::Null;
    exact["new_effects"] = json!([]);
    let mut continues = exact.clone();
    continues["sequence"] = json!(13);
    continues["reconciliation_ref"] = json!("resolved-1");
    continues["reconciliation"] = fixture["reconciliation"]["resolved-1"].clone();
    let mut policy = artifact(
        "factory-fixture/launcher",
        "obligations.json",
        "fixture-obligations",
    );
    policy["revision"] = json!(suite.revision);
    let run = |rows| {
        suite.command("replay").arg(&suite.producer).arg(suite.write("trace",&json!({
        "model":suite.pin("launcher","M25"),"policy":policy,"stream":"fixture/one","consumer_scope":"fixture-case",
        "evidence_source":artifact("factory-fixture/launcher","evidence.json","fixture-records"),
        "event_authorities":[artifact("agent-ix/dev-team",&format!("{FIXTURES}/authority/e10.json"),"fixture-e010")],
        "initial_state":"Ready","initial_obligations":["review-due","unrelated-obligation"],"rows":rows
    }))).output().expect("replay")
    };
    assert_eq!(
        success(&run(vec![first.clone(), exact.clone(), continues.clone()])),
        json!({"selected":1,"redelivered":2,"reconciled":1})
    );
    let mut completed = first.clone();
    completed["evidence_cut"] = json!("cut-complete");
    completed["envelope"]["event_id"] =
        fixture["cuts"]["cut-complete"]["cut"]["occurrence"].clone();
    completed["observed"]["state"] = json!("Requested");
    completed["observed"]["emitted_events"] = json!([E141]);
    completed["observed"]["obligations"] = json!(["seat-receipt", "unrelated-obligation"]);
    completed["new_move"] = json!("M25-T01");
    completed["reconciliation"] = Value::Null;
    assert_eq!(
        success(&run(vec![completed])),
        json!({"selected":1,"redelivered":0,"reconciled":0})
    );
    let mut premature = first.clone();
    premature["new_move"] = json!("M25-T01");
    assert_eq!(diagnostic(&run(vec![premature]), "divergence")["line"], 1);
    let mut issued = exact.clone();
    issued["new_effects"] = json!([EFFECT]);
    assert_eq!(
        diagnostic(&run(vec![first.clone(), issued]), "divergence")["line"],
        2
    );
    let mut other_intent = continues;
    other_intent["reconciliation_ref"] = json!("wrong-intent");
    other_intent["reconciliation"] = fixture["reconciliation"]["wrong-intent"].clone();
    assert_eq!(
        diagnostic(
            &run(vec![first.clone(), exact.clone(), other_intent]),
            "divergence"
        )["line"],
        3
    );
    for (field, content) in [
        ("payload", json!({"changed":true})),
        ("schema_version", json!("99")),
    ] {
        let mut conflict = exact.clone();
        conflict["envelope"][field] = content;
        assert_eq!(
            diagnostic(&run(vec![first.clone(), conflict]), "identity_conflict")["line"],
            2
        );
    }
    let mut missing_envelope = first.clone();
    missing_envelope["envelope"]
        .as_object_mut()
        .unwrap()
        .remove("authority_reference");
    assert_eq!(
        diagnostic(&run(vec![missing_envelope]), "payload")["line"],
        1
    );
    let mut missing_payload = first.clone();
    missing_payload["envelope"]["payload"]
        .as_object_mut()
        .unwrap()
        .remove("scope");
    assert!(
        diagnostic(&run(vec![missing_payload]), "payload")["detail"]
            .as_str()
            .unwrap()
            .contains("scope")
    );
    let mut wrong_cut = first.clone();
    wrong_cut["evidence_cut"] = json!("unrelated-snapshot");
    assert_eq!(diagnostic(&run(vec![wrong_cut]), "authority")["line"], 1);
    let mut bad = first;
    bad["observed"]["obligations"] = json!([]);
    let finding = diagnostic(&run(vec![bad, exact]), "divergence");
    assert_eq!(finding["line"], 1);
    assert!(
        finding["detail"]
            .as_str()
            .unwrap()
            .contains("outstanding obligations")
    );
}

#[test]
#[ignore = "requires the pinned Docker Quire fixture workflow"]
#[trace("FR-021-AC-6")]
fn replay_rejects_reclassifying_a_novel_occurrence_between_admitted_versions() {
    let suite = Workflow::new();
    let owner = "factory-fixture/consumer";
    let mut policy = artifact(owner, "version-policy.json", "fixture-version-policy");
    let consumer = suite.write(
        "versioned-consumer",
        &json!({
            "artifact":artifact(owner,"spec/build-consumer.md","M43Fixture"), "policy":policy
        }),
    );
    policy["revision"] = json!(suite.revision);
    let book: Value =
        serde_json::from_str(include_str!("fixtures/consumer/version-evidence.json")).unwrap();
    let authorities = ["1", "2"].map(|version| {
        artifact(
            "agent-ix/ix-build",
            &format!("authority/e163-authority-v{version}.json"),
            &format!("fixture-e163-v{version}"),
        )
    });
    let row_at = |id: &str| {
        let original = &book["cuts"][id];
        json!({
            "sequence":1,"consumer_scope":"fixture-case","evidence_cut":id,"delivery_attempt":"first",
            "envelope":{
                "event_id":original["cut"]["occurrence"],"event_kind":original["event_kind"],
                "schema_version":original["schema_version"],"producer":"ix-build requester/queue",
                "producer_identity":original["producer"],"subject_kind":"build_request","subject_id":original["subject"],
                "subject_revision":original["subject_revision"],"occurred_at":original["occurred_at"],"observed_at":original["observed_at"],
                "authority_reference":original["event_authority"],
                "model_revision":{"kind":"model_revision","issuer":"ix://factory-fixture/consumer/M43Fixture","issued_id":suite.revision},
                "correlation_id":"build-fixture","causation_event_id":original["causation"],
                "evidence_references":[original["event_authority"]],"payload":original["payload"]
            },
            "observed":{"decision":"move","row":"M43-T01","state":"Received","effects":[],"emitted_events":[],"obligations":[]},
            "new_move":"M43-T01","new_effects":[]
        })
    };
    let run = |row| {
        suite.command("replay").arg(&consumer).arg(suite.write("version-trace",&json!({
        "model":suite.pin("consumer","M43Fixture"),"policy":policy,"stream":"fixture/build","consumer_scope":"fixture-case",
        "evidence_source":artifact(owner,"version-evidence.json","fixture-version-evidence"),"event_authorities":authorities,
        "initial_state":"Pending","initial_obligations":[],"rows":[row]
    }))).output().expect("compare versioned first occurrence")
    };
    for id in ["build-cut", "build-cut-v2"] {
        assert_eq!(success(&run(row_at(id)))["selected"], 1);
    }
    let mut changed = row_at("build-cut");
    changed["envelope"]["schema_version"] = json!("2");
    let report = diagnostic(&run(changed), "authority");
    assert_eq!(report["line"], 1);
    assert!(
        report["detail"]
            .as_str()
            .unwrap()
            .contains("wire version differs from the pinned original cut")
    );
    let mut changed = row_at("build-cut");
    changed["envelope"]["event_kind"] = json!(E010);
    assert_eq!(diagnostic(&run(changed), "authority")["line"], 1);
}
