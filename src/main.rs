pub mod ast;
pub mod interpreter;

use lalrpop_util::lalrpop_mod;
lalrpop_mod!(
    #[allow(clippy::ptr_arg)]
    #[rustfmt::skip]
    vplsfpoael
);

use interpreter::Interpreter;

fn main() {
    let source = r#"
define_reusable_block_of_code greet(name)
    write_text_to_terminal "Hello, " add_to name add_to "!" end_line
end end_line

greet("world") end_line

x = 10 end_line
y = 3 end_line
write_text_to_terminal x add_to y end_line

define_reusable_block_of_code factorial(n)
    if n < 2 then
        return 1 end_line
    end end_line
    return n multiply_by factorial(n subtract_from 1) end_line
end end_line

result = factorial(5) end_line
write_text_to_terminal result end_line

i = 1 end_line
while i < 6 do
    write_text_to_terminal i end_line
    i = i add_to 1 end_line
end end_line

if 10 > 5 then
    write_text_to_terminal "ten is greater" end_line
else
    write_text_to_terminal "this won't print" end_line
end end_line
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
