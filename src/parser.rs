enum TokenTreeCreationError {
    Fuck
}

pub enum Token {
    Addition,
    Subtraction,
    Multiplication,
    Division,
    Constant(i32),
    Power(i32),
    Exponential(i32),
    Logarithm(i32),
    Sine,
    Cosine,
    Tangent,
    Arctangent,
    Variable
}

pub struct TokenTree<'a> {
    left: &'a TokenTree<'a>,
    right: &'a TokenTree<'a>,
    root: &'a Token,
}

impl<'a> TokenTree<'a> {
    fn build(left: &'a TokenTree, right: &'a TokenTree, root: &'a Token) -> TokenTree<'a> {
        return TokenTree { left, right, root: &root }
    }
}

// fn parse(input: &str) -> Result<TokenTree, TokenTreeCreationError> {
//     // input
//
//     // ( sin(x^2)/x )'
//     let queue = Vec::new();
//     let stack = Vec::new();
// }

// parse -> tree -> 
//
// ( f(g(x)) )' = f'(g(x)) * g'(x)
//
//
// ( sin(x^2) / x )'
//
//
//
//     Division
//    /        \
// sin(x)      x
//  \
//  Power(2)
//
// Sine
//    \
//     Power(i32)
//
// Sine' * Power(i32)'
//

// #[test]
// fn sin_x_squared_over_x() {
//     todo!();
// }

