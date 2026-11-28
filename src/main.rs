mod ast_pretty_printer;
mod differentiator;
mod lexer;
mod parser;
mod typst_integration;

use std::{env, process::ExitCode};

use thiserror::Error;

const USAGE: &str = "Usage: differentiator '<expression>'";

#[derive(Debug, Error)]
enum AppError {
    #[error("expected exactly one expression\n{USAGE}")]
    ArgumentCount,
    #[error("the expression must be valid UTF-8")]
    InvalidArgumentEncoding,
    #[error(transparent)]
    Lexer(#[from] lexer::LexerParseError),
    #[error(transparent)]
    Parser(#[from] parser::ASTCreationError),
    #[error(transparent)]
    Typst(#[from] typst_integration::TypstError),
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), AppError> {
    let mut args = env::args_os().skip(1);
    let input = args.next().ok_or(AppError::ArgumentCount)?;
    if args.next().is_some() {
        return Err(AppError::ArgumentCount);
    }
    if input == "--help" || input == "-h" {
        println!("{USAGE}");
        return Ok(());
    }
    let input = input.to_str().ok_or(AppError::InvalidArgumentEncoding)?;

    let tokens = lexer::parse(input)?;
    let ast = parser::parse_ast(tokens)?;

    let derivative = differentiator::differentiate_ast(&ast);

    println!("Original:\n{:#?}", ast);
    println!("Derivative:\n{:#?}", derivative);
    println!(
        "Pretty Derivative:\n{:#?}",
        ast_pretty_printer::ast_to_string(&derivative)
    );

    typst_integration::ast_to_png(&derivative, "derivative.png")?;
    Ok(())
}
