use std::path::Path;
use std::process::ExitCode;

use factory_roles::{Refusal, renderer};

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next();
    if mode.as_deref().is_some_and(|arg| arg == "managed") {
        eprintln!("managed invocation refused: {}", Refusal::Unknown);
        return ExitCode::FAILURE;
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
