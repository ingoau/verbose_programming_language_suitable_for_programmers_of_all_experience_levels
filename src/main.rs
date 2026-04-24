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
    puts "Hello, " + name + "!" end_line
end end_line

greet("world") end_line

x = 10 end_line
y = 3 end_line
puts x + y end_line

define_reusable_block_of_code factorial(n)
    if n < 2 then
        return 1 end_line
    end end_line
    return n * factorial(n - 1) end_line
end end_line

result = factorial(5) end_line
puts result end_line

i = 1 end_line
while i < 6 do
    puts i end_line
    i = i + 1 end_line
end end_line

if 10 > 5 then
    puts "ten is greater" end_line
else
    puts "this won't print" end_line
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
