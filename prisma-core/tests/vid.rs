use std::vec::Vec;

use prisma_core::{access, Error, Grant, VidKey, VidRegistry, OWNER_RIGHTS, READ};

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
    let container = [1u8; 16];
    let challenge = [7u8; 16];
    let signature = key.sign(&container, &challenge, 3, "private", "read", "owner", 3).unwrap();
    let grants = [grant("owner", OWNER_RIGHTS)];
    registry
        .authorize(&grants, &id, &signature, &container, &challenge, 3, "private", "read", 3, READ)
        .unwrap();

    let wrong = VidKey::generate().unwrap();
    let forged = wrong.sign(&container, &challenge, 3, "private", "read", "owner", 3).unwrap();
    assert_eq!(
        registry.authorize(&grants, &id, &forged, &container, &challenge, 3, "private", "read", 3, READ),
        Err(Error::Identity)
    );
    let other = [2u8; 16];
    assert_eq!(
        registry.authorize(&grants, &id, &signature, &other, &challenge, 3, "private", "read", 3, READ),
        Err(Error::Identity)
    );
    assert_eq!(
        registry.authorize(&grants, &id, &signature, &container, &challenge, 4, "private", "read", 4, READ),
        Err(Error::Identity)
    );

    registry.revoke(&id).unwrap();
    assert_eq!(
        registry.authorize(&grants, &id, &signature, &container, &challenge, 3, "private", "read", 3, READ),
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
    let container = [9u8; 16];
    let challenge = [9u8; 16];
    let signature = key.sign(&container, &challenge, 1, "private", "read", "reader", 1).unwrap();
    let grants = [grant("reader", READ)];
    assert_eq!(
        registry.authorize(&grants, &id, &signature, &container, &challenge, 1, "private", "write", 1, READ),
        Err(Error::Identity)
    );
    assert_eq!(
        registry.authorize(&grants, &id, &signature, &container, &challenge, 1, "private", "read", 1, access::WRITE),
        Err(Error::Denied)
    );
}
