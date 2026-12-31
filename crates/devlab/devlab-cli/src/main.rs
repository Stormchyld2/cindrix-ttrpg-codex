//! Headless runner for the Dev Lab engine. The desktop app will call the same crates.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::{Args, Parser, Subcommand, ValueEnum};
use devlab_contracts::{ActionRequest, Event, Issue, Note};
use devlab_intelligence::{LocalServer, Provider, Scripted};
use devlab_knowledge::{Options, Profile, Vault};
use devlab_mechanics::formula::{Formula, Lookup, Val};
use devlab_mechanics::{Dice, Engine};
use devlab_storage::RunFolder;
use devlab_testing::session::{Session, describe};
use devlab_testing::{integrity, report};

#[derive(Parser)]
#[command(name = "devlab", version, about = "Playtest a Markdown ruleset")]
struct Cli {
    #[command(flatten)]
    reading: Reading,
    #[command(subcommand)]
    command: Command,
}

/// How to read the vault.
#[derive(Args)]
struct Reading {
    /// Authority profile (JSON) to use instead of a built-in one or the vault's own authority.json
    #[arg(long, global = true, value_name = "FILE")]
    authority: Option<PathBuf>,
    /// Folder of definitions, characters or scenarios kept outside the vault, repeatable
    #[arg(long = "with", global = true, value_name = "FOLDER")]
    layers: Vec<PathBuf>,
    /// Also read the definitions that ship with the program
    #[arg(long, global = true)]
    shipped: bool,
    /// Optional module to switch on, repeatable
    #[arg(long = "module", global = true, value_name = "NAME")]
    modules: Vec<String>,
}

#[derive(Subcommand)]
enum Command {
    /// Index a vault and list its problems (no AI)
    Check {
        vault: PathBuf,
        /// Most issues to list of each kind
        #[arg(long, default_value_t = 20)]
        limit: usize,
        /// Exit with 1 if there are issues
        #[arg(long)]
        strict: bool,
    },
    /// Find notes by keyword (no AI). Rules in force first, then reference material marked as such
    Search {
        vault: PathBuf,
        query: String,
        /// Rank everything together, including proposed, archived and superseded material, each marked as such
        #[arg(long)]
        history: bool,
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },
    /// List every note and section as CSV, with its authority and why it is or is not used (no AI)
    Authority { vault: PathBuf },
    /// List every section of rules in force as CSV, with the definitions that can run it (no AI)
    Coverage { vault: PathBuf },
    /// List every broken link as CSV (no AI)
    Links { vault: PathBuf },
    /// Show which mechanics an action calls for (no AI)
    Identify { vault: PathBuf, action: String },
    /// Evaluate a dice formula (no AI)
    Roll {
        formula: String,
        #[arg(long)]
        seed: Option<u64>,
    },
    /// Run one mechanic (no AI)
    Resolve {
        vault: PathBuf,
        mechanic: String,
        actor: String,
        #[arg(long, default_value = "")]
        target: String,
        /// NAME=VALUE, repeatable
        #[arg(long = "param", value_parser = pair)]
        params: Vec<(String, String)>,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long)]
        json: bool,
    },
    /// Run a scenario with the rules-as-written GM
    Play(Play),
}

#[derive(Args)]
struct Play {
    vault: PathBuf,
    scenario: String,
    /// "local" is a llama.cpp, Ollama or LM Studio server; "scripted" uses no AI
    #[arg(long, value_enum, default_value_t = Gm::Local)]
    gm: Gm,
    /// Address of the local model server
    #[arg(long, default_value = "http://127.0.0.1:8080/v1")]
    url: String,
    /// Model name, for servers that hold several
    #[arg(long, default_value = "default")]
    model: String,
    /// Allow a model server on another computer; vault text is sent to it
    #[arg(long)]
    allow_remote: bool,
    /// Decisions file for the scripted GM
    #[arg(long, required_if_eq("gm", "scripted"))]
    script: Option<PathBuf>,
    /// Type your own actions instead of using the scenario's
    #[arg(long)]
    interactive: bool,
    #[arg(long)]
    turns: Option<u32>,
    #[arg(long)]
    seed: Option<u64>,
    /// Folder for reports; must be outside the vault
    #[arg(long, default_value = "runs")]
    out: PathBuf,
}

#[derive(Clone, Copy, ValueEnum)]
enum Gm {
    Local,
    Scripted,
}

fn pair(s: &str) -> Result<(String, String), String> {
    s.split_once('=')
        .map(|(a, b)| (a.into(), b.into()))
        .ok_or("expected NAME=VALUE".into())
}

/// Seeds only need to differ between runs, and each one is printed so the run can be repeated.
fn seed_or_clock(seed: Option<u64>) -> u64 {
    seed.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64 % 1_000_000_000)
    })
}

fn open(path: &Path, reading: &Reading) -> Result<Vault, String> {
    let profile = reading
        .authority
        .as_ref()
        .map(|p| {
            let text = std::fs::read_to_string(p)
                .map_err(|e| format!("cannot read {}: {e}", p.display()))?;
            Profile::from_json(&text)
        })
        .transpose()?;
    let options = Options {
        profile,
        layers: reading.layers.clone(),
        modules: reading.modules.clone(),
        shipped: reading.shipped,
    };
    Vault::open_options(path, options)
        .map_err(|e| format!("cannot open the vault {}: {e}", path.display()))
}

struct NoValues;
impl Lookup for NoValues {
    fn get(&self, name: &str) -> Result<Val, String> {
        Err(format!("unknown value '{name}'"))
    }
}

fn cell(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.into()
    }
}

fn check(vault: &Vault, limit: usize, strict: bool) -> Result<bool, String> {
    println!(
        "{} notes, fingerprint {}",
        vault.book.notes.len(),
        vault.fingerprint
    );
    println!(
        "  {}",
        vault
            .counts()
            .iter()
            .map(|(k, n)| format!("{n} {k}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "  authority ({}): {}",
        vault.authority,
        vault
            .authority_counts()
            .iter()
            .map(|(a, n)| format!("{n} {a}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    if let Some(r) = &vault.revision {
        println!("  Git commit {r}; the fingerprint covers what was read, committed or not");
    }
    let engine = Engine::new(vault.book.clone(), Dice::seeded(0));
    let issues: Vec<Issue> = [vault.problems.clone(), integrity::check(&engine)].concat();
    let mut kinds: BTreeMap<&str, Vec<&Issue>> = BTreeMap::new();
    issues
        .iter()
        .for_each(|i| kinds.entry(&i.kind).or_default().push(i));
    for (kind, list) in kinds {
        println!("\n{kind} ({})", list.len());
        list.iter()
            .take(limit)
            .for_each(|i| println!("  {}: {}", i.location, i.detail));
        if list.len() > limit {
            println!(
                "  ... and {} more (raise --limit to see them)",
                list.len() - limit
            );
        }
    }
    println!("\nmechanical coverage: not proven");
    integrity::coverage_limits(&engine)
        .iter()
        .for_each(|l| println!("  {l}"));
    println!("\n{} issue(s)", issues.len());
    Ok(issues.is_empty() || !strict)
}

fn play(a: Play, reading: &Reading) -> Result<bool, String> {
    let vault = open(&a.vault, reading)?;
    let mut provider: Box<dyn Provider> = match (a.gm, &a.script) {
        (Gm::Scripted, Some(path)) => {
            let text = std::fs::read_to_string(path)
                .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
            Box::new(Scripted::from_json(&text)?)
        }
        _ => Box::new(LocalServer::new(&a.url, &a.model, a.allow_remote)?),
    };
    let label = vault.book.get(&a.scenario).map_or("run", |n| &n.id);
    let run = RunFolder::create(&a.out, &vault.root, label)
        .map_err(|e| format!("cannot create a run folder: {e}"))?;
    let run = RefCell::new(run);
    let events = RefCell::new(vec![]);
    let sink = |e: &Event| {
        run.borrow_mut().record(e)?;
        events.borrow_mut().push(e.clone());
        Ok(())
    };
    let seed = seed_or_clock(a.seed);
    let gm = provider.name();
    let checks = integrity::check(&Engine::new(vault.book.clone(), Dice::seeded(0)));
    let mut s = Session::new(
        &vault,
        &a.scenario,
        provider.as_mut(),
        seed,
        Dice::seeded(seed),
        Box::new(sink),
    )?;
    println!("{} (seed {seed}, GM {gm})\n\n{}\n", s.title(), s.scene());

    let limit = a.turns.unwrap_or(s.scenario.max_turns);
    let mut script = s.scenario.script.clone().into_iter();
    let mut input = io::stdin().lock().lines();
    let mut stopped = None;
    while s.turn < limit && s.ending.is_none() {
        let action = if a.interactive {
            print!("> ");
            io::stdout().flush().map_err(|e| e.to_string())?;
            match input.next() {
                Some(Ok(line)) => line.trim().to_string(),
                _ => break,
            }
        } else {
            let Some(next) = script.next() else { break };
            println!("> {next}");
            next
        };
        match action.to_lowercase().as_str() {
            "" => continue,
            "quit" | "exit" if a.interactive => break,
            _ => {}
        }
        match s.play(&action) {
            Ok(lines) => println!("{}\n", lines.join("\n")),
            Err(reason) => {
                eprintln!("Stopped: {reason}");
                stopped = Some(Event::Stopped {
                    turn: s.turn,
                    reason,
                });
                break;
            }
        }
    }
    drop(s);
    let (mut run, mut events) = (run.into_inner(), events.into_inner());
    let clean = stopped.is_none();
    if let Some(e) = stopped {
        run.record(&e).ok(); // the report still says so if the log itself is what failed
        events.push(e);
    }
    let path = run
        .write(
            "lab_report.md",
            &report::render(&events, &checks, &vault.problems),
        )
        .map_err(|e| format!("cannot write the report: {e}"))?;
    println!("Report: {}", path.display());
    Ok(clean)
}

fn run(cli: Cli) -> Result<bool, String> {
    let reading = &cli.reading;
    match cli.command {
        Command::Check {
            vault,
            limit,
            strict,
        } => check(&open(&vault, reading)?, limit, strict),
        Command::Search {
            vault,
            query,
            history,
            limit,
        } => {
            let vault = open(&vault, reading)?;
            let hits = if history {
                vault.search_history(&query, limit)
            } else {
                vault.search(&query, limit)
            };
            let show = |n: &&Note| {
                println!("[{}] {}  ({})", n.standing(), n.path, n.basis);
                if !n.withheld.is_empty() {
                    println!("    has parts that are not in force; they are not used as rules");
                }
            };
            hits.iter().for_each(show);
            println!("{} note(s)", hits.len());
            if !history {
                let more = vault.search_reference(&query, limit);
                if !more.is_empty() {
                    println!("\nReference material (not rules):");
                    more.iter().for_each(show);
                    println!("{} note(s)", more.len());
                }
            }
            Ok(true)
        }
        Command::Authority { vault } => {
            let vault = open(&vault, reading)?;
            println!("path,first_line,last_line,section,authority,used,basis");
            for n in &vault.book.notes {
                let mut rows = vec![(
                    1,
                    None,
                    "(whole note)",
                    n.authority,
                    n.active(),
                    n.basis.as_str(),
                )];
                // A section is used only if its note is too.
                rows.extend(n.passages.iter().map(|p| {
                    (
                        p.line,
                        Some(p.end),
                        p.heading.as_str(),
                        p.authority,
                        p.included && n.active(),
                        p.basis.as_str(),
                    )
                }));
                for (line, end, section, class, used, basis) in rows {
                    let row = [
                        n.path.clone(),
                        line.to_string(),
                        end.map(|e| e.to_string()).unwrap_or_default(),
                        section.into(),
                        class.to_string(),
                        if used { "yes" } else { "no" }.into(),
                        basis.into(),
                    ];
                    println!(
                        "{}",
                        row.iter().map(|c| cell(c)).collect::<Vec<_>>().join(",")
                    );
                }
            }
            Ok(true)
        }
        Command::Coverage { vault } => {
            let engine = Engine::new(open(&vault, reading)?.book, Dice::seeded(0));
            println!("path,line,section,authority,definitions");
            for s in integrity::rule_sections(&engine) {
                let row = [
                    s.path,
                    s.line.to_string(),
                    s.section,
                    s.authority.to_string(),
                    s.mapped_by.join("; "),
                ];
                println!(
                    "{}",
                    row.iter().map(|c| cell(c)).collect::<Vec<_>>().join(",")
                );
            }
            Ok(true)
        }
        Command::Links { vault } => {
            let vault = open(&vault, reading)?;
            println!(
                "source,source_authority,line,link,unresolved_target,classification,candidates"
            );
            for b in &vault.broken_links {
                let row = [
                    b.source.clone(),
                    b.source_authority.to_string(),
                    b.line.to_string(),
                    b.link.clone(),
                    b.target.clone(),
                    b.class.to_string(),
                    b.candidates.join("; "),
                ];
                println!(
                    "{}",
                    row.iter().map(|c| cell(c)).collect::<Vec<_>>().join(",")
                );
            }
            Ok(true)
        }
        Command::Identify { vault, action } => {
            let found = Engine::new(open(&vault, reading)?.book, Dice::seeded(0)).identify(&action);
            println!(
                "{}",
                serde_json::to_string_pretty(&found).map_err(|e| e.to_string())?
            );
            Ok(true)
        }
        Command::Roll { formula, seed } => {
            let seed = seed_or_clock(seed);
            let mut dice = Dice::seeded(seed);
            let total = Formula::parse(&formula)?.eval(&NoValues, Some(&mut dice))?;
            println!("{}", total.json());
            let shown: Vec<_> = dice
                .log
                .iter()
                .map(|d| format!("{} {:?}", d.dice, d.rolls))
                .collect();
            println!("dice: {} (seed {seed})", shown.join("; "));
            Ok(true)
        }
        Command::Resolve {
            vault,
            mechanic,
            actor,
            target,
            params,
            seed,
            json,
        } => {
            let seed = seed_or_clock(seed);
            let mut engine = Engine::new(open(&vault, reading)?.book, Dice::seeded(seed));
            let r = engine.resolve(ActionRequest {
                mechanic,
                actor,
                target,
                params: params.into_iter().collect(),
            });
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&r).map_err(|e| e.to_string())?
                );
            } else {
                println!("{} (seed {seed})", describe(&engine, &r));
                r.gaps.iter().for_each(|g| println!("[RULE GAP] {g}"));
            }
            Ok(true)
        }
        Command::Play(a) => play(a, reading),
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
