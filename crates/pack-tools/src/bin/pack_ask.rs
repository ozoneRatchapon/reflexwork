//! `pack-ask <site-dir> <questions.txt> [--report out.md] [--today YYYY-MM-DD]`: ask an agency's built site the questions people really
//! sent (one per line, pasted from the inbox / LINE). Contact details are masked first (`pack_tools::ask::scrub`); the report holds
//! the masked questions only, with what kind of answer each got and from which entry. Names are not masked: check before sharing.
//! `<site-dir>` is what `scripts/new_agency.mjs <pack-dir> <site-dir> [--draft]` built. Exit codes: 0 done, 1 unreadable input, 2 bad arguments.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pack_tools::ask::{for_engine, markdown, outcome, questions, Outcome};
use pack_tools::dates::{civil_from_days, parse_ymd, today};
use pack_tools::golden::{case, manual, state};
use serde_json::Value;

const USAGE: &str = "usage: pack-ask <site-dir> <questions.txt> [--report out.md] [--today YYYY-MM-DD]";

fn main() -> ExitCode {
    let (mut report, mut day, mut paths) = (None, None, Vec::new());
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--report" => match args.next() {
                Some(p) => report = Some(PathBuf::from(p)),
                None => return usage("--report needs a file"),
            },
            "--today" => match args.next().filter(|d| parse_ymd(d).is_some()) {
                Some(d) => day = Some(d),
                None => return usage("--today needs a day as YYYY-MM-DD"),
            },
            flag if flag.starts_with("--") => return usage(&format!("unknown flag {flag}")),
            _ => paths.push(PathBuf::from(arg)),
        }
    }
    let [site, qfile] = paths.as_slice() else {
        return usage("give the built site folder and the questions file");
    };
    let day = day.unwrap_or_else(|| civil_from_days(today()));
    match run(site, qfile, report.as_deref(), &day) {
        Ok(msg) => {
            println!("{msg}");
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("pack-ask: {msg}");
            ExitCode::from(1)
        }
    }
}

fn usage(msg: &str) -> ExitCode {
    eprintln!("pack-ask: {msg}\n{USAGE}");
    ExitCode::from(2)
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn read_json(path: &Path) -> Result<Value, String> {
    serde_json::from_str(&read(path)?).map_err(|e| format!("{}: {e}", path.display()))
}

fn run(site: &Path, qfile: &Path, report: Option<&Path>, day: &str) -> Result<String, String> {
    let Value::Array(index) = read_json(&site.join("knowledge-index.json"))? else {
        return Err(format!("{}: not a JSON list of entries", site.join("knowledge-index.json").display()));
    };
    let agency = read_json(&site.join("agency.json"))?;
    if let Some(vocab) = agency.get("vocab").filter(|v| !v.is_null()) {
        reflex_wasm::route::vocab::install(&vocab.to_string())?;
    }
    let qs = questions(&read(qfile)?);
    if qs.is_empty() {
        return Err(format!("{}: no questions (one per line)", qfile.display()));
    }
    let manual = manual(&index)?;
    let st = state(Some(&agency), day);
    // decided on the question without its mask words, recorded with them (the report never holds the raw text)
    let decide = |q: &String| -> Result<Value, String> {
        let mut c = case(&for_engine(q), &st, &manual)?;
        c["q"] = Value::String(q.clone());
        Ok(c)
    };
    let cases = qs.iter().map(decide).collect::<Result<Vec<_>, _>>()?;
    let count = |o: Outcome| cases.iter().filter(|c| outcome(c) == o).count();
    let summary = [Outcome::Answered, Outcome::Offered, Outcome::NotFound, Outcome::Other]
        .map(|o| format!("{} {}", count(o), o.label()))
        .join(", ");
    let name = agency["name"].as_str().unwrap_or("");
    if let Some(path) = report {
        std::fs::write(path, markdown(name, day, &index, &cases)).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let wrote = report.map(|p| format!("; report: {}", p.display())).unwrap_or_default();
    Ok(format!("{} questions on {day}: {summary}{wrote}", cases.len()))
}
