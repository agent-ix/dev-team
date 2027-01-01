//! FR-1546 admission and cross-repository event checks.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use ix_trace_rs::implements;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};

use crate::model::{Machine, ModelPin};
use crate::quire::{Artifact, Corpus, Field, qualify};
use crate::{Code, Finding};

const HEADERS: [&str; 12] = [
    "Kind",
    "Source producer",
    "Subject",
    "Context",
    "Logical fields",
    "Listed",
    "Rows",
    "Review additions",
    "Disposition and source",
    "Owner repository",
    "Event SemanticId",
    "Emitting authority / machine",
];

/// Published event kind, canonical owner and live versions.
#[derive(Debug)]
pub struct Entry {
    /// Owner repository.
    pub owner: String,
    /// Assigned canonical event identity.
    pub event: String,
    /// Versions admitted by the selected catalogue.
    pub versions: BTreeSet<String>,
    /// Emitting authority classification in the catalogue.
    pub authority: String,
    /// Line of the admitted catalogue entry.
    pub line: usize,
}

/// The event admissions derived independently of the requested exchange.
#[derive(Debug)]
pub struct Catalogue {
    source: String,
    active: BTreeMap<String, Entry>,
    retired: BTreeSet<String>,
}

/// Version-specific issuer and codec binding supplied by the authoritative owner.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Authority {
    /// Canonical kind approved by the owner.
    pub event: String,
    /// Exact approved wire version.
    pub version: String,
    /// Exact catalogue classification the issuer fulfills.
    pub scope: String,
    /// Concrete authorized issuer instance.
    pub issuer: String,
    /// Owner-approved emitting machine and actor authority.
    pub producer: String,
    /// Authority bound by the emitting row's declared actor.
    pub actor_authority: String,
    /// Owner-approved consuming machine identities.
    pub consumers: BTreeSet<String>,
    /// Pinned owner codec artifact.
    pub codec: Artifact,
}

/// One producer or consumer endpoint in the selected exchange.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    /// Exact machine identity and governing revisions.
    pub machine: ModelPin,
    /// A stable transition row from the pinned machine.
    pub row: String,
    /// Canonical event identifier.
    pub event: String,
    /// Explicit wire version selected by the endpoint.
    pub version: String,
    /// Issuer read from the endpoint's declared binding.
    pub issuer: String,
    /// Versioned codec identity the endpoint uses.
    pub codec: Artifact,
    /// Endpoint's expected Quire properties and their multiplicities.
    pub payload: Vec<Field>,
}

/// A pinned declaration-to-declaration exchange.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Exchange {
    /// Proposed producer and emission row.
    pub producer: Endpoint,
    /// Proposed consumer and input row.
    pub consumer: Endpoint,
    /// Additional version-specific owner authority.
    pub authority: Artifact,
}

fn kind_id(value: &str) -> bool {
    value.len() == 4
        && value.starts_with('E')
        && value.as_bytes()[1..].iter().all(u8::is_ascii_digit)
}

impl Catalogue {
    /// Derive the live event index from the selected FR-1546 artifact.
    #[implements("FR-021-AC-2")]
    pub fn load(corpus: &Corpus) -> Result<Self, Finding> {
        Self::parse(&corpus.read(&corpus.catalogue)?, &corpus.catalogue.label())
    }

    /// Read the machine-checkable subset of the published FR-1546 layout.
    pub fn parse(source: &str, label: &str) -> Result<Self, Finding> {
        let invalid = |line, message| Finding::new(Code::Catalogue, label, line, message);
        let mut catalogue = Self {
            source: label.into(),
            active: BTreeMap::new(),
            retired: BTreeSet::new(),
        };
        let start = source
            .find("\n## Catalogue\n")
            .ok_or_else(|| invalid(0, "missing Catalogue section"))?;
        let body = &source[start + 1..];
        let end = body[1..]
            .find("\n## ")
            .map_or(body.len(), |offset| offset + 1);
        let mut head = false;
        let mut row = false;
        let mut cell = None::<String>;
        let mut cells = Vec::<String>::new();
        let mut line = 0;
        for (event, span) in
            Parser::new_ext(&body[..end], Options::ENABLE_TABLES).into_offset_iter()
        {
            match event {
                Event::Start(Tag::TableHead) => {
                    head = true;
                    cells.clear();
                }
                Event::Start(Tag::TableRow) => {
                    row = true;
                    cells.clear();
                    line = source[..start + 1 + span.start]
                        .bytes()
                        .filter(|byte| *byte == b'\n')
                        .count()
                        + 1;
                }
                Event::Start(Tag::TableCell) if head || row => {
                    cell = Some(String::new());
                }
                Event::End(TagEnd::TableCell) => {
                    if let Some(value) = cell.take() {
                        cells.push(value.trim().into());
                    }
                }
                Event::Text(value) | Event::Code(value) => {
                    if let Some(cell) = &mut cell {
                        cell.push_str(&value);
                    }
                }
                Event::End(TagEnd::TableHead) => {
                    if cells != HEADERS {
                        return Err(invalid(line, "unexpected FR-1546 table headers"));
                    }
                    head = false;
                }
                Event::End(TagEnd::TableRow) => {
                    let [kind, _, _, _, _, _, _, _, _, owner, semantic, authority] =
                        cells.as_slice()
                    else {
                        return Err(invalid(line, "unexpected FR-1546 row shape"));
                    };
                    let id = kind
                        .split_whitespace()
                        .next()
                        .filter(|id| kind_id(id))
                        .ok_or_else(|| invalid(line, "invalid catalogue kind"))?;
                    if catalogue.active.contains_key(id) || catalogue.retired.contains(id) {
                        return Err(invalid(line, "duplicate catalogue kind"));
                    }
                    if owner == "—"
                        && semantic == "—"
                        && authority == "—"
                        && kind.ends_with("(retired)")
                    {
                        catalogue.retired.insert(id.into());
                    } else if *semantic == format!("ix://agent-ix/{owner}/{id}")
                        && !authority.is_empty()
                        && authority != "—"
                        && !kind.ends_with("(retired)")
                    {
                        catalogue.active.insert(
                            id.into(),
                            Entry {
                                owner: format!("agent-ix/{owner}"),
                                event: semantic.clone(),
                                authority: authority.clone(),
                                versions: BTreeSet::from(["1".into()]),
                                line,
                            },
                        );
                    } else {
                        return Err(invalid(
                            line,
                            "inconsistent catalogue owner, authority or disposition",
                        ));
                    }
                    row = false;
                }
                _ => {}
            }
        }
        let versions = source
            .split_once("\n### Explicit version 2 payloads\n")
            .map(|(_, rest)| rest)
            .ok_or_else(|| invalid(0, "missing explicit version 2 payload declarations"))?;
        let mut version_two = BTreeSet::new();
        for heading in versions
            .lines()
            .take_while(|line| !line.starts_with("## ") && !line.starts_with("### "))
        {
            if let Some(heading) = heading.strip_prefix("#### ") {
                let (kinds, _) = heading
                    .split_once(" · ")
                    .ok_or_else(|| invalid(0, "invalid version 2 declaration heading"))?;
                for kind in kinds.split(" and ").flat_map(|part| part.split(", ")) {
                    let entry = catalogue
                        .active
                        .get_mut(kind)
                        .ok_or_else(|| invalid(0, "version 2 kind is not active"))?;
                    if !version_two.insert(kind) {
                        return Err(invalid(0, "duplicate version 2 kind"));
                    }
                    entry.versions.insert("2".into());
                }
            }
        }
        if catalogue.active.is_empty() || version_two.is_empty() {
            return Err(invalid(0, "catalogue or version declarations are empty"));
        }
        Ok(catalogue)
    }

    /// Admit only the canonical ID and exact supported wire version.
    pub fn admit(&self, event: &str, version: &str) -> Result<&Entry, Finding> {
        let id = event.rsplit('/').next().unwrap_or(event);
        let issue = |line, reason| {
            Finding::new(
                Code::Catalogue,
                &self.source,
                line,
                format!("{event} v{version}: {reason}"),
            )
        };
        let entry = self.active.get(id).ok_or_else(|| {
            issue(
                0,
                if self.retired.contains(id) {
                    "retired kind"
                } else {
                    "unallocated or unknown kind"
                },
            )
        })?;
        if entry.event != event {
            return Err(issue(entry.line, "noncanonical event owner"));
        }
        if !entry.versions.contains(version) {
            return Err(issue(entry.line, "unsupported wire version"));
        }
        Ok(entry)
    }
}

fn payload(fields: &[Field]) -> Option<BTreeMap<&str, &Field>> {
    let map: BTreeMap<_, _> = fields
        .iter()
        .map(|field| (field.name.as_str(), field))
        .collect();
    (map.len() == fields.len()).then_some(map)
}

fn same_payload(endpoint: &[Field], owner: &BTreeMap<&str, &Field>) -> bool {
    if endpoint.len() != owner.len() {
        return false;
    }
    payload(endpoint).is_some_and(|fields| {
        fields.iter().all(|(name, field)| {
            owner.get(name).is_some_and(|expected| {
                field.shape == expected.shape
                    && field.identity.unwrap_or(false) == expected.identity.unwrap_or(false)
                    && field.nullable.unwrap_or(false) == expected.nullable.unwrap_or(false)
                    && field.constraints == expected.constraints
            })
        })
    })
}

impl Exchange {
    /// Check that exact machine rows agree with the owner catalogue and payload binding.
    #[implements("FR-021-AC-2")]
    pub fn check(
        &self,
        corpus: &Corpus,
        catalogue: &Catalogue,
        producer: &Machine,
        consumer: &Machine,
    ) -> Result<(), Finding> {
        let produce = &self.producer;
        let consume = &self.consumer;
        let entry = catalogue.admit(&produce.event, &produce.version)?;
        catalogue.admit(&consume.event, &consume.version)?;
        let error = |code, message: &str| {
            Finding::new(code, &consume.machine.machine, 0, message).at_row(&consume.row)
        };
        if produce.event != consume.event
            || produce.version != consume.version
            || produce.machine != producer.pin
            || consume.machine != consumer.pin
            || producer.pin.common_revision != consumer.pin.common_revision
            || !producer.raises.contains(&produce.event)
            || !consumer.consumes.contains(&consume.event)
            || !producer
                .rows
                .iter()
                .any(|row| row.id == produce.row && row.emits.contains(&produce.event))
            || !consumer
                .rows
                .iter()
                .any(|row| row.id == consume.row && row.event == consume.event)
        {
            return Err(error(
                Code::Reference,
                "event/version, bound machine revisions or endpoint rows disagree",
            ));
        }
        let event_id = entry
            .event
            .rsplit('/')
            .next()
            .ok_or_else(|| error(Code::Catalogue, "invalid event identity"))?;
        let artifact = Artifact {
            repository: entry.owner.clone(),
            path: PathBuf::from(format!("spec/events/{event_id}.md")),
            id: event_id.into(),
            revision: None,
        };
        let document = corpus.extract(&artifact, "event")?;
        let envelope = corpus.extract(&corpus.envelope, "value_object")?;
        let envelopes: Vec<_> = document
            .edges
            .iter()
            .filter(|edge| edge.kind == "uses_envelope")
            .map(|edge| qualify(&artifact.repository, &edge.target))
            .collect();
        let owner_fields = payload(&document.semantic.fields)
            .ok_or_else(|| error(Code::Payload, "duplicate owner fields"))?;
        if envelopes != [corpus.envelope.semantic_id()]
            || envelope.semantic.fields.is_empty()
            || owner_fields.is_empty()
            || !same_payload(&produce.payload, &owner_fields)
            || !same_payload(&consume.payload, &owner_fields)
        {
            return Err(error(
                Code::Payload,
                "typed endpoint payload or envelope disagrees with pinned owner declaration",
            ));
        }
        let authority: Authority = serde_json::from_str(&corpus.read(&self.authority)?)
            .map_err(|failure| error(Code::Authority, &failure.to_string()))?;
        let actor = producer
            .rows
            .iter()
            .find(|row| row.id == produce.row)
            .and_then(|row| producer.actors.get(&row.actor));
        if self.authority.repository != entry.owner
            || authority.event != entry.event
            || authority.version != produce.version
            || authority.scope != entry.authority
            || authority.issuer.is_empty()
            || produce.issuer != authority.issuer
            || consume.issuer != authority.issuer
            || authority.producer != producer.pin.machine
            || actor != Some(&authority.actor_authority)
            || !authority.consumers.contains(&consumer.pin.machine)
            || authority.codec.repository != entry.owner
            || produce.codec != authority.codec
            || consume.codec != authority.codec
        {
            return Err(error(
                Code::Authority,
                "issuer or version-specific codec is outside the owner binding",
            ));
        }
        corpus.read(&authority.codec)?;
        Ok(())
    }
}
