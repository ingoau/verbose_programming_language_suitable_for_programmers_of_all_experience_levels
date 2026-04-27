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
        "test.verbose_programming_language_suitable_for_programmers_of_all_experience_levels",
    ) {
        println!(
            "File must end with .test.verbose_programming_language_suitable_for_programmers_of_all_experience_levels"
        );
        return;
    };

    let source = r#"
write_text_to_terminal blahaj end_line
sleep_for_random_amount_of_time end_line
define_reusable_block_of_code greet(name)
    write_text_to_terminal "Hello, " add_to name add_to "!" end_line
end_reusable_block_of_code end_line

greet("world") end_line

set_variable x to_value 10 end_line
set_variable y to_value 3 end_line
write_text_to_terminal x add_to y end_line

define_reusable_block_of_code factorial(n)
    check_if_value_is_true_or_false n is_less_than 2 if_value_is_true
        return 1 end_line
    end_check_if_value_is_true_or_false end_line
    return n multiply_by factorial(n subtract_from 1) end_line
end_reusable_block_of_code end_line

set_variable result to_value factorial(5) end_line
write_text_to_terminal result end_line

set_variable i to_value 1 end_line
repeat_block_of_code_while i is_less_than 6 is_true
    write_text_to_terminal i end_line
    set_variable i to_value i add_to 1 end_line
end_repeat_block_of_code_while_value_is_true end_line

check_if_value_is_true_or_false 10 is_greater_than 5 if_value_is_true
    write_text_to_terminal "ten is greater" end_line
if_value_is_false
    write_text_to_terminal "this won't print" end_line
end_check_if_value_is_true_or_false end_line
"#;

    let parser = vplsfpoael::ProgramParser::new();
    let program = parser.parse(source).unwrap_or_else(|e| {
        eprintln!("Parse error: {e}");
        std::process::exit(1);
    });

    let mut interp = Interpreter::new();
    if let Err(e) = interp.run(program) {
        eprintln!("Runtime error: {e}");
        std::process::exit(1);
    }
}
