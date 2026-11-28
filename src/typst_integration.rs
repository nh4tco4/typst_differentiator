use std::{
    fs, io,
    path::{Path, PathBuf},
};

use thiserror::Error;
use typst::utils::Scalar;
use typst_as_lib::{TypstAsLibError, TypstEngine};
use typst_layout::PagedDocument;
use typst_render::RenderOptions;

use crate::{lexer::Token, parser::AST};

#[derive(Debug, Error)]
pub enum TypstError {
    #[error("Typst compilation failed: {0}")]
    Compile(#[from] TypstAsLibError),
    #[error("expected the formula to fit on one Typst page, got {0} pages")]
    PageCount(usize),
    #[error("could not encode the formula as PNG: {0}")]
    Encode(#[from] png::EncodingError),
    #[error("could not write {path:?}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

pub fn ast_to_png(tree: &AST, path: impl AsRef<Path>) -> Result<(), TypstError> {
    let source = format!(
        "#set page(width: auto, height: auto, margin: 12pt, fill: white)\n\
         #set text(size: 24pt)\n\
         $ {} $\n",
        ast_to_typst(tree)
    );

    let engine = TypstEngine::builder()
        .main_file(source)
        .fonts(typst_assets::fonts())
        .build();
    let document = engine.compile::<PagedDocument>().output?;
    let [page] = document.pages() else {
        return Err(TypstError::PageCount(document.pages().len()));
    };
    let options = RenderOptions {
        pixel_per_pt: Scalar::new(3.0),
        ..RenderOptions::default()
    };
    let png = typst_render::render(page, &options).encode_png()?;
    let path = path.as_ref();
    fs::write(path, png).map_err(|source| TypstError::Write {
        path: path.to_path_buf(),
        source,
    })
}

/// Convert AST directly to Typst math syntax, without surrounding dollar signs.
pub fn ast_to_typst(tree: &AST) -> String {
    render_expr(tree, 0)
}

fn render_expr(tree: &AST, parent_prec: u8) -> String {
    use Token::*;

    let (text, prec) = match tree {
        AST::Constant(n) => {
            let text = if n.is_nan() {
                "op(\"NaN\")".into()
            } else if n.is_infinite() {
                if n.is_sign_negative() { "-infinity".into() } else { "infinity".into() }
            } else {
                n.to_string()
            };
            (text, if n.is_sign_negative() { 3 } else { 5 })
        }
        AST::Variable => ("x".into(), 5),

        AST::Unary { op, rhs } => match op {
            Subtraction => (format!("-{}", render_expr(rhs, 4)), 3),
            Addition => (format!("+{}", render_expr(rhs, 4)), 3),
            _ => {
                let name = match op {
                    Sine => "sin",
                    Cosine => "cos",
                    Tangent => "tan",
                    Arcsine => "arcsin",
                    Arccosine => "arccos",
                    Arctangent => "arctan",
                    Logarithm => "ln",
                    _ => unreachable!("Invalid unary operator: {op:?}"),
                };
                (format!("{name} lr(({}))", render_expr(rhs, 0)), 5)
            }
        },

        AST::Binary { op, lhs, rhs } => match op {
            Division => (format!("frac({}, {})", render_expr(lhs, 0), render_expr(rhs, 0)), 5),
            Exponentiation => {
                let base = render_expr(lhs, 5);
                // A function call is a compound base: make its scope explicit.
                let base = if matches!(lhs.as_ref(), AST::Unary { op, .. }
                    if !matches!(op, Addition | Subtraction)) {
                    format!("lr(({base}))")
                } else {
                    base
                };
                (format!("{base}^({})", render_expr(rhs, 0)), 4)
            }
            Addition | Subtraction | Multiplication => {
                let (symbol, p) = match op {
                    Addition => ("+", 1),
                    Subtraction => ("-", 1),
                    Multiplication => ("dot.op", 2),
                    _ => unreachable!(),
                };
                (format!("{} {symbol} {}", render_expr(lhs, p), render_expr(rhs, p + 1)), p)
            }
            _ => unreachable!("Invalid binary operator: {op:?}"),
        },
    };

    if prec < parent_prec {
        format!("lr(({text}))")
    } else {
        text
    }
}
