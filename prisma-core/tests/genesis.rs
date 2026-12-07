use std::fs;
use std::time::Instant;

use prisma_core::seal::Class;
use prisma_core::{write_atomic, Container, Error, TestSubject, APPEND, READ};
use serde::Serialize;

fn password() -> &'static [u8] {
    b"genesis-test-password"
}

fn owner() -> TestSubject {
    TestSubject::new("owner")
}

#[test]
fn partitions_rights_recovery_and_raw_bytes() {
    let dir = std::env::temp_dir().join(format!("prisma-genesis-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("sample.prsm");
    let mut container = Container::create_kdf_policy(
        &path,
        password(),
        prisma_core::seal::KDF_TEST_ONLY,
        prisma_core::seal::OpenPolicy::TEST,
    )
    .unwrap();

    let samples: [(&str, &[u8]); 6] = [
        ("note.txt", b"fact\n"),
        ("note.md", b"# decision\n"),
        ("note.json", br#"{"ok":true}"#),
        ("note.jsonl", b"{\"n\":1}\n"),
        ("lib.rs", b"fn main() {}\n"),
        ("blob.bin", &[0x25, 0x50, 0x44, 0x46, 0xff, 0x00, 0x89, 0x50, 0x4e, 0x47]),
    ];
    let mut public_id = [0u8; 16];
    for (name, bytes) in samples {
        public_id = container.import_raw(&owner(), "public", name, bytes).unwrap();
        let got = container.read(&owner(), "public", public_id).unwrap();
        assert_eq!(got, bytes);
    }

    let secret = b"private-partition";
    let private_id = container.import_raw(&owner(), "private", "secret.txt", secret).unwrap();
    let restricted = container
        .import_raw(&owner(), "restricted", "team.txt", b"restricted")
        .unwrap();
    assert_eq!(container.read(&owner(), "private", private_id).unwrap(), secret);
    assert_eq!(
        container.read(&owner(), "restricted", restricted).unwrap(),
        b"restricted"
    );

    container
        .grant(&owner(), "reader", "private", READ)
        .unwrap();
    container
        .grant(&owner(), "appender", "public", APPEND)
        .unwrap();
    let reader = TestSubject::new("reader");
    assert_eq!(container.read(&reader, "private", private_id).unwrap(), secret);
    assert_eq!(
        container.update_raw(&reader, "private", private_id, "secret.txt", b"nope"),
        Err(Error::Denied)
    );
    let appender = TestSubject::new("appender");
    assert_eq!(
        container.import_raw(&appender, "public", "new.txt", b"x"),
        Err(Error::Denied)
    );
    container
        .append_raw(&appender, "public", public_id, b"fact\nplus\n")
        .unwrap();
    assert_eq!(
        container.read(&owner(), "public", public_id).unwrap(),
        b"fact\nplus\n"
    );
    assert_eq!(
        container.update_raw(&appender, "public", public_id, "renamed.txt", b"no"),
        Err(Error::Denied)
    );

    let renamed = container
        .update_raw(&owner(), "public", public_id, "renamed.txt", b"fact\nplus\n")
        .unwrap();
    assert_ne!(renamed, [0u8; 32]);
    assert_eq!(
        container.read(&owner(), "public", public_id).unwrap(),
        b"fact\nplus\n"
    );

    let copy = container
        .import_raw(&owner(), "public", "copy.txt", b"fact\nplus\n")
        .unwrap();
    assert_ne!(copy, public_id);

    let outsider = TestSubject::new("outsider");
    assert_eq!(
        container.read(&outsider, "private", private_id),
        Err(Error::Denied)
    );
    assert_eq!(
        Container::open_policy(&path, b"wrong-password", prisma_core::seal::OpenPolicy::TEST).err(),
        Some(Error::Integrity)
    );
    assert!(matches!(
        Container::open(&path, password()).err(),
        Some(Error::Unsupported(_))
    ));

    let mut forged = fs::read(&path).unwrap();
    let last = forged.len() - 40;
    forged[last] ^= 0x5a;
    fs::write(&path, &forged).unwrap();
    assert!(Container::open(&path, password()).is_err());
    prisma_core::container::recover_policy(&path, password(), prisma_core::seal::OpenPolicy::TEST).unwrap();
    let restored = Container::open_policy(&path, password(), prisma_core::seal::OpenPolicy::TEST).unwrap();
    assert_eq!(restored.read(&owner(), "private", private_id).unwrap(), secret);

    let mut first = Container::open_policy(&path, password(), prisma_core::seal::OpenPolicy::TEST).unwrap();
    let mut second = Container::open_policy(&path, password(), prisma_core::seal::OpenPolicy::TEST).unwrap();
    first
        .import_raw(&owner(), "public", "one.txt", b"one")
        .unwrap();
    assert_eq!(
        second.import_raw(&owner(), "public", "two.txt", b"two"),
        Err(Error::Conflict)
    );

    let info = Container::inspect(&path).unwrap();
    assert_eq!(info.adapter, "test-not-vid");
    assert!(!info.integrity_checked);
    assert!(info.public_names.iter().any(|n| n == "renamed.txt"));

    assert_eq!(
        Class::parse("sovereign"),
        Err(Error::Unsupported("L3 Sovereign is not implemented"))
    );
    assert_eq!(
        Class::parse("sealed"),
        Err(Error::Unsupported("L4 Sealed is not implemented"))
    );

    let big = dir.join("too-big.bin");
    write_atomic(&big, b"original", None).unwrap();
    assert_eq!(write_atomic(&big, b"replacement-that-is-longer", Some(4)), Err(Error::DiskFull));
    assert_eq!(fs::read(&big).unwrap(), b"original");

    let mut hostile = [0u8; 64];
    for seed in 0..200u8 {
        for (i, byte) in hostile.iter_mut().enumerate() {
            *byte = seed.wrapping_mul(17).wrapping_add(i as u8);
        }
        let _ = prisma_core::pbe::decode_exact(&hostile);
    }
    let _ = dir;
}

#[test]
fn encoding_size_against_common_containers() {
    #[derive(Serialize)]
    struct Sample {
        name: String,
        n: u64,
        ok: bool,
    }
    let sample = Sample {
        name: "prisma".into(),
        n: 300,
        ok: true,
    };
    let value = prisma_core::pbe::map(vec![
        ("n", prisma_core::Value::Uint(300)),
        ("name", prisma_core::Value::Text("prisma".into())),
        ("ok", prisma_core::Value::Bool(true)),
    ])
    .unwrap();
    let pbe = prisma_core::pbe::encode(&value).unwrap();
    let json = serde_json::to_vec(&sample).unwrap();
    let mut cbor = Vec::new();
    ciborium::into_writer(&sample, &mut cbor).unwrap();
    let msgpack = rmp_serde::to_vec_named(&sample).unwrap();
    let mut cursor = std::io::Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut cursor);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        zip.start_file("sample.json", opts).unwrap();
        std::io::Write::write_all(&mut zip, &json).unwrap();
        zip.finish().unwrap();
    }
    let zip_len = cursor.get_ref().len();
    let started = Instant::now();
    for _ in 0..1000 {
        let encoded = prisma_core::pbe::encode(&value).unwrap();
        let _ = prisma_core::pbe::decode_exact(&encoded).unwrap();
    }
    let elapsed = started.elapsed();
    eprintln!(
        "sizes pbe={} json={} cbor={} msgpack={} zip={} pbe_1000_roundtrips_us={}",
        pbe.len(),
        json.len(),
        cbor.len(),
        msgpack.len(),
        zip_len,
        elapsed.as_micros()
    );
    assert!(pbe.len() < json.len());
}

#[test]
fn portable_container_opens_on_the_host() {
    let files = [
        prisma_core::portable::Input {
            partition: "public",
            name: "public.txt",
            bytes: b"public-fact",
        },
        prisma_core::portable::Input {
            partition: "private",
            name: "private.txt",
            bytes: b"private-fact",
        },
    ];
    let mut counter = 1u8;
    let built = prisma_core::portable::create(
        b"guest-prisma-pw",
        &files,
        prisma_core::seal::KDF_TEST_ONLY,
        prisma_core::seal::OpenPolicy::TEST,
        &mut |buf| {
        for byte in buf {
            *byte = counter;
            counter = counter.wrapping_add(17);
        }
        Ok(())
    })
    .unwrap();
    let bytes = &built.container;
    let path = std::env::temp_dir().join(format!("prisma-portable-{}.prsm", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    std::fs::write(format!("{}.auth", path.display()), &built.auth).unwrap();
    let container = Container::open_policy(&path, b"guest-prisma-pw", prisma_core::seal::OpenPolicy::TEST).unwrap();
    container.verify().unwrap();
    assert!(Container::open(&path, b"guest-prisma-pw").is_err());
    assert_eq!(
        prisma_core::portable::read_named(
            bytes,
            b"guest-prisma-pw",
            "owner",
            "private",
            "private.txt",
            prisma_core::seal::OpenPolicy::TEST,
            &built.auth,
        )
        .unwrap(),
        b"private-fact"
    );
    assert_eq!(
        prisma_core::portable::read_named(
            bytes,
            b"guest-prisma-pw",
            "outsider",
            "private",
            "private.txt",
            prisma_core::seal::OpenPolicy::TEST,
            &built.auth,
        ),
        Err(Error::Denied)
    );
    let _ = std::fs::remove_file(&path);
}
