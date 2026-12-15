#![forbid(unsafe_code)]
//! sigmaos-agile — CLI over the Agile entity store.
//!
//! Commands per entity (sprint (Sprint), story (Story)):
//!   <entity> add <id> [field ...] | list | get <id> | count
//!   stats
//!
//! Store: `--store PATH`, `$SIGMAOS_AGILE_STORE`, else
//! `$XDG_STATE_HOME/sigmaos/agile.db`.

use agile::{Agile, Sprint, Story};
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-agile: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-agile [--store PATH] <command>\n\
         \n\
         commands:\n         \x20 sprint add <id> [fields...] | list | get <id> | count\n\
         \x20 story add <id> [fields...] | list | get <id> | count\n\
\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn store_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_AGILE_STORE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/agile.db"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/agile.db"))
        })
        .unwrap_or_else(|| PathBuf::from("agile.db"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--store" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--store requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn arg_at(args: &[String], i: usize) -> &str {
    args.get(i).map(String::as_str).unwrap_or("")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match store_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let mut mgr = match Agile::load_from(&path) {
        Ok(m) => m,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let (cmd, rest) = match rest.split_first() {
        Some((c, sub)) => (c.as_str(), sub),
        None => usage(),
    };

    let mut dirty = false;
    match cmd {
        "sprint" => match rest.first().map(String::as_str) {
            Some("add") => {
                if rest.len() < 2 {
                    usage();
                }
                if let Err(err) = mgr.add_sprint(Sprint {
                    id: arg_at(rest, 1).to_string(),
                    name: arg_at(rest, 2).to_string(),
                    duration: arg_at(rest, 3).to_string(),
                }) {
                    return fail(err);
                }
                dirty = true;
            }
            Some("list") => {
                for item in mgr.sprint_items() {
                    println!(
                        "{}",
                        [item.id.as_str(), item.name.as_str(), item.duration.as_str()].join("\t")
                    );
                }
            }
            Some("get") => {
                let id = match rest.get(1) {
                    Some(i) => i,
                    None => usage(),
                };
                match mgr.get_sprint(id) {
                    Some(item) => println!(
                        "{}",
                        [item.id.as_str(), item.name.as_str(), item.duration.as_str()].join("\t")
                    ),
                    None => return fail(format!("no sprint {id:?}")),
                }
            }
            Some("count") => println!("{}", mgr.sprint_items().count()),
            _ => usage(),
        },
        "story" => match rest.first().map(String::as_str) {
            Some("add") => {
                if rest.len() < 2 {
                    usage();
                }
                mgr.add_story(Story {
                    id: arg_at(rest, 1).to_string(),
                    sprint_id: arg_at(rest, 2).to_string(),
                    title: arg_at(rest, 3).to_string(),
                });
                dirty = true;
            }
            Some("list") => {
                for item in mgr.story_items() {
                    println!(
                        "{}",
                        [
                            item.id.as_str(),
                            item.sprint_id.as_str(),
                            item.title.as_str()
                        ]
                        .join("\t")
                    );
                }
            }
            Some("get") => {
                let id = match rest.get(1) {
                    Some(i) => i,
                    None => usage(),
                };
                match mgr.get_story(id) {
                    Some(item) => println!(
                        "{}",
                        [
                            item.id.as_str(),
                            item.sprint_id.as_str(),
                            item.title.as_str()
                        ]
                        .join("\t")
                    ),
                    None => return fail(format!("no story {id:?}")),
                }
            }
            Some("count") => println!("{}", mgr.story_items().count()),
            _ => usage(),
        },
        "stats" => {
            println!("sprint: {}", mgr.sprint_items().count());
            println!("story: {}", mgr.story_items().count());
        }
        _ => usage(),
    }

    if dirty {
        if let Err(e) = mgr.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    ExitCode::SUCCESS
}
