// SPDX-License-Identifier: Apache-2.0
//! Echo invocation envelope adapted from Echo's public attachment digest fixture.
use crate::Refusal;
use crate::host::{ATOM_TYPE, WARP};
use echo_edict_canonical::{CanonicalValueV1 as Value, encode_canonical_cbor_v1};
use warp_core::{EchoOperationApplicationBasisV1, WriterHeadKey};

fn map<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Map(fields.into_iter().map(|(k, v)| (text(k), v)).collect())
}
fn text(s: &str) -> Value {
    Value::Text(s.into())
}
fn encoded(value: &Value) -> Result<Vec<u8>, Refusal> {
    encode_canonical_cbor_v1(value).map_err(|_| Refusal::Echo("encoding"))
}
pub(crate) fn hash(domain: &[u8], data: &[u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(domain);
    let size = u64::try_from(data.len()).unwrap_or(u64::MAX);
    h.update(&size.to_le_bytes());
    h.update(data);
    h.finalize().into()
}
fn id(bytes: impl AsRef<[u8]>) -> Value {
    Value::Bytes(bytes.as_ref().to_vec())
}

pub(crate) fn input(
    target: warp_core::NodeId,
    anchor: [u8; 32],
    next: &[u8],
) -> Result<Vec<u8>, Refusal> {
    encoded(&map([
        ("anchor", id(anchor)),
        (
            "buffer",
            map([
                ("nodeId", id(target.0)),
                ("typeId", id(ATOM_TYPE.0)),
                ("warpId", id(WARP.0)),
            ]),
        ),
        ("next", id(next)),
    ]))
}

pub(crate) fn application_basis(input: &[u8]) -> EchoOperationApplicationBasisV1 {
    EchoOperationApplicationBasisV1::new(
        hash(
            b"echo:operation-profile:v1\0",
            b"echo.operation.basis.edict-effect/v1",
        ),
        hash(b"echo:operation-edict-effect-basis:v1\0", input),
    )
}

pub(crate) fn invocation(
    installed: &warp_core::InstalledEchoOperation,
    head: WriterHeadKey,
    basis: warp_core::EchoOperationEvaluationBasisV1,
    input: &[u8],
    steps: u64,
) -> Result<Vec<u8>, Refusal> {
    let app = basis.application_basis();
    encoded(&map([
        ("schema", text("echo.operation-invocation/v1")),
        ("kind", text("edict-effect-program/v1")),
        ("package_id", id(installed.package_identity())),
        (
            "operation_coordinate",
            text(installed.operation_coordinate()),
        ),
        ("authority_grant_identity", id([9; 32])),
        (
            "delegated_budget",
            map([
                ("steps", Value::Integer(i128::from(steps))),
                ("read_bytes", Value::Integer(4096)),
                ("write_bytes", Value::Integer(4096)),
            ]),
        ),
        ("application_input_bytes", Value::Bytes(input.to_vec())),
        (
            "evaluation_basis",
            map([
                ("worldline_id", id(head.worldline_id.as_bytes())),
                ("head_id", id(head.head_id.as_bytes())),
                (
                    "worldline_tick",
                    Value::Integer(i128::from(basis.worldline_tick().as_u64())),
                ),
                ("commit_global_tick", Value::Null),
                ("state_root", id(basis.state_root())),
                ("commit_id", id(basis.commit_id())),
                (
                    "application_basis_schema_identity",
                    id(app.schema_identity()),
                ),
                ("application_basis_value_identity", id(app.value_identity())),
            ]),
        ),
    ]))
}

pub(crate) fn article(
    anchor: [u8; 32],
    bindings: impl IntoIterator<Item = (&'static str, warp_core::NodeId)>,
) -> Result<Vec<u8>, Refusal> {
    let address = |node: warp_core::NodeId| {
        map([
            ("nodeId", id(node.0)),
            ("typeId", id(ATOM_TYPE.0)),
            ("warpId", id(WARP.0)),
        ])
    };
    let mut fields = vec![(text("anchor"), id(anchor))];
    for (name, node) in bindings {
        fields.push((text(name), address(node)));
    }
    encoded(&Value::Map(fields))
}
