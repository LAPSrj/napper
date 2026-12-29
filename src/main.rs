mod manifest;
mod protocol;
mod server;
mod sys;
mod watch;

use manifest::{Manifest, Source};
use std::ffi::OsString;
use std::process::exit;

const USAGE: &str = "\
Usage:
  napper <manifest.json>         serve the tools listed in a file
  napper -- <command> [args...]  serve the tools listed in a command's output

Options, before either form:
  --client-pid <pid>             the client's process ID, when a program between
                                 them started napper";

fn main() {
    let mut args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let mut client_pid = None;
    if args.first().is_some_and(|a| a == "--client-pid") {
        client_pid = args.get(1).and_then(|a| a.to_str()).and_then(|a| a.parse::<u32>().ok());
        if client_pid.is_none() {
            eprintln!("napper: --client-pid needs a process ID\n\n{USAGE}");
            exit(2);
        }
        args.drain(..2);
    }
    let source = match args.first().and_then(|a| a.to_str()) {
        Some("--version") => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Some("--help" | "-h") => {
            println!("{USAGE}");
            return;
        }
        Some("--") if args.len() > 1 => {
            let mut words = args[1..].iter().map(|a| a.to_string_lossy().into_owned());
            Source::Command(words.next().unwrap(), words.collect())
        }
        _ if args.len() == 1 && args[0] != "--" => Source::File(args[0].clone()),
        _ => {
            eprintln!("{USAGE}");
            exit(2);
        }
    };
    let client_pid = client_pid.unwrap_or_else(sys::client_pid);
    sys::tie_children_to_this_process();
    let result = Manifest::load(&source, client_pid)
        .and_then(|m| server::Server::new(source, m, client_pid).map_err(|e| e.to_string()))
        .and_then(|mut s| s.run().map_err(|e| e.to_string()));
    if let Err(e) = result {
        eprintln!("napper: {e}");
        exit(1);
    }
}
