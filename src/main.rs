pub mod ast;
pub mod interpreter;
use clap::Parser;
use regex::Regex;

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

    let content = std::fs::read_to_string(&args.file_path).unwrap_or_else(|e| {
        eprintln!("Error reading file: {e}");
        std::process::exit(1);
    });

    let trimmed_content = content.trim().to_string();

    if !(trimmed_content.starts_with("start_verbose_programming_language_suitable_for_programmers_of_all_experience_levels_program") && trimmed_content.ends_with("end_verbose_programming_language_suitable_for_programmers_of_all_experience_levels_program")) {
        eprintln!("File must start with 'start_verbose_programming_language_suitable_for_programmers_of_all_experience_levels_program' and end with 'end_verbose_programming_language_suitable_for_programmers_of_all_experience_levels_program'");
        return;
    }

    let remove_start = Regex::new(r"\Astart_verbose_programming_language_suitable_for_programmers_of_all_experience_levels_program").unwrap();
    let remove_end = Regex::new(r"end_verbose_programming_language_suitable_for_programmers_of_all_experience_levels_program\z").unwrap();

    let code = remove_end
        .replace(&remove_start.replace(&trimmed_content, ""), "")
        .to_string();

    let parser = vplsfpoael::ProgramParser::new();
    let program = parser.parse(&code).unwrap_or_else(|e| {
        eprintln!("Parse error: {e}");
        std::process::exit(1);
    });

    let mut interp = Interpreter::new();
    if let Err(e) = interp.run(program) {
        eprintln!("Runtime error: {e}");
        std::process::exit(1);
    }
}
