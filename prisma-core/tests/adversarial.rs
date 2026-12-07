use prisma_core::portable::{self, Input};
use prisma_core::seal::{OpenPolicy, KDF_DEPLOY_CANDIDATE, KDF_TEST_ONLY};
use prisma_core::{Container, Error, TestSubject, APPEND, READ};

fn fill(buf: &mut [u8]) -> prisma_core::Result<()> {
    static mut N: u8 = 9;
    for byte in buf {
        unsafe {
            *byte = N;
            N = N.wrapping_add(3);
        }
    }
    Ok(())
}

fn sample() -> portable::Built {
    portable::create(
        b"pw",
        &[
            Input { partition: "public", name: "a.txt", bytes: b"pub" },
            Input { partition: "private", name: "b.txt", bytes: b"sec" },
            Input { partition: "restricted", name: "c.txt", bytes: b"team" },
        ],
        KDF_TEST_ONLY,
        OpenPolicy::TEST,
        &mut fill,
    )
    .unwrap()
}

#[test]
fn rejects_test_kdf_without_explicit_policy_and_unknown_id() {
    let built = sample();
    let bytes = &built.container;
    assert!(matches!(
        portable::read_named(bytes, b"pw", "owner", "private", "b.txt", OpenPolicy::DEPLOY, &built.auth),
        Err(Error::Unsupported(_))
    ));
    assert!(matches!(portable::header_kdf(&[0, 0, 0, 0, 1, 0, 9, 9]), Err(_)));
    let mut unknown = bytes.clone();
    unknown[6] = 9;
    unknown[7] = 0;
    assert!(matches!(
        portable::read_named(&unknown, b"pw", "owner", "public", "a.txt", OpenPolicy::TEST, &built.auth),
        Err(Error::Unsupported(_))
    ));
}

#[test]
fn tamper_wrong_key_and_rights() {
    let built = sample();
    let bytes = &built.container;
    assert!(portable::read_named(bytes, b"nope", "owner", "private", "b.txt", OpenPolicy::TEST, &built.auth).is_err());
    assert_eq!(
        portable::read_named(bytes, b"pw", "outsider", "private", "b.txt", OpenPolicy::TEST, &built.auth),
        Err(Error::Denied)
    );
    let mut flipped = bytes.clone();
    let i = flipped.len() / 2;
    flipped[i] ^= 0x5a;
    assert!(portable::read_named(&flipped, b"pw", "owner", "private", "b.txt", OpenPolicy::TEST, &built.auth).is_err());
    assert_eq!(
        portable::read_named(bytes, b"pw", "owner", "restricted", "c.txt", OpenPolicy::TEST, &built.auth).unwrap(),
        b"team"
    );
}

#[test]
fn append_does_not_grant_rename_and_revoke_hides_new_reads() {
    let dir = std::env::temp_dir().join(format!("prisma-adv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("box.prsm");
    let mut container = Container::create_kdf_policy(&path, b"pw", KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let id = container.import_raw(&TestSubject::new("owner"), "public", "n.txt", b"v1").unwrap();
    container.grant(&TestSubject::new("owner"), "reader", "public", READ).unwrap();
    container.grant(&TestSubject::new("owner"), "adder", "public", APPEND).unwrap();
    let reader = TestSubject::new("reader");
    let adder = TestSubject::new("adder");
    assert_eq!(container.read(&reader, "public", id).unwrap(), b"v1");
    assert_eq!(container.update_raw(&reader, "public", id, "renamed", b"v2"), Err(Error::Denied));
    container.append_raw(&adder, "public", id, b"v2").unwrap();
    assert_eq!(container.read(&reader, "public", id).unwrap(), b"v2");
    assert_eq!(container.update_raw(&adder, "public", id, "renamed", b"v3"), Err(Error::Denied));
    let disclosed = container.read(&reader, "public", id).unwrap();
    container.revoke(&TestSubject::new("owner"), "reader", "public", READ).unwrap();
    assert_eq!(container.read(&reader, "public", id), Err(Error::Denied));
    assert_eq!(disclosed, b"v2");
}

#[test]
fn deploy_candidate_roundtrip_and_class_refusal() {
    let path = std::env::temp_dir().join(format!("prisma-deploy-{}.prsm", std::process::id()));
    let mut container = Container::create(&path, b"deploy-pw").unwrap();
    let id = container
        .import_raw(&TestSubject::new("owner"), "private", "d.txt", b"deploy")
        .unwrap();
    let opened = Container::open(&path, b"deploy-pw").unwrap();
    assert_eq!(opened.read(&TestSubject::new("owner"), "private", id).unwrap(), b"deploy");
    assert!(matches!(
        prisma_core::seal::kdf_params(99),
        Err(Error::Unsupported(_))
    ));
    assert_eq!(prisma_core::seal::kdf_params(KDF_DEPLOY_CANDIDATE).unwrap().m_kib, 19 * 1024);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn hostile_parser_inputs_do_not_panic() {
    assert_eq!(
        prisma_core::pbe::decode_exact(&[0x03, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x02]),
        Err(Error::Overflow)
    );
    let mut deep = vec![0x00u8];
    for _ in 0..40 {
        let mut wrapped = vec![0x06, 0x01];
        wrapped.extend_from_slice(&deep);
        deep = wrapped;
    }
    assert_eq!(prisma_core::pbe::decode_exact(&deep), Err(Error::Depth));
    assert!(prisma_core::pbe::decode_exact(&[0x05, 0x80, 0x80, 0x80, 0x80, 0x10]).is_err());
    let mut junk = [0u8; 128];
    for seed in 0..400u16 {
        for (i, byte) in junk.iter_mut().enumerate() {
            *byte = (seed as u8).wrapping_mul(13).wrapping_add(i as u8);
        }
        let _ = prisma_core::pbe::decode_exact(&junk);
        let _ = portable::read_named(&junk, b"x", "owner", "public", "a", OpenPolicy::TEST, b"");
    }
}
