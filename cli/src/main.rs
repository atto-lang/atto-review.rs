mod input;
use std::io;
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}
fn number<T: std::str::FromStr>(value: &str, line: usize) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("line {line}: invalid number {value}"))
}

use std::collections::BTreeMap;
fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut findings = BTreeMap::new();
    for (line, f) in rows(input) {
        let [level, path, source, rule, msg @ ..] = f.as_slice() else {
            return Err(format!("line {line}: invalid finding"));
        };
        let rank = match *level {
            "error" => 3,
            "warning" => 2,
            "note" => 1,
            _ => return Err(format!("line {line}: invalid severity")),
        };
        let source: u64 = number(source, line)?;
        if source == 0 || msg.is_empty() {
            return Err(format!("line {line}: missing span or message"));
        }
        let candidate = (rank, std::cmp::Reverse(msg.join(" ")), *level);
        let slot = findings
            .entry((*path, source, *rule))
            .or_insert_with(|| candidate.clone());
        if candidate > *slot {
            *slot = candidate
        }
    }
    Ok(findings
        .into_iter()
        .map(|((path, line, rule), (_, message, level))| {
            format!("{level} {path}:{line} {rule} {}\n", message.0)
        })
        .collect())
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if !args.is_empty() {
        eprintln!("unexpected arguments");
        return ExitCode::from(2);
    }
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(run(include_str!("../../examples/input.txt"), &[]).unwrap(), "note src/main.atto:2 naming Rename helper\nerror src/main.atto:7 effect Blocking I/O\n");
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("warning x 0 y invalid", &[]).is_err());
    }
}
