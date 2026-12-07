//! One runtime can hold many dormant entities. Execution is a deterministic step.

use alloc::vec::Vec;

use crate::entity::{allows, Entity, Grant, Life, PersonaError, CAP_EXECUTE};
use crate::protocol::{Message, Op, VERSION};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub message: [u8; 16],
    pub actor: [u8; 16],
    pub body: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Runtime {
    pub entities: Vec<Entity>,
    pub grants: Vec<Grant>,
    pub evidence: Vec<Evidence>,
    pub budget: u32,
    pub epoch: u64,
    seen: Vec<[u8; 16]>,
}

impl Runtime {
    pub fn new(budget: u32) -> Self {
        Self { entities: Vec::new(), grants: Vec::new(), evidence: Vec::new(), budget, epoch: 1, seen: Vec::new() }
    }

    pub fn add(&mut self, entity: Entity) {
        self.entities.push(entity);
    }

    pub fn wake(&mut self, id: &[u8; 16]) -> Result<(), PersonaError> {
        let entity = self.entity_mut(id)?;
        if entity.life == Life::Revoked {
            return Err(PersonaError::Revoked);
        }
        entity.life = Life::Awake;
        Ok(())
    }

    pub fn sleep_all(&mut self) {
        for entity in &mut self.entities {
            if entity.life != Life::Revoked {
                entity.life = Life::Sleeping;
            }
        }
        self.budget = 0;
    }

    pub fn deliver(&mut self, message: &Message) -> Result<Evidence, PersonaError> {
        if message.version != VERSION {
            return Err(PersonaError::Denied);
        }
        if message.not_after < self.epoch {
            return Err(PersonaError::Expired);
        }
        if self.seen.iter().any(|id| id == &message.id) {
            return self.evidence.iter().find(|item| item.message == message.id).cloned().ok_or(PersonaError::Replay);
        }
        if self.budget == 0 {
            return Err(PersonaError::Budget);
        }
        let (life, capabilities, kind) = {
            let actor = self.entities.iter().find(|entity| entity.id == message.from).ok_or(PersonaError::NotFound)?;
            (actor.life, actor.capabilities, actor.kind)
        };
        if life != Life::Awake && life != Life::Executing {
            return Err(PersonaError::BadState);
        }
        if capabilities & CAP_EXECUTE == 0 && !matches!(message.op, Op::Describe | Op::Accept | Op::Decline | Op::Report | Op::Verify) {
            return Err(PersonaError::Denied);
        }
        if message.op == Op::Execute
            && message.from != message.to
            && !allows(&self.grants, &message.from, &message.to, message.payload.first().copied().unwrap_or(0), message.op as u8, self.epoch)
        {
            return Err(PersonaError::Denied);
        }
        self.entity_mut(&message.from)?.life = Life::Executing;
        self.budget -= 1;
        let body = match message.op {
            Op::Describe => alloc::vec![kind as u8],
            Op::Accept | Op::Report | Op::Verify | Op::Execute => message.payload.clone(),
            Op::Decline | Op::Terminate => alloc::vec![0],
            Op::Grant | Op::Revoke | Op::Request | Op::Invite | Op::Discover => message.payload.clone(),
        };
        let evidence = Evidence { message: message.id, actor: message.from, body };
        self.evidence.push(evidence.clone());
        self.seen.push(message.id);
        let actor = self.entity_mut(&message.from)?;
        actor.life = if message.op == Op::Terminate { Life::Revoked } else { Life::Awake };
        Ok(evidence)
    }

    fn entity_mut(&mut self, id: &[u8; 16]) -> Result<&mut Entity, PersonaError> {
        self.entities.iter_mut().find(|entity| entity.id == *id).ok_or(PersonaError::NotFound)
    }
}
