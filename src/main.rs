use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let data_dir = args
        .next()
        .map_or_else(|| PathBuf::from("./data"), PathBuf::from);
    if args.next().is_some() {
        eprintln!("Usage: mini-sql [data-directory]");
        return ExitCode::FAILURE;
    }

    match mini_sql::cli::run_repl(&data_dir) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("CLI: {error}");
            ExitCode::FAILURE
        }
    }
}
