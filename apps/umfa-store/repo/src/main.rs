//! The part of the Software Store that runs as root, started with pkexec, which
//! asks for the password. It does two things:
//!     umfa-store-repo add <name> <address> <suite> <components>   (key on stdin)
//!     umfa-store-repo remove <name>

use std::io::Read;
use std::path::Path;
use std::process::{Command, ExitCode};
use umfa_store_repo::{delete, write, Repository, KEY_LIMIT};

fn run(args: &[String]) -> Result<(), String> {
    let root = Path::new("/");
    match args {
        [action, name, address, suite, components] if action == "add" => {
            let mut key = Vec::new();
            std::io::stdin().take(KEY_LIMIT as u64 + 1).read_to_end(&mut key).map_err(|e| e.to_string())?;
            let repo = Repository {
                name: name.clone(),
                address: address.clone(),
                suite: suite.clone(),
                components: components.split_whitespace().map(String::from).collect(),
            };
            write(root, &repo, &key)?;
            read_it(&repo.name).inspect_err(|_| {
                let _ = delete(root, &repo.name);
            })
        }
        [action, name] if action == "remove" => delete(root, name),
        _ => Err("usage: umfa-store-repo add <name> <address> <suite> <components> | remove <name>".into()),
    }
}

/// Reads the new source's list, so a wrong address or key is found out now
fn read_it(name: &str) -> Result<(), String> {
    let done = Command::new("/usr/bin/apt-get")
        .env_clear()
        .env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
        .args(["update", "--error-on=any"])
        .arg(format!("-oDir::Etc::sourcelist=sources.list.d/umfa-{name}.sources"))
        .args(["-oDir::Etc::sourceparts=-", "-oAPT::Get::List-Cleanup=0"])
        .output()
        .map_err(|e| format!("Could not run apt-get: {e}"))?;
    if done.status.success() {
        return Ok(());
    }
    Err("Nothing could be read from that source. Check the address, distribution and key.".into())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
