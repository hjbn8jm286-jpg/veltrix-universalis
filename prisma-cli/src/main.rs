use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use prisma_core::seal::{OpenPolicy, KDF_DEPLOY_CANDIDATE, KDF_TEST_ONLY};
use prisma_core::{recover_policy, Container, TestSubject, APPEND, READ, WRITE};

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
            let bytes = fs::read(need(args, "--container")?).map_err(|e| prisma_core::Error::Io(e.to_string()))?;
            let body = prisma_core::portable::read_named(
                &bytes,
                need(args, "--password")?.as_bytes(),
                &subject_of(args).name,
                &need(args, "--partition")?,
                &need(args, "--name")?,
                policy_of(args),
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
        _ => {
            eprintln!(
                "usage: prisma create|inspect|verify|import|export|partition|grant|read|append|update|recover"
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
