use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = match std::env::args_os()
        .skip(1)
        .map(std::ffi::OsString::into_string)
        .collect()
    {
        Ok(args) => args,
        Err(argument) => {
            eprintln!(
                "xtask: error: argument is not UTF-8: {}",
                argument.to_string_lossy()
            );
            return ExitCode::from(xtask::cli::EXIT_ERROR);
        }
    };
    let code = xtask::cli::run(
        &args,
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    );
    ExitCode::from(code)
}
