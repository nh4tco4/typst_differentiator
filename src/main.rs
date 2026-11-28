mod lexer;
mod parser;
mod differentiator;
mod ast_pretty_printer;

fn main() {
    let input = "sin(x^2)";

    let tokens = lexer::parse(input).unwrap();
    let ast = parser::parse_ast(tokens).unwrap();

    let derivative = differentiator::differentiate_ast(&ast);

    println!("Original:\n{:#?}", ast);
    println!("Derivative:\n{:#?}", derivative);
}
