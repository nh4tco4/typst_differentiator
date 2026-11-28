mod differentiator;
mod parser;
mod lexer;

fn main() {
    println!("{:?}", lexer::parse_string("sin(2x)+x/x"));
    println!("{:?}", lexer::parse_string("sin(x cos x) / x + 123 + 1.23"));
}
