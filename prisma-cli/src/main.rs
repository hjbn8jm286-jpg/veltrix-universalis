use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use prisma_core::circulatio::TransferManifest;
use prisma_core::seal::{OpenPolicy, KDF_DEPLOY_CANDIDATE, KDF_TEST_ONLY};
use prisma_core::{
    recover_policy, Container, TestSubject, APPEND, READ, STAGE, STAGE_VERSION, WIRE_VERSION,
    WRITE,
};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("prisma: {err}");
            ExitCode::from(1)
        }
    }
}

fn run(args: &[String]) -> prisma_core::Result<()> {
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    match cmd {
        "create" => {
            let path = need(args, "--out")?;
            let password = need(args, "--password")?;
            let kdf = kdf_of(args)?;
            let policy = policy_of(args);
            if kdf == KDF_TEST_ONLY && !policy.allow_test_kdf {
                return Err(prisma_core::Error::Unsupported("TEST_ONLY kdf refused"));
            }
            Container::create_kdf_policy(Path::new(&path), password.as_bytes(), kdf, policy)?;
            println!("created {path} kdf={kdf}");
        }
        "inspect" => {
            let path = need(args, "--container")?;
            let info = Container::inspect(Path::new(&path))?;
            println!(
                "adapter={} generation={} integrity=unchecked public={}",
                info.adapter,
                info.generation,
                info.public_names.join(",")
            );
        }
        "verify" => {
            let path = need(args, "--container")?;
            let password = need(args, "--password")?;
            let container = Container::open_policy(Path::new(&path), password.as_bytes(), policy_of(args))?;
            container.verify()?;
            println!("verified generation={}", container.generation());
        }
        "import" => {
            let mut container = open_mut(args)?;
            let partition = need(args, "--partition")?;
            let input = need(args, "--input")?;
            let bytes = fs::read(&input).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            let name = Path::new(&input)
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or(prisma_core::Error::BadLength)?;
            let id = container.import_raw(&owner(), &partition, name, &bytes)?;
            println!("imported {}", hex(&id));
        }
        "export" => {
            let container = Container::open_policy(
                Path::new(&need(args, "--container")?),
                need(args, "--password")?.as_bytes(),
                policy_of(args),
            )?;
            let partition = need(args, "--partition")?;
            let id = parse_hex16(&need(args, "--id")?)?;
            let output = need(args, "--output")?;
            let subject = subject_of(args);
            let bytes = container.read(&subject, &partition, id)?;
            fs::write(&output, &bytes).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            println!("exported {output} bytes={}", bytes.len());
        }
        "read-name" => {
            let container = Container::open_policy(
                Path::new(&need(args, "--container")?),
                need(args, "--password")?.as_bytes(),
                policy_of(args),
            )?;
            let body = container.read_named(
                &subject_of(args),
                &need(args, "--partition")?,
                &need(args, "--name")?,
            )?;
            let output = need(args, "--output")?;
            fs::write(&output, &body).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            println!("bytes={}", body.len());
        }
        "read" => {
            let container = Container::open_policy(
                Path::new(&need(args, "--container")?),
                need(args, "--password")?.as_bytes(),
                policy_of(args),
            )?;
            let id = parse_hex16(&need(args, "--id")?)?;
            let bytes = container.read(&subject_of(args), &need(args, "--partition")?, id)?;
            println!("bytes={}", bytes.len());
        }
        "append" => {
            let mut container = open_mut(args)?;
            let id = parse_hex16(&need(args, "--id")?)?;
            let bytes = fs::read(need(args, "--input")?).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            let rev = container.append_raw(&subject_of(args), &need(args, "--partition")?, id, &bytes)?;
            println!("appended {}", hex32(&rev));
        }
        "update" => {
            let mut container = open_mut(args)?;
            let id = parse_hex16(&need(args, "--id")?)?;
            let bytes = fs::read(need(args, "--input")?).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            let name = need(args, "--name")?;
            let rev = container.update_raw(&subject_of(args), &need(args, "--partition")?, id, &name, &bytes)?;
            println!("updated {}", hex32(&rev));
        }
        "grant" => {
            let mut container = open_mut(args)?;
            let rights = parse_rights(&need(args, "--rights")?)?;
            container.grant(&owner(), &need(args, "--subject")?, &need(args, "--partition")?, rights)?;
            println!("granted");
        }
        "partition" => {
            let class = need(args, "--class")?;
            match class.as_str() {
                "public" | "private" | "restricted" => {
                    println!("partition class {class} is created with `prisma create`");
                }
                "sovereign" | "sealed" => {
                    return Err(prisma_core::Error::Unsupported(
                        "L3 Sovereign and L4 Sealed are not implemented",
                    ));
                }
                _ => return Err(prisma_core::Error::Unsupported("unknown partition class")),
            }
        }
        "recover" => {
            let path = need(args, "--container")?;
            let password = need(args, "--password")?;
            recover_policy(Path::new(&path), password.as_bytes(), policy_of(args))?;
            println!("recovered {path}");
        }
        "probe-format" => {
            let input = need(args, "--input")?;
            let bytes = fs::read(&input).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            let (id, caps) = prisma_core::universalis::probe(&input, &bytes)?;
            println!(
                "format={} wrap={} parse={:?} export={:?} roundtrip={:?}",
                id.as_str(),
                caps.wrap,
                caps.parse,
                caps.export,
                caps.roundtrip
            );
        }
        "convert-format" => {
            let input = need(args, "--input")?;
            let bytes = fs::read(&input).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            let from = prisma_core::universalis::detect(&input, &bytes)?;
            let to_name = need(args, "--to")?;
            let to = parse_format(&to_name)?;
            let conv = prisma_core::universalis::convert(from, to, &bytes)?;
            let output = need(args, "--output")?;
            fs::write(&output, &conv.bytes).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            println!(
                "converted {} -> {} bytes={} losses={} reversible={}",
                from.as_str(),
                to.as_str(),
                conv.bytes.len(),
                conv.losses.len(),
                conv.reversible
            );
            for loss in &conv.losses {
                println!("loss: {loss}");
            }
        }
        "stage" => {
            println!(
                "stage={STAGE} version={STAGE_VERSION} wire={WIRE_VERSION} bridge_required={}",
                prisma_core::circulatio::local_open_requires_bridge()
            );
        }
        "roles" => {
            let container = Container::open_policy(
                Path::new(&need(args, "--container")?),
                need(args, "--password")?.as_bytes(),
                policy_of(args),
            )?;
            let subject = subject_of(args);
            for part in ["public", "private", "restricted"] {
                println!("{part}={}", container.role_on(&subject, part));
            }
        }
        "ls" => {
            let container = Container::open_policy(
                Path::new(&need(args, "--container")?),
                need(args, "--password")?.as_bytes(),
                policy_of(args),
            )?;
            let subject = subject_of(args);
            let partition = need(args, "--partition")?;
            for entry in container.object_index(&subject, &partition)? {
                println!(
                    "{} kind={} name={} rev={}",
                    hex(&entry.object_id),
                    entry.kind,
                    entry.name,
                    hex32(&entry.revision_id)
                );
            }
        }
        "revoke" => {
            let mut container = open_mut(args)?;
            let rights = parse_rights(&need(args, "--rights")?)?;
            container.revoke(
                &owner(),
                &need(args, "--subject")?,
                &need(args, "--partition")?,
                rights,
            )?;
            println!("revoked");
        }
        "require-hwm" => {
            let mut container = open_mut(args)?;
            container.enable_require_highwater()?;
            println!("require_highwater=true");
        }
        "import-cas" => {
            let mut container = open_mut(args)?;
            let partition = need(args, "--partition")?;
            let input = need(args, "--input")?;
            let bytes = fs::read(&input).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            let name = Path::new(&input)
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or(prisma_core::Error::BadLength)?;
            let chunk = flag(args, "--chunk")
                .and_then(|s| s.parse().ok())
                .unwrap_or(prisma_core::chunk::DEFAULT_CHUNK_SIZE);
            let id = container.import_cas(&owner(), &partition, name, &bytes, chunk)?;
            println!("imported_cas {}", hex(&id));
        }
        "stream" => {
            let container = Container::open_policy(
                Path::new(&need(args, "--container")?),
                need(args, "--password")?.as_bytes(),
                policy_of(args),
            )?;
            let id = parse_hex16(&need(args, "--id")?)?;
            let offset: u64 = flag(args, "--offset")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            let len: usize = flag(args, "--len")
                .and_then(|s| s.parse().ok())
                .unwrap_or(65536);
            let bytes = container.read_cas_range(
                &subject_of(args),
                &need(args, "--partition")?,
                id,
                offset,
                len,
            )?;
            if let Some(output) = flag(args, "--output") {
                fs::write(&output, &bytes).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
                println!("streamed {output} bytes={}", bytes.len());
            } else {
                println!("bytes={}", bytes.len());
            }
        }
        "vista" => {
            // Sovereign reader summary: granted partitions + object names only.
            let container = Container::open_policy(
                Path::new(&need(args, "--container")?),
                need(args, "--password")?.as_bytes(),
                policy_of(args),
            )?;
            let subject = subject_of(args);
            println!(
                "subject={} generation={} auth_generation={} require_hwm={}",
                subject.name,
                container.generation(),
                container.auth_generation(),
                container.require_highwater()
            );
            for part in container.partition_index(&subject)? {
                println!(
                    "partition={} encrypted={} objects≈{}",
                    part.partition_id, part.encrypted, part.object_count
                );
                if let Ok(objs) = container.object_index(&subject, &part.partition_id) {
                    for o in objs {
                        println!("  {} kind={} name={}", hex(&o.object_id), o.kind, o.name);
                    }
                }
            }
        }
        "patch-cas" => {
            let mut container = open_mut(args)?;
            let id = parse_hex16(&need(args, "--id")?)?;
            let bytes =
                fs::read(need(args, "--input")?).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            let chunk = flag(args, "--chunk")
                .and_then(|s| s.parse().ok())
                .unwrap_or(prisma_core::chunk::DEFAULT_CHUNK_SIZE);
            let plan = container.patch_cas(
                &subject_of(args),
                &need(args, "--partition")?,
                id,
                &bytes,
                chunk,
            )?;
            println!(
                "patched reused={} rewritten={} bytes_rewritten={}",
                plan.reused_chunks, plan.rewritten_chunks, plan.bytes_rewritten
            );
        }
        "export-cas-package" => {
            let container = Container::open_policy(
                Path::new(&need(args, "--container")?),
                need(args, "--password")?.as_bytes(),
                policy_of(args),
            )?;
            let id = parse_hex16(&need(args, "--id")?)?;
            let pkg = container.export_cas_package(
                &subject_of(args),
                &need(args, "--partition")?,
                id,
            )?;
            let out = need(args, "--output")?;
            fs::write(&out, pkg.encode()?).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            println!("package {out} chunks={}", pkg.chunks.len());
        }
        "project" => {
            let container = Container::open_policy(
                Path::new(&need(args, "--container")?),
                need(args, "--password")?.as_bytes(),
                policy_of(args),
            )?;
            let view = container.project(&subject_of(args))?;
            for part in view.partitions {
                println!(
                    "partition={} objects={}",
                    part.partition_id,
                    part.objects.len()
                );
                for obj in part.objects {
                    println!("  {} bytes={}", obj.name, obj.body.len());
                }
            }
        }
        "blind-append" => {
            let mut container = open_mut(args)?;
            let id = parse_hex16(&need(args, "--id")?)?;
            let bytes =
                fs::read(need(args, "--input")?).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            let receipt =
                container.blind_append(&subject_of(args), &need(args, "--partition")?, id, &bytes)?;
            println!(
                "blind_ok rev={} hash={}",
                hex32(&receipt.revision_id),
                hex32(&receipt.content_hash)
            );
        }
        "propose" => {
            let mut container = open_mut(args)?;
            let id = parse_hex16(&need(args, "--id")?)?;
            let base = parse_hex32(&need(args, "--base")?)?;
            let bytes =
                fs::read(need(args, "--input")?).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            let reason = flag(args, "--reason").unwrap_or_default();
            let proposal = container.propose(
                &subject_of(args),
                &need(args, "--partition")?,
                id,
                base,
                &bytes,
                &reason,
                b"",
            )?;
            println!("proposal {}", hex(&proposal));
        }
        "transfer-manifest" => {
            let container = Container::open_policy(
                Path::new(&need(args, "--container")?),
                need(args, "--password")?.as_bytes(),
                policy_of(args),
            )?;
            let id = parse_hex16(&need(args, "--id")?)?;
            let partition = need(args, "--partition")?;
            let subject = subject_of(args);
            let body = container.read(&subject, &partition, id)?;
            let entry = container
                .object_index(&subject, &partition)?
                .into_iter()
                .find(|e| e.object_id == id)
                .ok_or(prisma_core::Error::NotFound)?;
            let chunk = flag(args, "--chunk")
                .and_then(|s| s.parse().ok())
                .unwrap_or_else(prisma_core::circulatio::default_chunk_size);
            let manifest =
                TransferManifest::from_payload(id, entry.revision_id, &partition, &body, chunk)?;
            let out = need(args, "--output")?;
            fs::write(&out, manifest.encode()?).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            println!(
                "manifest {} chunks={} total={}",
                out,
                manifest.chunk_hashes.len(),
                manifest.total_len
            );
        }
        _ => {
            eprintln!(
                "usage: prisma create|inspect|verify|import|import-cas|export|export-cas-package|ls|vista|stream|patch-cas|probe-format|convert-format|partition|grant|revoke|require-hwm|read|append|update|recover|stage|roles|project|blind-append|propose|transfer-manifest"
            );
            return Err(prisma_core::Error::Unsupported("command"));
        }
    }
    Ok(())
}

fn open_mut(args: &[String]) -> prisma_core::Result<Container> {
    Container::open_policy(
        Path::new(&need(args, "--container")?),
        need(args, "--password")?.as_bytes(),
        policy_of(args),
    )
}

fn policy_of(args: &[String]) -> OpenPolicy {
    if args.iter().any(|a| a == "--allow-test-kdf") {
        OpenPolicy::TEST
    } else {
        OpenPolicy::DEPLOY
    }
}

fn kdf_of(args: &[String]) -> prisma_core::Result<u16> {
    match flag(args, "--kdf").as_deref() {
        None => Ok(KDF_DEPLOY_CANDIDATE),
        Some("deploy") => Ok(KDF_DEPLOY_CANDIDATE),
        Some("test-only") => Ok(KDF_TEST_ONLY),
        _ => Err(prisma_core::Error::Unsupported("kdf")),
    }
}

fn parse_format(name: &str) -> prisma_core::Result<prisma_core::universalis::FormatId> {
    prisma_core::universalis::FormatId::all()
        .iter()
        .copied()
        .find(|id| id.as_str() == name)
        .ok_or(prisma_core::Error::Unsupported("format"))
}

fn owner() -> TestSubject {
    TestSubject::new("owner")
}

fn subject_of(args: &[String]) -> TestSubject {
    TestSubject::new(flag(args, "--subject").unwrap_or_else(|| "owner".into()))
}

fn need(args: &[String], flag_name: &str) -> prisma_core::Result<String> {
    flag(args, flag_name).ok_or(prisma_core::Error::BadLength)
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn parse_rights(text: &str) -> prisma_core::Result<u32> {
    let mut rights = 0;
    for part in text.split(',') {
        rights |= match part {
            "read" => READ,
            "append" => APPEND,
            "write" => WRITE,
            other => return Err(prisma_core::Error::Unsupported(if other.is_empty() { "rights" } else { "rights" })),
        };
    }
    if rights == 0 {
        return Err(prisma_core::Error::Denied);
    }
    Ok(rights)
}

fn parse_hex16(text: &str) -> prisma_core::Result<[u8; 16]> {
    let bytes = decode_hex(text)?;
    if bytes.len() != 16 {
        return Err(prisma_core::Error::BadLength);
    }
    let mut id = [0u8; 16];
    id.copy_from_slice(&bytes);
    Ok(id)
}

fn parse_hex32(text: &str) -> prisma_core::Result<[u8; 32]> {
    let bytes = decode_hex(text)?;
    if bytes.len() != 32 {
        return Err(prisma_core::Error::BadLength);
    }
    let mut id = [0u8; 32];
    id.copy_from_slice(&bytes);
    Ok(id)
}

fn decode_hex(text: &str) -> prisma_core::Result<Vec<u8>> {
    if text.len() % 2 != 0 {
        return Err(prisma_core::Error::BadLength);
    }
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let hi = hex_val(bytes[i])?;
        let lo = hex_val(bytes[i + 1])?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Ok(out)
}

fn hex_val(b: u8) -> prisma_core::Result<u8> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(prisma_core::Error::BadLength),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn hex32(bytes: &[u8; 32]) -> String {
    hex(bytes)
}
