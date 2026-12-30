//! The command `dialekt`.

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let from = std::env::current_dir().unwrap_or_default();
    let (mut input, mut out, mut err) = (std::io::stdin(), std::io::stdout(), std::io::stderr());
    dialekt_command::command(&args, &mut input, &from, &mut out, &mut err).into()
}
