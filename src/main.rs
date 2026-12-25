#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS curated software catalog CLI (`sigmaos-mintinstall`).

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_mintinstall_lib::{
    parse_catalog, plan_action, search_catalog, validate_safe_path, MintInstallError,
    PackageBackend,
};

const DEFAULT_CATALOG: &str = "\
sigmaos-office|SigmaOS Office Suite|deb|office|2.4.0|true|Offline-first office productivity suite\n\
org.sigmaos.MediaPlayer|SigmaOS Media Player|flatpak|multimedia|1.8.2|true|Sandboxed hardware-accelerated media player\n\
sigmaos-terminal|SigmaOS Terminal|deb|system|1.3.0|true|Lightweight Wayland-native terminal emulator\n";

fn print_usage() {
    println!(
        "sigmaos-mintinstall — SigmaOS curated software catalog frontend\n\
         \n\
         USAGE:\n\
         \tsigmaos-mintinstall [--json] [--dry-run|--apply] [--catalog <path>] <COMMAND> [ARGS]\n\
         \n\
         COMMANDS:\n\
         \tsearch [query] [--category <cat>] [--backend deb|flatpak]\n\
         \tshow <id>\n\
         \tinstall <id> [--audit-log <path>]\n\
         \tremove <id> [--audit-log <path>]\n\
         \t--help"
    );
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == flag {
            return Some(args[i + 1].clone());
        }
        i += 1;
    }
    None
}

fn run(args: &[String]) -> Result<String, MintInstallError> {
    let mut json_mode = false;
    let mut dry_run = true;
    let mut catalog_path: Option<PathBuf> = None;
    let mut pos: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json_mode = true,
            "--dry-run" => dry_run = true,
            "--apply" => dry_run = false,
            "--catalog" if i + 1 < args.len() => {
                let p = PathBuf::from(&args[i + 1]);
                validate_safe_path(&p)?;
                catalog_path = Some(p);
                i += 1;
            }
            "-h" | "--help" => {
                print_usage();
                return Ok(String::new());
            }
            _ => pos.push(args[i].clone()),
        }
        i += 1;
    }

    if pos.is_empty() {
        print_usage();
        return Ok(String::new());
    }

    let raw_catalog = if let Some(p) = catalog_path {
        fs::read_to_string(&p).map_err(|e| MintInstallError::Io(e.to_string()))?
    } else {
        DEFAULT_CATALOG.to_string()
    };
    let entries = parse_catalog(&raw_catalog)?;

    let cmd = pos[0].as_str();
    let rest = &pos[1..];

    match cmd {
        "search" => {
            let cat = flag_value(rest, "--category");
            let backend = match flag_value(rest, "--backend") {
                Some(b) => Some(PackageBackend::parse(&b)?),
                None => None,
            };
            let query = rest
                .first()
                .filter(|s| !s.starts_with("--"))
                .map(String::as_str);
            let found = search_catalog(&entries, query, cat.as_deref(), backend);
            if json_mode {
                let items: Vec<String> = found
                    .iter()
                    .map(|e| {
                        format!(
                            "{{\"id\":\"{}\",\"name\":\"{}\",\"backend\":\"{}\",\"verified\":{}}}",
                            json_escape(&e.id),
                            json_escape(&e.name),
                            e.backend.as_str(),
                            e.verified
                        )
                    })
                    .collect();
                Ok(format!("{{\"results\":[{}]}}", items.join(",")))
            } else {
                Ok(found
                    .iter()
                    .map(|e| {
                        format!(
                            "{} [{}] ({}) - {}",
                            e.id,
                            e.backend.as_str(),
                            e.version,
                            e.summary
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
        }
        "show" => {
            let id = rest
                .first()
                .ok_or_else(|| MintInstallError::InvalidId("missing <id>".into()))?;
            let entry = entries
                .iter()
                .find(|e| e.id == id.trim())
                .ok_or_else(|| MintInstallError::NotFound(id.clone()))?;
            if json_mode {
                Ok(format!(
                    "{{\"id\":\"{}\",\"name\":\"{}\",\"backend\":\"{}\",\"category\":\"{}\",\"version\":\"{}\",\"verified\":{}}}",
                    json_escape(&entry.id),
                    json_escape(&entry.name),
                    entry.backend.as_str(),
                    json_escape(&entry.category),
                    json_escape(&entry.version),
                    entry.verified
                ))
            } else {
                Ok(format!(
                    "ID: {}\nName: {}\nBackend: {}\nCategory: {}\nVersion: {}\nVerified: {}\nSummary: {}",
                    entry.id,
                    entry.name,
                    entry.backend.as_str(),
                    entry.category,
                    entry.version,
                    entry.verified,
                    entry.summary
                ))
            }
        }
        "install" | "remove" => {
            let id = rest
                .first()
                .ok_or_else(|| MintInstallError::InvalidId("missing <id>".into()))?;
            let audit = flag_value(rest, "--audit-log").map(PathBuf::from);
            let plan = plan_action(&entries, id, cmd == "install", dry_run, audit.as_deref())?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"action\":\"{}\",\"id\":\"{}\",\"backend\":\"{}\",\"dry_run\":{},\"command\":\"{}\"}}",
                    plan.action,
                    json_escape(&plan.id),
                    plan.backend.as_str(),
                    plan.dry_run,
                    json_escape(&plan.command.join(" "))
                ))
            } else {
                Ok(format!(
                    "{} {} ({}, dry_run={}): {}",
                    plan.action,
                    plan.id,
                    plan.backend.as_str(),
                    plan.dry_run,
                    plan.command.join(" ")
                ))
            }
        }
        other => Err(MintInstallError::CatalogParse(format!(
            "unknown subcommand '{other}'"
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
