//! Offline CLI for the factory's shared machine checks.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use factory_machine::boundary::Boundary;
use factory_machine::catalogue::{Catalogue, Exchange};
use factory_machine::model::{Machine, ObligationRules};
use factory_machine::quire::{Artifact, Corpus};
use factory_machine::{Finding, cases, replay};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// JSON with exact repository, Quire and shared contract pins.
    #[arg(long)]
    corpus: PathBuf,
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Validate a pinned state machine and its declared transition graph.
    Validate { machine: PathBuf },
    /// Check an exchange between two pinned machine declarations.
    Xref {
        producer: PathBuf,
        consumer: PathBuf,
        exchange: PathBuf,
    },
    /// Generate row-linked cases and optionally compare adapter observations.
    Cases {
        machine: PathBuf,
        #[arg(long)]
        observations: Option<PathBuf>,
    },
    /// Find governed definitions, writes and effect calls within explicit roots.
    Boundary { machine: PathBuf, bindings: PathBuf },
    /// Compare a recorded trace with the pinned model in stream order.
    Replay { machine: PathBuf, trace: PathBuf },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MachineInput {
    artifact: Artifact,
    obligations: Option<Artifact>,
}

fn one(error: Finding) -> Vec<Finding> {
    vec![error]
}

fn load(corpus: &Corpus, path: &Path) -> Result<(Machine, ObligationRules), Vec<Finding>> {
    let input: MachineInput = Corpus::json(path).map_err(one)?;
    let machine = Machine::load(corpus, &input.artifact)?;
    let rules = input
        .obligations
        .as_ref()
        .map(|artifact| machine.obligation_rules(corpus, artifact))
        .transpose()
        .map_err(one)?
        .unwrap_or_default();
    Ok((machine, rules))
}

fn run(cli: Cli) -> Result<Value, Vec<Finding>> {
    let corpus: Corpus = Corpus::json(&cli.corpus).map_err(one)?;
    corpus.check().map_err(one)?;
    match cli.command {
        Action::Validate { machine } => {
            let (machine, _) = load(&corpus, &machine)?;
            Ok(json!({ "model": machine.pin }))
        }
        Action::Xref {
            producer,
            consumer,
            exchange,
        } => {
            let (producer, _) = load(&corpus, &producer)?;
            let (consumer, _) = load(&corpus, &consumer)?;
            let catalogue = Catalogue::load(&corpus).map_err(one)?;
            let exchange: Exchange = Corpus::json(&exchange).map_err(one)?;
            exchange
                .check(&corpus, &catalogue, &producer, &consumer)
                .map_err(one)?;
            Ok(
                json!({ "producer": producer.pin, "consumer": consumer.pin, "event": exchange.producer.event, "version": exchange.producer.version }),
            )
        }
        Action::Cases {
            machine,
            observations,
        } => {
            let (machine, rules) = load(&corpus, &machine)?;
            let manifest = cases::generate(&machine, &rules);
            if let Some(path) = observations {
                let report = manifest.compare(&Corpus::json(&path).map_err(one)?);
                if !report.is_empty() {
                    return Err(report);
                }
                Ok(json!({ "model": manifest.model, "matched": manifest.cases.len() }))
            } else {
                Ok(json!(manifest))
            }
        }
        Action::Boundary { machine, bindings } => {
            let (machine, _) = load(&corpus, &machine)?;
            let bindings: Boundary = Corpus::json(&bindings).map_err(one)?;
            let report = bindings.check(&corpus, &machine.pin);
            if !report.is_empty() {
                return Err(report);
            }
            Ok(json!({ "model": machine.pin, "checked": bindings.roots }))
        }
        Action::Replay { machine, trace } => {
            let (machine, rules) = load(&corpus, &machine)?;
            let catalogue = Catalogue::load(&corpus).map_err(one)?;
            let trace = Corpus::json(&trace).map_err(one)?;
            Ok(json!(
                replay::compare(&machine, &catalogue, &rules, &trace).map_err(one)?
            ))
        }
    }
}

fn main() -> ExitCode {
    let (value, code) = match run(Cli::parse()) {
        Ok(value) => (value, ExitCode::SUCCESS),
        Err(mut report) => {
            report.sort();
            (json!({ "findings": report }), ExitCode::FAILURE)
        }
    };
    let mut output = io::stdout().lock();
    if serde_json::to_writer_pretty(&mut output, &value).is_err() || writeln!(output).is_err() {
        return ExitCode::FAILURE;
    }
    code
}
