//! Conservative address analysis for the straight-line Ambyte effect subset.
//! Expressions are pure. Follow address-producing lets and union both arms.
use super::{Element, Refusal};
use echo_edict_canonical::{CanonicalValueV1 as Value, decode_canonical_cbor_v1};
use std::collections::{BTreeMap, BTreeSet};

const INVALID: Refusal = Refusal::Echo("unsupported compiler IR");
type Result<T> = std::result::Result<T, Refusal>;

/// Article resources referenced by a program or one execution.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Footprint {
    /// Includes destination guards.
    pub reads: BTreeSet<Element>,
    /// Possible or actual replacement targets.
    pub writes: BTreeSet<Element>,
}

impl Footprint {
    /// Neither side writes a resource the other reads or writes.
    pub fn independent(&self, other: &Self) -> bool {
        self.writes.is_disjoint(&other.reads)
            && other.writes.is_disjoint(&self.reads)
            && self.writes.is_disjoint(&other.writes)
    }

    pub(super) fn admit(&self, actual: &Self) -> Result<()> {
        if actual.reads.is_subset(&self.reads) && actual.writes.is_subset(&self.writes) {
            Ok(())
        } else {
            Err(Refusal::OutsideFootprint)
        }
    }
}

fn decode(bytes: &[u8]) -> Result<Value> {
    decode_canonical_cbor_v1(bytes).map_err(|_| INVALID)
}
fn field<'a>(value: &'a Value, key: &str) -> Result<&'a Value> {
    let Value::Map(entries) = value else {
        return Err(INVALID);
    };
    entries
        .iter()
        .find_map(|(k, v)| matches!(k,Value::Text(s) if s==key).then_some(v))
        .ok_or(INVALID)
}
fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    let Value::Text(s) = field(value, key)? else {
        return Err(INVALID);
    };
    Ok(s)
}
fn nested(value: &Value, key: &str) -> Result<Value> {
    let Value::Bytes(bytes) = field(value, key)? else {
        return Err(INVALID);
    };
    decode(bytes)
}

type Locals<'a> = BTreeMap<&'a str, &'a Value>;
fn local(value: &Value) -> Result<&str> {
    if text(value, "kind")? != "local" {
        return Err(INVALID);
    }
    text(field(value, "ref")?, "id")
}

fn addresses(
    value: &Value,
    locals: &Locals<'_>,
    result: &mut BTreeSet<Element>,
    depth: u8,
) -> Result<()> {
    let next = depth.checked_sub(1).ok_or(INVALID)?;
    match text(value, "kind")? {
        "field" if local(field(value, "base")?)? == "arg.0" => {
            let name = text(value, "field")?;
            result.insert(
                Element::ALL
                    .into_iter()
                    .find(|e| e.name() == name)
                    .ok_or(INVALID)?,
            );
            Ok(())
        }
        "if" => {
            addresses(field(value, "then")?, locals, result, next)?;
            addresses(field(value, "else")?, locals, result, next)
        }
        "local" => addresses(
            locals.get(local(value)?).ok_or(INVALID)?,
            locals,
            result,
            next,
        ),
        _ => Err(INVALID),
    }
}

fn destination(value: &Value, locals: &Locals<'_>, result: &mut BTreeSet<Element>) -> Result<()> {
    let record = locals.get(local(value)?).ok_or(INVALID)?;
    if text(record, "kind")? != "record" {
        return Err(INVALID);
    }
    let fields = field(record, "fields")?;
    for key in ["nodeId", "warpId"] {
        let part = field(fields, key)?;
        if text(part, "kind")? != "field" || text(part, "field")? != key {
            return Err(INVALID);
        }
        addresses(field(part, "base")?, locals, result, 32)?;
    }
    Ok(())
}

pub(super) struct Analysis {
    pub ceiling: Footprint,
    pub inputs: BTreeSet<Element>,
}

pub(super) fn analyze(package: &[u8]) -> Result<Analysis> {
    let program = nested(&decode(package)?, "program")?;
    let compiled = nested(&program, "compiled_program")?;
    let core = nested(&compiled, "core_artifact")?;
    if text(&core, "apiVersion")? != "edict.core/v1" {
        return Err(INVALID);
    }
    let fields = field(field(field(&core, "types")?, "Article")?, "fields")?;
    let inputs: BTreeSet<_> = Element::ALL
        .into_iter()
        .filter(|e| text(fields, e.name()) == Ok("consumer.buffers@1.BufferAddress"))
        .collect();
    let intent = field(field(&core, "intents")?, text(&compiled, "intent")?)?;
    let Value::Array(nodes) = field(field(intent, "body")?, "nodes")? else {
        return Err(INVALID);
    };
    let mut locals = Locals::new();
    let mut result = Footprint::default();
    for node in nodes {
        match text(node, "kind")? {
            "let" => {
                locals.insert(text(field(node, "binding")?, "id")?, field(node, "value")?);
            }
            "effect" => {
                let input = field(node, "input")?;
                match text(node, "effect")? {
                    "fx.readBuffer" => addresses(input, &locals, &mut result.reads, 32)?,
                    "fx.replaceAtom" => destination(input, &locals, &mut result.writes)?,
                    _ => return Err(INVALID),
                }
            }
            _ => return Err(INVALID),
        }
    }
    if !result.reads.is_subset(&inputs) || !result.writes.is_subset(&inputs) {
        return Err(INVALID);
    }
    Ok(Analysis {
        ceiling: result,
        inputs,
    })
}
