use std::path::Path;
use std::process::ExitCode;

use factory_roles::{
    Input, Refusal,
    launch::{Declaration, Event},
    launch_store::{ProductionOwner, UnavailableDispatcher},
    renderer,
};

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next();
    if mode.as_deref().is_some_and(|arg| arg == "managed") {
        return managed(args.next(), args.next());
    }
    if mode.as_deref().is_some_and(|arg| arg == "managed-declare") {
        return managed_declare(args.next(), args.next());
    }
    let (Some(mode), Some(root), Some(owners), None) =
        (mode, args.next(), args.next(), args.next())
    else {
        eprintln!("usage: factory-roles --check|--write <dev-team-root> <owner-repositories-root>");
        return ExitCode::FAILURE;
    };
    let root = Path::new(&root);
    let owners = Path::new(&owners);
    let result = if mode == "--check" {
        renderer::check(root, owners)
    } else if mode == "--write" {
        renderer::write(root, owners)
    } else {
        eprintln!("expected --check or --write");
        return ExitCode::FAILURE;
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn managed_declare(
    database: Option<std::ffi::OsString>,
    extra: Option<std::ffi::OsString>,
) -> ExitCode {
    if extra.is_some() {
        eprintln!("usage: factory-roles managed-declare <journal.sqlite> < input.json");
        return ExitCode::FAILURE;
    }
    let Some(database) = database else {
        eprintln!("usage: factory-roles managed-declare <journal.sqlite> < input.json");
        return ExitCode::FAILURE;
    };
    let input: Input<Declaration> = match serde_json::from_reader(std::io::stdin().lock()) {
        Ok(input) => input,
        Err(_) => {
            eprintln!("managed declaration refused: {}", Refusal::Version);
            return ExitCode::FAILURE;
        }
    };
    let mut owner = match ProductionOwner::open(Path::new(&database)) {
        Ok(owner) => owner,
        Err(reason) => {
            eprintln!("managed declaration refused: {reason}");
            return ExitCode::FAILURE;
        }
    };
    match owner.declare(&input) {
        Ok(_) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("managed declaration refused: {reason}");
            ExitCode::FAILURE
        }
    }
}

fn managed(database: Option<std::ffi::OsString>, extra: Option<std::ffi::OsString>) -> ExitCode {
    if extra.is_some() {
        eprintln!("usage: factory-roles managed <journal.sqlite> < input.json");
        return ExitCode::FAILURE;
    }
    let Some(database) = database else {
        eprintln!("usage: factory-roles managed <journal.sqlite> < input.json");
        return ExitCode::FAILURE;
    };
    let input: Input<Event> = match serde_json::from_reader(std::io::stdin().lock()) {
        Ok(input) => input,
        Err(_) => {
            eprintln!("managed invocation refused: {}", Refusal::Version);
            return ExitCode::FAILURE;
        }
    };
    let mut owner = match ProductionOwner::open(Path::new(&database)) {
        Ok(journal) => journal,
        Err(reason) => {
            eprintln!("managed invocation refused: {reason}");
            return ExitCode::FAILURE;
        }
    };
    let mut dispatcher = UnavailableDispatcher;
    match owner.invoke(&input, &mut dispatcher) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("managed invocation refused: {reason}");
            ExitCode::FAILURE
        }
    }
}
