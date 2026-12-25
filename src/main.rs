//! `blinkengraphs` on Linux: the shared commands, with no background app to ask, so `status` and
//! `watch` measure for themselves (ADR 0001).

mod measure;

use cli::{Cmd, config_file, render, settings_text, status_json};
use measure::{MEASURE, Measurement};
use std::{
    io::{IsTerminal, Write},
    thread,
};

const USAGE: &str = "\
usage: blinkengraphs [command]

  (none)                      this version and help
  status [--json]             measure for a few seconds, then say what is wrong, if anything
  watch [--json] [--every S]  status, measured on and printed every S seconds (default 1) until
                              Ctrl+C
  set --KEY=VALUE ... [--reset=KEY ...]
                              change settings by dotted key (`get` lists them), such as
                              --groups.0.enabled=true, in ~/.config/blinkengraphs/config.toml
  get [KEY ...] [--json]      every setting, or the ones named
  probe [URL ...] [--view graph|hops|both] [--columns LIST] [--interval 1s] [--window 60s]
        [--memory 24h] [--log FILE] [--log-format csv|jsonl] [--count N] [--plain | --json]
                              round trips graphed live, and the hops to each. A Probe is a URL:
                              icmp://host, tcp://host:port, dns://host, dns://system or an
                              http(s):// URL; a bare host is icmp://host. With none, [cli.probe]
                              probes in config.toml, else Diagnostics' and the Probe Groups'.
                              Keys: a add, d remove, Tab view, g graph, h hops, c columns,
                              p pause, q quit. --log appends every reply and hop, after
                              replaying the file's last --memory. Piped, the same records go
                              to stdout; --plain prints lines and a report
  version                     this command line's version
  help                        this text";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (word, rest) = match args.split_first() {
        Some((w, rest)) => (w.as_str(), rest),
        None => ("", args.as_slice()),
    };
    let r = match word {
        "" => write_out(&format!("blinkengraphs {}\n\n{USAGE}\n", model::VERSION)),
        "help" | "--help" | "-h" => write_out(&format!("{USAGE}\n")),
        "version" | "--version" | "-V" => write_out(&format!("blinkengraphs {}\n", model::VERSION)),
        // A `blinkengraphs` elsewhere has these, so say why this one doesn't.
        "start" | "restart" | "quit" => Err(
            "there is no background app on Linux; `status` and `watch` measure as they run".into(),
        ),
        "update" => Err(
            "this command line doesn't update itself; download a newer one from \
             https://github.com/reconbot/blinkengraphs-linux/releases"
                .into(),
        ),
        _ => match Cmd::parse(word, rest) {
            Some(Ok(cmd)) => run(cmd),
            Some(Err(e)) => usage(&e),
            None => usage(&format!("unknown command {word}")),
        },
    };
    if let Err(e) = r {
        eprintln!("blinkengraphs: {e}");
        std::process::exit(1);
    }
}

fn usage(e: &str) -> ! {
    eprintln!("{e}\n\n{USAGE}");
    std::process::exit(2);
}

fn run(cmd: Cmd) -> Result<(), String> {
    let path = config::dir().join("config.toml");
    match cmd {
        Cmd::Status { json } => {
            let config = config_file(&path)?;
            let live = std::io::stderr().is_terminal();
            if live {
                eprint!("Measuring for about {} seconds…", MEASURE.as_secs());
            }
            let m = Measurement::start(config);
            let status = m.settled();
            if live {
                // Back to the start of the line, and erase it.
                eprint!("\r\x1b[K");
            }
            write_out(&text(&status, json))
        }
        Cmd::Watch { json, every } => {
            let m = Measurement::start(config_file(&path)?);
            let live = !json && std::io::stdout().is_terminal();
            loop {
                thread::sleep(every);
                let text = text(&m.status(), json);
                write_out(&if live {
                    // Home and clear, then redraw in place.
                    format!("\x1b[H\x1b[2J{text}")
                } else if json {
                    text
                } else {
                    format!("\n{text}")
                })?;
            }
        }
        Cmd::Set { set, reset } => {
            let next = config_file(&path)?.with(&set, &reset)?;
            next.save(&path)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            println!("Saved to {}.", path.display());
            Ok(())
        }
        Cmd::Get { keys, json } => write_out(&settings_text(&config_file(&path)?, &keys, json)?),
        Cmd::Probe(o) => {
            if let Some(why) = probe::icmp_blocked() {
                eprintln!("blinkengraphs: {why}");
            }
            cli::probing::run(o)
        }
        // Nothing records History on Linux yet, so these name the file they looked for.
        Cmd::Export(e) => cli::data::export(&e),
        Cmd::Series { query, json } => cli::data::series(&query, json),
    }
}

fn text(s: &ipc::Status, json: bool) -> String {
    if json {
        status_json(s) + "\n"
    } else {
        render(s)
    }
}

/// Prints, ending quietly when the reader went away, as `| head` does.
fn write_out(text: &str) -> Result<(), String> {
    let mut out = std::io::stdout().lock();
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => std::process::exit(0),
        r => r.map_err(|e| e.to_string()),
    }
}
