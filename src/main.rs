mod differentiator;
mod parser;
mod lexer;

fn main() {
    // println!("{:?}", lexer::parse_string("sin(x^2)+x/x"));
    // println!("{:?}", lexer::parse_string("sin(x cos x) / x + 123 + 1.23"));

    println!("{:?}", lexer::parse_string("sin(x^2)"));
    println!("{:?}", parser::parse_ast(lexer::parse_string("sin(x^2)").unwrap()));
}
