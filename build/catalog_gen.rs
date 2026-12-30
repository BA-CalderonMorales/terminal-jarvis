#[path = "catalog_enums.rs"]
mod enums;
#[path = "catalog_parse.rs"]
mod parse;
#[path = "catalog_validate.rs"]
mod validate;

use enums::{
    map_cap, map_effect, map_env_mode, map_evidence, map_interaction, map_support, opt_lit, HEADER,
};
use parse::{opt_str, parse_file, req_bool, req_list, req_str};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const CAP_ORDER: [&str; 9] = [
    "download", "update", "headless", "version", "stats", "models", "security", "yolo", "ui",
];

pub fn emit(root: &Path, out_path: &Path) -> io::Result<()> {
    let mut out = File::create(out_path)?;
    out.write_all(HEADER.as_bytes())?;
    if root.is_dir() {
        let mut dirs: Vec<PathBuf> = fs::read_dir(root)?
            .map(|e| e.map(|e| e.path()))
            .collect::<io::Result<Vec<_>>>()?
            .into_iter()
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        for dir in dirs {
            emit_harness(&mut out, &dir)?;
        }
    }
    writeln!(out, "];")
}

fn emit_harness(out: &mut File, dir: &Path) -> io::Result<()> {
    let meta_path = dir.join("index.toml");
    println!("cargo:rerun-if-changed={}", meta_path.display());
    let meta = parse_file(&meta_path);
    validate::check_harness_keys(&meta_path, &meta);
    let sunset = match (
        opt_str(&meta, "sunset_at"),
        opt_str(&meta, "sunset_note"),
        opt_str(&meta, "sunset_replaced_by"),
    ) {
        (Some(at), Some(note), repl) => {
            validate::validate_sunset(&meta_path, &at, &note);
            format!(
                "Some(RawSunset {{ at: {at:?}, note: {note:?}, replaced_by: {} }})",
                opt_lit(repl.as_deref())
            )
        }
        (None, None, None) => "None".to_string(),
        _ => panic!("invalid sunset fields in {}", meta_path.display()),
    };
    let (name, disp) = (req_str(&meta, "name"), req_str(&meta, "display"));
    let (desc, bin) = (req_str(&meta, "description"), req_str(&meta, "binary"));
    let mode = map_env_mode(&req_str(&meta, "env_mode"));
    let env = req_list(&meta, "env");
    writeln!(out, "    RawHarness {{")?;
    writeln!(
        out,
        "        name: {name:?}, display: {disp:?}, description: {desc:?}, binary: {bin:?},"
    )?;
    writeln!(out, "        env_mode: {mode}, env: &{env:?},")?;
    writeln!(out, "        capabilities: &[")?;
    for cap in CAP_ORDER {
        emit_cap(out, dir, cap)?;
    }
    writeln!(out, "        ],\n        sunset: {sunset},\n    }},")
}

fn emit_cap(out: &mut File, dir: &Path, cap: &str) -> io::Result<()> {
    let p = dir.join(cap).join("index.toml");
    println!("cargo:rerun-if-changed={}", p.display());
    let f = parse_file(&p);
    validate::check_plan_keys(&p, &f);
    let uc = opt_str(&f, "uninstall_command");
    let uninstall = match (uc, f.contains_key("uninstall_args")) {
        (Some(cmd), true) if cap == "download" => format!(
            "Some(RawCmd {{ command: {cmd:?}, args: &{:?} }})",
            req_list(&f, "uninstall_args")
        ),
        (Some(_), true) => panic!("uninstall keys belong only on download in {}", p.display()),
        (None, false) => "None".to_string(),
        _ => panic!("invalid uninstall pair in {}", p.display()),
    };
    let pkg = opt_lit(opt_str(&f, "package").as_deref());
    writeln!(
        out,
        "            RawCap {{ cap: {}, summary: {:?}, command: RawCmd {{ command: {:?}, args: &{:?} }}, support: {}, evidence: {}, effect: {}, network: {}, interaction: {}, platforms: &{:?}, executable: {:?}, source: {:?}, verified_at: {:?}, package: {pkg}, uninstall: {uninstall} }},",
        map_cap(cap), req_str(&f, "summary"), req_str(&f, "command"), req_list(&f, "args"),
        map_support(&req_str(&f, "support")), map_evidence(&req_str(&f, "evidence")),
        map_effect(&req_str(&f, "effect")), req_bool(&f, "network"),
        map_interaction(&req_str(&f, "interaction")), req_list(&f, "platforms"),
        req_str(&f, "executable"), req_str(&f, "source"), req_str(&f, "verified_at"),
    )
}
