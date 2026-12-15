//! Starting programs: one left to itself, and one whose output is read as it appears.

use std::io::{BufRead, BufReader};
use std::os::fd::OwnedFd;
use std::process::{Command, Stdio};

pub use crate::toolkit::common::run::*;

/// Fire and forget; false if it could not start. A program already open that is started again is handed a pass to come forward with.
pub fn spawn(argv: &[&str]) -> bool {
    let program = argv.first().and_then(|p| find(p));
    let Some(program) = program else {
        eprintln!("trindle-welcome: could not run {}: not found", argv.first().unwrap_or(&""));
        return false;
    };
    let args: Vec<String> = argv[1..].iter().map(|a| a.to_string()).collect();
    vouched(move |token: Option<String>| {
        let mut command = Command::new(&program);
        command.args(&args).stdout(Stdio::null()).stderr(Stdio::null());
        if let Some(token) = token {
            command.env("XDG_ACTIVATION_TOKEN", token);
        }
        match command.spawn() {
            Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
            Err(e) => eprintln!("trindle-welcome: could not run {}: {e}", program.display()),
        }
    });
    true
}

/// Where the system's own programs are. PATH is not asked: it can name a folder of the person's first.
const SYSTEM: [&str; 2] = ["/usr/bin", "/usr/sbin"];

/// The program's full path: as given, or found in the system's folders.
pub fn find(program: &str) -> Option<std::path::PathBuf> {
    if program.contains('/') {
        return Some(program.into()).filter(|p: &std::path::PathBuf| p.is_file());
    }
    SYSTEM.iter().map(|d| std::path::Path::new(d).join(program)).find(|p| p.is_file())
}

/// Flatpak and most programs write a line at a time only to a terminal; this makes them write each line as it comes.
pub fn line_by_line<'a>(argv: &[&'a str]) -> Vec<&'a str> {
    let mut out = vec!["stdbuf", "-oL"];
    out.extend_from_slice(argv);
    out
}

enum Heard {
    Line(String),
    Ended(bool),
}

/// Runs it and reads its output line by line as it appears, what it prints and what it complains in the order written; `done` is told whether it succeeded.
pub fn stream(argv: &[&str], on_line: impl Fn(&str) + 'static, done: impl FnOnce(bool) + 'static) {
    let mut done = Some(done);
    let id = wait_for(Box::new(move |v| match v.downcast::<Heard>().map(|h| *h) {
        Ok(Heard::Line(line)) => {
            on_line(&line);
            true
        }
        Ok(Heard::Ended(ok)) => {
            if let Some(done) = done.take() {
                done(ok);
            }
            false
        }
        Err(_) => false,
    }));
    let Some((mut child, out)) = merged(argv) else {
        answer(id, Box::new(Heard::Ended(false)));
        return;
    };
    std::thread::spawn(move || {
        let mut lines = BufReader::new(std::fs::File::from(out));
        let mut line = Vec::new();
        while matches!(lines.read_until(b'\n', &mut line), Ok(n) if n > 0) {
            let text = String::from_utf8_lossy(&line).trim_end_matches(['\n', '\r']).to_string();
            if !text.is_empty() {
                answer(id, Box::new(Heard::Line(text)));
            }
            line.clear();
        }
        let ok = child.wait().is_ok_and(|s| s.success());
        answer(id, Box::new(Heard::Ended(ok)));
    });
}

fn merged(argv: &[&str]) -> Option<(std::process::Child, OwnedFd)> {
    let (read, write) = pipe()?;
    let also = write.try_clone().ok()?;
    let child = Command::new(find(argv.first()?)?).args(&argv[1..]).stdin(Stdio::null()).stdout(Stdio::from(write)).stderr(Stdio::from(also)).spawn().ok()?;
    Some((child, read))
}

/// Runs it off the window's thread and calls `done(succeeded, printed, complained)` back on it.
pub fn capture<F>(argv: &[&str], stdin: Option<&str>, done: F)
where
    F: FnOnce(bool, String, String) + 'static,
{
    let argv: Vec<String> = argv.iter().map(|a| a.to_string()).collect();
    let input = stdin.map(|s| s.to_string());
    on_thread(move || captured(&argv, input), move |(ok, out, err)| done(ok, out, err));
}

fn captured(argv: &[String], stdin: Option<String>) -> (bool, String, String) {
    use std::io::Write;
    let Some(program) = argv.first().and_then(|p| find(p)) else { return (false, String::new(), String::new()) };
    let child = Command::new(program).args(&argv[1..])
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => return (false, String::new(), e.to_string()),
    };
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        std::thread::spawn(move || {
            let _ = pipe.write_all(text.as_bytes());
        });
    }
    match child.wait_with_output() {
        Ok(o) => (o.status.success(), String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned()),
        Err(e) => (false, String::new(), e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_come_from_the_systems_folders_only() {
        assert_eq!(find("sh"), Some("/usr/bin/sh".into()));
        assert_eq!(find("/usr/bin/env"), Some("/usr/bin/env".into()));
        for none in ["no-such-program", "/no/such/program", "", "../bin/sh"] {
            assert_eq!(find(none), None, "{none}");
        }
    }

    /// Every program is started by way of `find`, never by a bare name.
    #[test]
    fn no_program_is_started_by_a_bare_name() {
        fn walk(dir: &std::path::Path, bare: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, bare);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    let start = concat!("Command::new", "(\"");
                    bare.extend(text.lines().filter(|l| l.split(start).nth(1).is_some_and(|p| !p.starts_with('/'))).map(|l| format!("{}: {l}", path.display())));
                }
            }
        }
        let mut bare = Vec::new();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut bare);
        assert!(bare.is_empty(), "{bare:#?}");
    }
}
