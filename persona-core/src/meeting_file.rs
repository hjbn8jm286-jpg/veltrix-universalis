//! Minimal file-subject meeting interface (SOVEREIGN prep).
//!
//! Does not reimplement V-Lens MeetingService. Provides a typed handshake the
//! host can adapt later. Full congress UX is out of scope here.

use alloc::string::String;
use alloc::vec::Vec;

use crate::entity::PersonaError;
use crate::file_subject::FileBinding;

pub const STAGE: &str = "SOVEREIGN-PREP";
pub const INTERFACE_VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeetingPhase {
    Registered = 1,
    Invited = 2,
    Authenticated = 3,
    Authorized = 4,
    Active = 5,
    Exited = 6,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeetingTicket {
    pub meeting_id: [u8; 16],
    pub file_entity: [u8; 16],
    pub topic: String,
    pub phase: MeetingPhase,
    pub auth_generation: u64,
}

#[derive(Clone, Debug, Default)]
pub struct MeetingFileGate {
    pub tickets: Vec<MeetingTicket>,
}

impl MeetingFileGate {
    pub fn register(
        &mut self,
        binding: &FileBinding,
        meeting_id: [u8; 16],
        topic: &str,
        auth_generation: u64,
    ) -> Result<(), PersonaError> {
        if !binding.enabled {
            return Err(PersonaError::Denied);
        }
        if self.tickets.iter().any(|t| t.meeting_id == meeting_id) {
            return Err(PersonaError::Conflict);
        }
        self.tickets.push(MeetingTicket {
            meeting_id,
            file_entity: binding.entity_id,
            topic: String::from(topic),
            phase: MeetingPhase::Registered,
            auth_generation,
        });
        Ok(())
    }

    pub fn invite(&mut self, meeting_id: &[u8; 16]) -> Result<(), PersonaError> {
        let t = self.ticket_mut(meeting_id)?;
        if t.phase != MeetingPhase::Registered {
            return Err(PersonaError::BadState);
        }
        t.phase = MeetingPhase::Invited;
        Ok(())
    }

    pub fn authenticate(&mut self, meeting_id: &[u8; 16]) -> Result<(), PersonaError> {
        let t = self.ticket_mut(meeting_id)?;
        if t.phase != MeetingPhase::Invited {
            return Err(PersonaError::BadState);
        }
        t.phase = MeetingPhase::Authenticated;
        Ok(())
    }

    pub fn authorize(&mut self, meeting_id: &[u8; 16], generation: u64) -> Result<(), PersonaError> {
        let t = self.ticket_mut(meeting_id)?;
        if t.phase != MeetingPhase::Authenticated {
            return Err(PersonaError::BadState);
        }
        if t.auth_generation != generation {
            return Err(PersonaError::Denied);
        }
        t.phase = MeetingPhase::Authorized;
        Ok(())
    }

    pub fn activate(&mut self, meeting_id: &[u8; 16]) -> Result<(), PersonaError> {
        let t = self.ticket_mut(meeting_id)?;
        if t.phase != MeetingPhase::Authorized {
            return Err(PersonaError::BadState);
        }
        t.phase = MeetingPhase::Active;
        Ok(())
    }

    pub fn exit_and_revoke_temp(&mut self, meeting_id: &[u8; 16]) -> Result<(), PersonaError> {
        let t = self.ticket_mut(meeting_id)?;
        t.phase = MeetingPhase::Exited;
        Ok(())
    }

    fn ticket_mut(&mut self, meeting_id: &[u8; 16]) -> Result<&mut MeetingTicket, PersonaError> {
        self.tickets
            .iter_mut()
            .find(|t| t.meeting_id == *meeting_id)
            .ok_or(PersonaError::NotFound)
    }
}
