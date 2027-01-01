//! FR-1546 admission and cross-repository event checks.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use ix_trace_rs::implements;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use serde_json::Value;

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
    /// Catalogue producer role and subject kind.
    pub subject: String,
    /// Producer role attributed by the published catalogue.
    pub producer_role: String,
    /// Catalogue coordinate columns.
    pub context: String,
    /// Catalogue-declared causal root candidate.
    pub root_eligible: bool,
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
    /// Typed owning declaration of this exact event version.
    pub schema: Artifact,
    /// Pinned owner codec artifact.
    pub codec: Artifact,
    /// Resolved case/context coordinates required by this owner binding.
    pub coordinates: BTreeSet<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Codec {
    event: String,
    version: String,
    schema: Artifact,
    payload_schema: Value,
}

pub(crate) struct ApprovedEvent {
    pub(crate) authority: Authority,
    fields: Vec<Field>,
    pub(crate) envelope_fields: Vec<Field>,
    pub(crate) subject: String,
    published_schema: Option<jsonschema::Validator>,
    codec_schema: jsonschema::Validator,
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
        Self::parse(
            &corpus.read_pinned(&corpus.catalogue)?,
            &corpus.catalogue.label(),
        )
    }

    /// Read the machine-checkable subset of the published FR-1546 layout.
    pub fn parse(source: &str, label: &str) -> Result<Self, Finding> {
        let invalid = |line, message| Finding::new(Code::Catalogue, label, line, message);
        let mut catalogue = Self {
            source: label.into(),
            active: BTreeMap::new(),
            retired: BTreeSet::new(),
        };
        let roots = source
            .split_once("\n### Causal roots\n")
            .and_then(|(_, tail)| {
                tail.split_once("\n### Logical payload types")
                    .map(|(roots, _)| roots)
            })
            .ok_or_else(|| invalid(0, "missing causal-root table"))?;
        let roots: BTreeSet<_> = roots
            .lines()
            .filter(|line| line.starts_with("| "))
            .flat_map(|line| line.split(|character: char| !character.is_ascii_alphanumeric()))
            .filter(|token| kind_id(token))
            .collect();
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
                    let [
                        kind,
                        producer_role,
                        subject,
                        context,
                        _,
                        _,
                        _,
                        _,
                        _,
                        owner,
                        semantic,
                        authority,
                    ] = cells.as_slice()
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
                                subject: subject.clone(),
                                producer_role: producer_role.clone(),
                                context: context.clone(),
                                root_eligible: roots.contains(id),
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

const COORDINATES: [(&str, &str); 6] = [
    ("P", "program_revision"),
    ("C", "case_revision"),
    ("A", "assignment_epoch"),
    ("S", "session_generation"),
    ("V", "provider_generation"),
    ("I", "effect_intent_id"),
];

impl ApprovedEvent {
    pub(crate) fn load(
        corpus: &Corpus,
        entry: &Entry,
        version: &str,
        source: &Artifact,
    ) -> Result<Self, Finding> {
        let issue = |code, detail: String| Finding::new(code, source.label(), entry.line, detail);
        let authority: Authority = serde_json::from_str(&corpus.read_pinned(source)?)
            .map_err(|error| issue(Code::Authority, error.to_string()))?;
        if source.repository != entry.owner
            || authority.event != entry.event
            || authority.version != version
            || authority.scope != entry.authority
            || authority.issuer.is_empty()
            || authority.schema.repository != entry.owner
            || authority.codec.repository != entry.owner
        {
            return Err(issue(
                Code::Authority,
                "authority, schema and codec must bind the admitted owner, event and version"
                    .into(),
            ));
        }
        let id = entry.event.rsplit('/').next().unwrap_or(&entry.event);
        let canonical_path = PathBuf::from(format!("spec/events/{id}.md"));
        let schema = corpus.extract(&authority.schema, "event")?;
        let owner_source = corpus.read_pinned(&authority.schema)?;
        let matched = schema
            .payload_binding
            .as_ref()
            .is_some_and(|binding| binding.event == entry.event && binding.version == version);
        let canonical_matches = if schema.payload_binding.is_none()
            && authority.schema.id == id
            && authority.schema.path == canonical_path
        {
            match published_wire_version(&owner_source) {
                Ok(Some(declared)) => declared == version,
                Ok(None) => entry.versions.len() == 1,
                Err(()) => false,
            }
        } else {
            false
        };
        if !matched && !canonical_matches {
            return Err(issue(
                Code::Payload,
                "owner event artifact does not declare the selected kind and version".into(),
            ));
        }
        let envelope = corpus.extract(&corpus.envelope, "value_object")?;
        let envelope_edges: Vec<_> = schema
            .edges
            .iter()
            .filter(|edge| edge.kind == "uses_envelope")
            .map(|edge| qualify(&authority.schema.repository, &edge.target))
            .collect();
        if envelope_edges != [corpus.envelope.semantic_id()]
            || envelope.semantic.fields.is_empty()
            || schema.semantic.fields.is_empty()
            || payload(&schema.semantic.fields).is_none()
        {
            return Err(issue(
                Code::Payload,
                "owner schema has no unique typed payload or shared envelope".into(),
            ));
        }
        let codec: Codec = serde_json::from_str(&corpus.read_pinned(&authority.codec)?)
            .map_err(|error| issue(Code::Authority, error.to_string()))?;
        if codec.event != entry.event
            || codec.version != version
            || codec.schema != authority.schema
        {
            return Err(issue(
                Code::Authority,
                "codec declaration disagrees with the exact typed owner schema or version".into(),
            ));
        }
        let published_schema =
            published_schema(&owner_source).map_err(|detail| issue(Code::Payload, detail))?;
        let mut required = BTreeSet::new();
        let mut allowed = BTreeSet::new();
        for coordinate in entry
            .context
            .split_whitespace()
            .filter(|symbol| *symbol != "—")
        {
            let name = coordinate.trim_end_matches('?');
            let Some((_, field)) = COORDINATES.iter().find(|(symbol, _)| *symbol == name) else {
                return Err(issue(
                    Code::Uncovered,
                    format!("unrecognized catalogue coordinate {coordinate}"),
                ));
            };
            allowed.insert(*field);
            if !coordinate.ends_with('?') {
                required.insert(*field);
            }
        }
        let stated: BTreeSet<_> = authority.coordinates.iter().map(String::as_str).collect();
        if !required.is_subset(&stated) || !stated.is_subset(&allowed) {
            return Err(issue(
                Code::Authority,
                "owner coordinate profile violates catalogue required or allowed context".into(),
            ));
        }
        let build = |schema: &Value| {
            jsonschema::options()
                .offline()
                .should_validate_formats(true)
                .build(schema)
                .map_err(|error| issue(Code::Payload, error.to_string()))
        };
        Ok(Self {
            authority,
            fields: schema.semantic.fields,
            envelope_fields: envelope.semantic.fields,
            subject: entry.subject.clone(),
            published_schema: published_schema.as_ref().map(build).transpose()?,
            codec_schema: build(&codec.payload_schema)?,
        })
    }

    pub(crate) fn check_payload(&self, payload: &Value) -> Result<(), String> {
        if let Some(schema) = &self.published_schema {
            schema
                .validate(payload)
                .map_err(|error| format!("owner schema: {error}"))?;
        }
        self.codec_schema
            .validate(payload)
            .map_err(|error| format!("owner codec: {error}"))?;
        check_fields(&self.fields, payload)
    }

    pub(crate) fn check_envelope(&self, envelope: &Value) -> Result<(), String> {
        check_fields(&self.envelope_fields, envelope)?;
        for (_, coordinate) in COORDINATES {
            if envelope.get(coordinate).is_some() != self.authority.coordinates.contains(coordinate)
            {
                return Err(format!(
                    "incorrect presence for {coordinate} at the declared owner profile"
                ));
            }
        }
        Ok(())
    }
}

fn published_wire_version(source: &str) -> Result<Option<String>, ()> {
    const SCHEMA_PAYLOAD: &str = "The schema below is payload version ";
    const PREFIXES: [&str; 5] = [
        "Payload wire version is ",
        "The live payload wire version is ",
        "Payload version ",
        SCHEMA_PAYLOAD,
        "The schema below is version ",
    ];
    const PUBLISHER_CITATION: &str = concat!(
        " under [dev-team #159](https://github.com/agent-ix/dev-team/pull/159), ",
        "catalogue revision `cd1cee9331329fbda2945eda0a3e3c216cd04d75`."
    );
    let (_, body) = source.split_once("\n---\n").ok_or(())?;
    let introduction = body.split_once("\n## ").map_or(body, |(intro, _)| intro);
    let mut found = None;
    let mut depth = 0;
    let mut paragraph = false;
    for (event, span) in Parser::new(introduction).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    paragraph = matches!(tag, Tag::Paragraph);
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            Event::Code(version) if paragraph && depth == 1 => {
                let preceding = introduction.get(..span.start).ok_or(())?;
                let sentence = preceding.rsplit(['\n', '.']).next().ok_or(())?.trim_start();
                if PREFIXES.contains(&sentence) {
                    let continuation = introduction.get(span.end..).ok_or(())?;
                    let ends_declaration = continuation.starts_with('.')
                        || (sentence == SCHEMA_PAYLOAD
                            && continuation.starts_with(PUBLISHER_CITATION));
                    if found.is_some()
                        || !ends_declaration
                        || version.is_empty()
                        || !version.bytes().all(|byte| byte.is_ascii_digit())
                    {
                        return Err(());
                    }
                    found = Some(version.into_string());
                }
            }
            _ => {}
        }
    }
    Ok(found)
}

fn published_schema(source: &str) -> Result<Option<Value>, String> {
    let Some((_, tail)) = source.split_once("\n## Schema\n") else {
        return Ok(None);
    };
    let (_, fenced) = tail
        .split_once("```json\n")
        .ok_or("Schema section has no JSON block")?;
    let (body, _) = fenced
        .split_once("\n```")
        .ok_or("unterminated JSON schema")?;
    serde_json::from_str(body)
        .map(Some)
        .map_err(|error| error.to_string())
}

fn check_fields(fields: &[Field], value: &Value) -> Result<(), String> {
    let values = value.as_object().ok_or("expected a JSON object")?;
    if let Some(name) = values
        .keys()
        .find(|name| !fields.iter().any(|field| field.name == **name))
    {
        return Err(format!("unrecognized field {name}"));
    }
    for field in fields {
        let shape = &field.shape;
        let count = &shape.multiplicity;
        let Some(value) = values.get(&field.name) else {
            if count.lower > 0 {
                return Err(format!("required field {} is missing", field.name));
            }
            continue;
        };
        if value.is_null() && field.nullable == Some(true) {
            continue;
        }
        let has_type =
            |value: &Value| match (shape.target.kind.as_str(), shape.target.value.as_str()) {
                ("KernelScalar", "JsonObject") | ("SemanticId", _) => value.is_object(),
                ("KernelScalar", "Boolean") => value.is_boolean(),
                ("KernelScalar", "Integer") => value.is_i64() || value.is_u64(),
                ("KernelScalar", "Decimal") => value.is_number(),
                ("KernelScalar", "String" | "Timestamp" | "Duration" | "UUID" | "Bytes") => {
                    value.is_string()
                }
                _ => false,
            };
        let valid = if count.upper == Some(1) {
            has_type(value)
        } else {
            value.as_array().is_some_and(|items| {
                let length = items.len() as u64;
                length >= count.lower
                    && count.upper.is_none_or(|upper| length <= upper)
                    && items.iter().all(has_type)
                    && (!count.unique
                        || items
                            .iter()
                            .enumerate()
                            .all(|(index, item)| !items[..index].contains(item)))
            })
        };
        if !valid {
            return Err(format!(
                "field {} has the wrong type or multiplicity",
                field.name
            ));
        }
        for constraint in &field.constraints {
            match constraint.kind.as_str() {
                "MinLengthConstraint"
                    if value
                        .as_str()
                        .zip(constraint.value.get("value").and_then(Value::as_u64))
                        .is_some_and(|(text, minimum)| text.chars().count() as u64 >= minimum) => {}
                _ => {
                    return Err(format!(
                        "field {} has an unqualified {} constraint",
                        field.name, constraint.kind
                    ));
                }
            }
        }
    }
    Ok(())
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
        let approved = ApprovedEvent::load(corpus, entry, &produce.version, &self.authority)?;
        let owner_fields = payload(&approved.fields)
            .ok_or_else(|| error(Code::Payload, "duplicate owner fields"))?;
        if !same_payload(&produce.payload, &owner_fields)
            || !same_payload(&consume.payload, &owner_fields)
        {
            return Err(error(
                Code::Payload,
                "typed endpoint payload or envelope disagrees with pinned owner declaration",
            ));
        }
        let authority = approved.authority;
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
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::published_wire_version;

    #[test]
    #[trace("FR-021-AC-2")]
    fn canonical_version_reader_accepts_exact_statements_only() {
        let published = include_str!("../../../spec/events/E318.md");
        assert_eq!(published_wire_version(published), Ok(Some("2".into())));
        let historical = "---\nid: E318\n---\n\nPayload wire version is `1`.\n";
        assert_eq!(published_wire_version(historical), Ok(Some("1".into())));
        let unmarked = "---\nid: E318\n---\n\n```text\nPayload wire version is `1`.\n```\n";
        assert_eq!(published_wire_version(unmarked), Ok(None));
    }

    #[test]
    #[trace("FR-021-AC-2")]
    fn canonical_version_reader_accepts_published_multiversion_markers() {
        for (id, owner) in [
            ("E263", include_str!("../../../spec/events/E263.md")),
            ("E264", include_str!("../../../spec/events/E264.md")),
            ("E485", include_str!("../../../spec/events/E485.md")),
            (
                "E282",
                "---\nid: E282\n---\n\nThe schema below is version `2`.\n",
            ),
            (
                "E295",
                concat!(
                    "---\nid: E295\n---\n\nThe schema below is payload version `2` ",
                    "under [dev-team #159](https://github.com/agent-ix/dev-team/pull/159), ",
                    "catalogue revision `cd1cee9331329fbda2945eda0a3e3c216cd04d75`.\n"
                ),
            ),
        ] {
            assert_eq!(published_wire_version(owner), Ok(Some("2".into())), "{id}");
        }
        let publisher_history = "---\nid: E295\n---\n\nPayload version `1`.\n";
        assert_eq!(
            published_wire_version(publisher_history),
            Ok(Some("1".into()))
        );
        let conditional =
            "---\nid: E295\n---\n\nThe schema below is payload version `2` when enabled.\n";
        assert_eq!(published_wire_version(conditional), Err(()));
    }
}
