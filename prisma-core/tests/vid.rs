use std::vec::Vec;

use prisma_core::{access, Error, Grant, VidKey, VidRegistry, ADMIN, READ};

fn grant(subject: &str, rights: u32) -> Grant {
    Grant {
        subject: subject.into(),
        partition: "private".into(),
        rights,
    }
}

#[test]
fn possession_is_required_and_revocation_closes_later_use() {
    let key = VidKey::generate().unwrap();
    let public = key.public_key();
    let mut registry = VidRegistry::default();
    let id = registry.enroll(&public, "owner").unwrap();
    let challenge = [7u8; 16];
    let signature = key.sign(&challenge, 3, "private", "read", "owner").unwrap();
    let grants = [grant("owner", ADMIN)];
    registry
        .authorize(&grants, &id, &signature, &challenge, 3, "private", "read", READ)
        .unwrap();

    let wrong = VidKey::generate().unwrap();
    let forged = wrong.sign(&challenge, 3, "private", "read", "owner").unwrap();
    assert_eq!(
        registry.authorize(&grants, &id, &forged, &challenge, 3, "private", "read", READ),
        Err(Error::Identity)
    );
    assert_eq!(
        registry.authorize(&grants, &id, &signature, &challenge, 4, "private", "read", READ),
        Err(Error::Identity)
    );

    registry.revoke(&id).unwrap();
    assert_eq!(
        registry.authorize(&grants, &id, &signature, &challenge, 3, "private", "read", READ),
        Err(Error::Identity)
    );
    let mut expected = Vec::new();
    expected.extend_from_slice(&id);
    expected.extend_from_slice(&public);
    expected.push(1);
    expected.extend_from_slice(&5u32.to_le_bytes());
    expected.extend_from_slice(b"owner");
    assert_eq!(registry.export_public(), expected);
}

#[test]
fn a_valid_proof_does_not_add_rights() {
    let key = VidKey::generate().unwrap();
    let mut registry = VidRegistry::default();
    let id = registry.enroll(&key.public_key(), "reader").unwrap();
    let challenge = [9u8; 16];
    let signature = key.sign(&challenge, 1, "private", "read", "reader").unwrap();
    let grants = [grant("reader", READ)];
    assert_eq!(
        registry.authorize(&grants, &id, &signature, &challenge, 1, "private", "write", READ),
        Err(Error::Identity)
    );
    assert_eq!(
        registry.authorize(&grants, &id, &signature, &challenge, 1, "private", "read", access::WRITE),
        Err(Error::Denied)
    );
}
