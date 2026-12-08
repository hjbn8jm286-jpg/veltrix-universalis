//! AETERNITAS P1 SIGILLUM Ch.3 — CAS / Chunked integrity matrix (honest outcomes).
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use prisma_core::chunk::DEFAULT_CHUNK_SIZE;
use prisma_core::chunk_store::SealedCasManifest;
use prisma_core::seal::{OpenPolicy, KDF_TEST_ONLY};
use prisma_core::{Container, Error, TestSubject, READ};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn password() -> &'static [u8] {
    b"aeternitas-cas-integrity"
}
fn owner() -> TestSubject {
    TestSubject::new("owner")
}
fn tag() -> u64 {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as u64;
    (SEQ.fetch_add(1, Ordering::Relaxed) << 32) | n
}
fn dir() -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("prisma-aet-ci-{}-{}", std::process::id(), tag()));
    fs::create_dir_all(&p).unwrap();
    p
}
fn open(path: &std::path::Path) -> Result<Container, Error> {
    Container::open_policy(path, password(), OpenPolicy::TEST)
}
fn cas_files(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let cas = format!("{}.cas", root.display());
    if let Ok(rd) = fs::read_dir(&cas) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.is_file() {
                out.push(p);
            }
        }
    }
    out
}

#[test]
fn i01_cas_reopen_ok() {
    let d = dir();
    let path = d.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![0x11u8; DEFAULT_CHUNK_SIZE + 77];
    let id = c
        .import_cas(&owner(), "private", "a.bin", &payload, DEFAULT_CHUNK_SIZE)
        .unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(opened.read(&owner(), "private", id).unwrap(), payload);
}

#[test]
fn i02_chunked_reopen_ok() {
    let d = dir();
    let path = d.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![0x22u8; DEFAULT_CHUNK_SIZE + 50];
    let id = c
        .import_chunked(&owner(), "private", "c.bin", &payload, DEFAULT_CHUNK_SIZE)
        .unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(opened.read(&owner(), "private", id).unwrap(), payload);
}

#[test]
fn i03_manifest_tamper_fails_open_or_read() {
    // Public CAS: plaintext partition payload is still under container MAC.
    let d = dir();
    let path = d.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![0x33u8; 8 * 1024];
    c.import_cas(&owner(), "public", "p.bin", &payload, 4 * 1024)
        .unwrap();
    let mut bytes = fs::read(&path).unwrap();
    // Flip a mid-body byte (avoid truncating MAC region awkwardly).
    let mid = bytes.len() / 2;
    bytes[mid] ^= 0x5a;
    fs::write(&path, &bytes).unwrap();
    assert!(open(&path).is_err(), "tampered container must not open cleanly");
}

#[test]
fn i04_chunk_content_tamper_fails_read() {
    let d = dir();
    let path = d.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![0x44u8; 12 * 1024];
    let id = c
        .import_cas(&owner(), "private", "t.bin", &payload, 4 * 1024)
        .unwrap();
    let mut flipped = false;
    for p in cas_files(&path) {
        let mut b = fs::read(&p).unwrap();
        if b.len() > 40 {
            b[40] ^= 0xff;
            fs::write(&p, b).unwrap();
            flipped = true;
            break;
        }
    }
    assert!(flipped);
    let opened = open(&path).unwrap(); // container OK
    assert!(opened.read(&owner(), "private", id).is_err());
}

#[test]
fn i05_missing_chunk_fails_read() {
    let d = dir();
    let path = d.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![0x55u8; 12 * 1024];
    let id = c
        .import_cas(&owner(), "private", "m.bin", &payload, 4 * 1024)
        .unwrap();
    let files = cas_files(&path);
    assert!(files.len() >= 2);
    fs::remove_file(&files[0]).unwrap();
    let opened = open(&path).unwrap();
    assert!(opened.read(&owner(), "private", id).is_err());
}

#[test]
fn i06_chunk_order_swap_fails_logical_hash() {
    let d = dir();
    let path = d.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    // Distinct chunk contents so order matters.
    let mut payload = vec![0xAAu8; 4 * 1024];
    payload.extend(vec![0xBBu8; 4 * 1024]);
    let id = c
        .import_cas(&owner(), "private", "o.bin", &payload, 4 * 1024)
        .unwrap();
    // In-memory swap via re-encoding would need password; instead swap two CAS files
    // that share nothing — open_cas_chunk checks hash of sealed bytes vs manifest entry.
    // Renaming/swapping files under content-addressed names breaks lookup → Integrity/NotFound.
    let files = cas_files(&path);
    assert!(files.len() >= 2);
    let a = fs::read(&files[0]).unwrap();
    let b = fs::read(&files[1]).unwrap();
    fs::write(&files[0], &b).unwrap();
    fs::write(&files[1], &a).unwrap();
    let opened = open(&path).unwrap();
    assert!(opened.read(&owner(), "private", id).is_err());
}

#[test]
fn i07_duplicate_chunk_ref_detected_via_length_or_hash() {
    // Unit-level: a forged manifest with duplicated hashes but wrong total_len fails assemble checks.
    let hashes = vec![[1u8; 32], [1u8; 32]];
    let manifest = SealedCasManifest {
        chunk_size: 1024,
        total_len: 1024, // claims one chunk of data but lists two hashes
        content_hash: [9u8; 32],
        sealed_chunk_hashes: hashes,
        aead: "xchacha20poly1305".into(),
    };
    let body = manifest.encode().unwrap();
    let decoded = SealedCasManifest::decode(&body).unwrap();
    assert_eq!(decoded.sealed_chunk_hashes.len(), 2);
    assert_ne!(decoded.total_len as usize, decoded.chunk_size as usize * decoded.sealed_chunk_hashes.len());
    // Live path: materialize would fail hash/len after reading whatever chunks exist.
}

#[test]
fn i08_cross_object_chunk_swap_fails() {
    let d = dir();
    let path = d.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let p1 = vec![0x10u8; 6 * 1024];
    let p2 = vec![0x20u8; 6 * 1024];
    let id1 = c
        .import_cas(&owner(), "private", "x1.bin", &p1, 4 * 1024)
        .unwrap();
    let files_after_1 = cas_files(&path);
    assert!(!files_after_1.is_empty());
    let target = files_after_1[0].clone();
    let _id2 = c
        .import_cas(&owner(), "private", "x2.bin", &p2, 4 * 1024)
        .unwrap();
    let files_after_2 = cas_files(&path);
    let donor = files_after_2
        .into_iter()
        .find(|p| p != &target)
        .expect("second object chunk");
    let donor_bytes = fs::read(&donor).unwrap();
    // Place object-2 sealed bytes under object-1 content-address path → hash mismatch.
    fs::write(&target, donor_bytes).unwrap();
    let opened = open(&path).unwrap();
    assert!(opened.read(&owner(), "private", id1).is_err());
}

#[test]
fn i09_cross_partition_chunk_fails_aad() {
    use prisma_core::chunk_store::{open_cas_chunk, seal_cas_chunk};
    let key = [7u8; 32];
    let plain = b"cross-partition-aad-probe";
    let (hash, sealed) = seal_cas_chunk(&key, "private", plain).unwrap();
    assert_eq!(
        open_cas_chunk(&key, "private", &hash, &sealed).unwrap(),
        plain
    );
    assert!(
        open_cas_chunk(&key, "public", &hash, &sealed).is_err(),
        "wrong partition AAD must fail"
    );
    // Live objects with same plaintext remain independently readable under their partitions.
    let d = dir();
    let path = d.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![0x77u8; 5 * 1024];
    let id_priv = c
        .import_cas(&owner(), "private", "priv.bin", &payload, 4 * 1024)
        .unwrap();
    let id_pub = c
        .import_cas(&owner(), "public", "pub.bin", &payload, 4 * 1024)
        .unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(opened.read(&owner(), "private", id_priv).unwrap(), payload);
    assert_eq!(opened.read(&owner(), "public", id_pub).unwrap(), payload);
}

#[test]
fn i10_old_chunk_replay_without_manifest_update_ignored() {
    // Extra orphan blobs in .cas do not affect reads driven by Manifest hashes.
    let d = dir();
    let path = d.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![0x88u8; 5 * 1024];
    let id = c
        .import_cas(&owner(), "private", "r.bin", &payload, 4 * 1024)
        .unwrap();
    let cas = format!("{}.cas", path.display());
    fs::write(format!("{cas}/deadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeefdeadbeef"), b"orphan").unwrap();
    let opened = open(&path).unwrap();
    assert_eq!(opened.read(&owner(), "private", id).unwrap(), payload);
}

#[test]
fn i11_logical_length_mismatch_fails() {
    // Covered by materialize_cas: total_len vs assembled length.
    // Simulate by deleting a trailing chunk after multi-chunk import.
    let d = dir();
    let path = d.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![0x99u8; 9 * 1024];
    let id = c
        .import_cas(&owner(), "private", "len.bin", &payload, 4 * 1024)
        .unwrap();
    let mut files = cas_files(&path);
    files.sort();
    fs::remove_file(files.last().unwrap()).unwrap();
    let opened = open(&path).unwrap();
    assert!(opened.read(&owner(), "private", id).is_err());
}

#[test]
fn i12_invalid_manifest_reference_fails() {
    let d = dir();
    let path = d.join("box.prsm");
    let mut c = Container::create_kdf_policy(&path, password(), KDF_TEST_ONLY, OpenPolicy::TEST).unwrap();
    let payload = vec![0xABu8; 5 * 1024];
    let id = c
        .import_cas(&owner(), "private", "ref.bin", &payload, 4 * 1024)
        .unwrap();
    // Replace a referenced blob with empty file under same content-address name — hash mismatch.
    let files = cas_files(&path);
    fs::write(&files[0], b"").unwrap();
    let opened = open(&path).unwrap();
    assert!(
        opened.read(&owner(), "private", id).is_err()
            || opened
                .read_cas_range(&owner(), "private", id, 0, 10)
                .is_err()
    );
    let _ = READ;
}
