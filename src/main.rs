pub mod ast;
pub mod interpreter;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path of your .verbose_programming_language_suitable_for_programmers_of_all_experience_levels file
    #[arg(required = true, value_hint = clap::ValueHint::FilePath)]
    file_path: String,
}

use lalrpop_util::lalrpop_mod;
lalrpop_mod!(
    #[allow(clippy::ptr_arg)]
    #[rustfmt::skip]
    vplsfpoael
);

use interpreter::Interpreter;

fn main() {
    let args = Args::parse();
    if !args.file_path.ends_with(
        ".verbose_programming_language_suitable_for_programmers_of_all_experience_levels",
    ) {
        eprintln!(
            "File must end with .verbose_programming_language_suitable_for_programmers_of_all_experience_levels"
        );
        return;
    };

    let source = std::fs::read_to_string(&args.file_path).unwrap_or_else(|e| {
        eprintln!("Error reading file: {e}");
        std::process::exit(1);
    });

    let parser = vplsfpoael::ProgramParser::new();
    let program = parser.parse(&source).unwrap_or_else(|e| {
        eprintln!("Parse error: {e}");
        std::process::exit(1);
    });

    let mut interp = Interpreter::new();
    if let Err(e) = interp.run(program) {
        eprintln!("Runtime error: {e}");
        std::process::exit(1);
    }
}
