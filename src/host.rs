// SPDX-License-Identifier: Apache-2.0
//! Echo adapter adapted from the public attachment digest fixture.
use crate::{Refusal, wire};
use warp_core::edict_effects::{EffectMutation, TypedNodeRead};
use warp_core::edict_pure::EvaluationLimits;
use warp_core::{
    AtomPayload, AttachmentValue, EchoOperationAdmissionPolicy, EchoOperationBudgetV1,
    EchoOperationInvocationAdmissionPolicy, EffectPackageHost, EngineBuilder, GraphStore,
    InboxPolicy, NodeId, NodeKey, NodeRecord, PlaybackMode, TypeId, WarpId, WarpTickPatchV1,
    WorldlineId, WorldlineRuntime, WorldlineState, WriterHead, WriterHeadKey, make_head_id,
};
const OPERATION: &str = "consumer.buffers.program@1.bump";
const AUTHORITY_LABEL: &[u8] = b"consumer.buffers.authority/v1";
pub(crate) const BUFFER_TYPE: TypeId = TypeId([0x7b; 32]);
/// The Buffer atom type, which is the frozen vector's atom type `02…`.
pub(crate) const ATOM_TYPE: TypeId = TypeId([0x02; 32]);
pub(crate) const WARP: WarpId = WarpId([0x71; 32]);
const ROOT: NodeId = NodeId([0x72; 32]);
pub(crate) const BUFFER: NodeId = NodeId([0x73; 32]);
/// The lawpack's budget ceiling, which admission and invocation delegate.
const ADMITTED: u64 = 4096;
fn authority() -> [u8; 32] {
    wire::hash(b"echo:operation-profile:v1\0", AUTHORITY_LABEL)
}

fn budget(steps: u64) -> EchoOperationBudgetV1 {
    EchoOperationBudgetV1::new(steps, 4096, 4096)
}

fn limits() -> EvaluationLimits {
    EvaluationLimits {
        max_package_bytes: 1_048_576,
        max_input_bytes: 65_536,
        max_steps: 16_384,
        max_allocated_bytes: 1_048_576,
        max_output_bytes: 65_536,
    }
}
pub(crate) fn graph(text: &str) -> GraphStore {
    let mut store = GraphStore::new(WARP);
    store.insert_node(ROOT, NodeRecord { ty: BUFFER_TYPE });
    store.insert_node(BUFFER, NodeRecord { ty: BUFFER_TYPE });
    store.set_node_attachment(
        BUFFER,
        Some(AttachmentValue::Atom(AtomPayload::new(
            ATOM_TYPE,
            text.as_bytes().to_vec().into(),
        ))),
    );
    store
}

fn host(store: GraphStore) -> Result<(EffectPackageHost, WriterHeadKey), Refusal> {
    let state =
        WorldlineState::from_root_store(store.clone(), ROOT).map_err(|_| Refusal::Echo("root"))?;
    let head = WriterHeadKey {
        worldline_id: WorldlineId::from_bytes([0x74; 32]),
        head_id: make_head_id("ogel"),
    };
    let mut runtime = WorldlineRuntime::new();
    runtime
        .register_worldline(head.worldline_id, state)
        .map_err(|_| Refusal::Echo("worldline"))?;
    runtime
        .register_writer_head(WriterHead::with_routing(
            head,
            PlaybackMode::Play,
            InboxPolicy::AcceptAll,
            None,
            true,
        ))
        .map_err(|_| Refusal::Echo("writer"))?;
    let engine = EngineBuilder::new(store, ROOT).workers(1).build();
    Ok((
        EffectPackageHost::new(runtime, engine).map_err(|_| Refusal::Echo("host"))?,
        head,
    ))
}

fn install(
    host: &mut EffectPackageHost,
    operation: &str,
    bytes: &[u8],
) -> Result<warp_core::InstalledEchoOperation, Refusal> {
    let identity = wire::hash(b"echo:operation-package:v1\0", bytes);
    if operation == OPERATION
        && hex::encode(identity)
            != "5c0276fa2e762d4d726cffb8e2d65481749b55342f1e1db2d99c79fbab1e4564"
    {
        return Err(Refusal::Echo("package identity"));
    }
    let policy =
        EchoOperationAdmissionPolicy::exact(identity, operation, authority(), budget(ADMITTED));
    let admitted = host
        .admit_echo_operation_package(&policy, bytes.to_vec())
        .map_err(|_| Refusal::Echo("package admission"))?;
    host.install_admitted_echo_operation_package(admitted)
        .map_err(|_| Refusal::Echo("installation"))
}

pub(crate) fn derive(
    anchor: [u8; 32],
    current: &str,
    next: &str,
) -> Result<WarpTickPatchV1, Refusal> {
    derive_on(graph(current), BUFFER, anchor, next, [9; 32])
}
pub(crate) fn derive_on(
    store: GraphStore,
    target: NodeId,
    anchor: [u8; 32],
    next: &str,
    grant: [u8; 32],
) -> Result<WarpTickPatchV1, Refusal> {
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/bump.cbor"));
    let input = wire::input(target, anchor, next.as_bytes())?;
    let effect = evaluate(store, OPERATION, bytes, &input, [target], grant)?;
    if effect.next != next {
        return Err(Refusal::UnexpectedPatch);
    }
    Ok(effect.patch)
}

pub(crate) struct Effect {
    pub reads: std::collections::BTreeSet<NodeId>,
    pub target: NodeId,
    pub next: String,
    pub patch: WarpTickPatchV1,
}

pub(crate) fn evaluate<const N: usize>(
    store: GraphStore,
    operation: &str,
    bytes: &[u8],
    input: &[u8],
    nodes: [NodeId; N],
    grant: [u8; 32],
) -> Result<Effect, Refusal> {
    let (mut host, head) = host(store)?;
    let installed = install(&mut host, operation, bytes)?;
    let program = installed
        .program()
        .as_effect_program()
        .ok_or(Refusal::Echo("program type"))?;
    let basis = host
        .echo_operation_evaluation_basis_v1(head, wire::application_basis(input))
        .map_err(|_| Refusal::Echo("basis"))?;
    let envelope = wire::invocation(&installed, head, basis, input, ADMITTED)?;
    let policy = EchoOperationInvocationAdmissionPolicy::new(authority(), grant, budget(ADMITTED));
    let invoked = host
        .admit_echo_operation_invocation(&policy, &envelope)
        .map_err(|err| match err.kind() {
            warp_core::EchoOperationInvocationAdmissionErrorKind::AuthorityGrantMismatch => {
                Refusal::GrantMismatch
            }
            _ => Refusal::Echo("invocation"),
        })?;
    let mut frame = host
        .effect_evaluation_frame_v1(basis, &[], 0, budget(ADMITTED), limits())
        .map_err(|_| Refusal::Echo("frame"))?
        .with_footprint_law(program.footprint_law().clone())
        .map_err(|_| Refusal::Echo("footprint"))?;
    let aperture = nodes.map(|local_id| TypedNodeRead {
        node: NodeKey {
            warp_id: WARP,
            local_id,
        },
        absent_node_type: BUFFER_TYPE,
    });
    frame
        .evaluate_effect(program, input, &aperture)
        .map_err(|_| Refusal::Echo("evaluation"))?;
    let done = frame
        .into_effect_evaluation(1 << 20)
        .map_err(|_| Refusal::Echo("evidence"))?;
    let [EffectMutation::ReplaceAtom { node, atom, .. }] = done.mutations() else {
        return Err(Refusal::UnexpectedPatch);
    };
    if node.warp_id != WARP || !nodes.contains(&node.local_id) || atom.type_id != ATOM_TYPE {
        return Err(Refusal::UnexpectedPatch);
    }
    let target = node.local_id;
    let next = String::from_utf8(atom.bytes.to_vec()).map_err(|_| Refusal::UnexpectedPatch)?;
    let view = warp_core::edict_effects::EffectReadSetView::parse(done.read_set_image().as_bytes())
        .map_err(|_| Refusal::Echo("read set"))?;
    let mut reads = std::collections::BTreeSet::new();
    for row in view.rows() {
        let slot = &row.slot;
        let id = NodeId(slot.local_id);
        if slot.warp_id != WARP.0
            || !nodes.contains(&id)
            || slot.class > 1
            || slot.owner != 0
            || slot.plane != 0
            || row.outcome != 0
            || row.bucket != 0
        {
            return Err(Refusal::UnexpectedPatch);
        }
        reads.insert(id);
    }
    if !reads.contains(&target) {
        return Err(Refusal::UnexpectedPatch);
    }
    let derived = host
        .derive_echo_operation_effects(&invoked, done)
        .map_err(|_| Refusal::Echo("derivation"))?;
    Ok(Effect {
        reads,
        target,
        next,
        patch: derived.patch().clone(),
    })
}

pub(crate) fn preview(current: &str, patch: &WarpTickPatchV1) -> Result<String, Refusal> {
    preview_on(graph(current), BUFFER, patch)
}
pub(crate) fn preview_on(
    graph: GraphStore,
    target: NodeId,
    patch: &WarpTickPatchV1,
) -> Result<String, Refusal> {
    let state =
        WorldlineState::from_root_store(graph, ROOT).map_err(|_| Refusal::Echo("overlay"))?;
    let mut overlay = state.warp_state().clone();
    patch
        .apply_to_state(&mut overlay)
        .map_err(|_| Refusal::Echo("apply"))?;
    let store = overlay.store(&WARP).ok_or(Refusal::UnexpectedPatch)?;
    let Some(AttachmentValue::Atom(atom)) = store.node_attachment(&target) else {
        return Err(Refusal::UnexpectedPatch);
    };
    String::from_utf8(atom.bytes.to_vec()).map_err(|_| Refusal::UnexpectedPatch)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn echo_refuses_a_grant_other_than_the_envelope_grant() {
        assert_eq!(
            derive_on(graph("Portfolio"), BUFFER, [1; 32], "Wesley", [8; 32]),
            Err(Refusal::GrantMismatch)
        );
    }
}
