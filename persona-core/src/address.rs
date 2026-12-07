//! Local names and endpoints. A private entity looks the same as a missing one.

use alloc::string::String;
use alloc::vec::Vec;

use crate::entity::PersonaError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub entity: [u8; 16],
    pub label: String,
    pub endpoint: u32,
    pub generation: u64,
    pub private_listing: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Directory {
    names: Vec<Name>,
}

impl Directory {
    pub fn insert(&mut self, name: Name) -> Result<(), PersonaError> {
        if self.names.iter().any(|item| item.entity == name.entity) {
            return Err(PersonaError::Conflict);
        }
        self.names.push(name);
        Ok(())
    }

    pub fn relocate(&mut self, entity: &[u8; 16], endpoint: u32) -> Result<(), PersonaError> {
        let name = self.names.iter_mut().find(|item| item.entity == *entity).ok_or(PersonaError::NotFound)?;
        name.endpoint = endpoint;
        name.generation = name.generation.saturating_add(1);
        Ok(())
    }

    pub fn resolve(&self, entity: &[u8; 16], may_see_private: bool) -> Result<&Name, PersonaError> {
        match self.names.iter().find(|item| item.entity == *entity) {
            Some(name) if name.private_listing && !may_see_private => Err(PersonaError::NotFound),
            Some(name) => Ok(name),
            None => Err(PersonaError::NotFound),
        }
    }
}
