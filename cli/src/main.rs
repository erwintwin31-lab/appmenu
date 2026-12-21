use appmenu_cli::{
    emit, execute, exit_code, menu, reported_failure, request_cancel, terminal_text, Action, Cli,
    Failure,
};
use clap::Parser;
use serde_json::json;
use std::{
    io::{self, IsTerminal},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().collect();
    let wants_json = args
        .iter()
        .take_while(|s| *s != "--")
        .any(|s| s == "--json");
    let cli = match Cli::try_parse_from(args) {
        Ok(c) => c,
        Err(e) => {
            let code = e.exit_code() as u8;
            if code != 0 && wants_json {
                let _ = emit(
                    &json!({"ok":false,"error":{"code":code,"message":e.to_string()}}),
                    true,
                );
            } else {
                let _ = e.print();
            }
            return code.into();
        }
    };
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    let result = ctrlc::set_handler(move || {
        flag.store(true, Ordering::Release);
        request_cancel();
    })
    .map_err(|e| Failure::error(format!("Abbruchhandler: {e}")))
    .and_then(|_| {
        let is_menu = matches!(cli.command, Some(Action::Menu))
            || (cli.command.is_none() && io::stdin().is_terminal() && !cli.json);
        if is_menu {
            if cli.json {
                Err(Failure::usage("menu und --json sind nicht kombinierbar."))
            } else {
                menu(cli.timeout, cancel.clone())
            }
        } else {
            execute(&cli, cancel.clone()).and_then(|v| {
                emit(&v, cli.json)?;
                if reported_failure(&v) {
                    // The result is already printed; only the exit code says it failed.
                    return Err(Failure {
                        code: 1,
                        message: String::new(),
                    });
                }
                Ok(())
            })
        }
    });
    match result {
        Ok(()) => 0.into(),
        Err(e) if e.code == 0 => 0.into(),
        Err(e) if e.message.is_empty() => e.code.into(),
        Err(e) => {
            let e = Failure {
                code: exit_code(&e, cancel.load(Ordering::Acquire)),
                message: e.message,
            };
            if cli.json {
                let _ = emit(
                    &json!({"ok":false,"error":{"code":e.code,"message":e.message}}),
                    true,
                );
            } else {
                eprintln!("Fehler: {}", terminal_text(&e.message));
            }
            e.code.into()
        }
    }
}
