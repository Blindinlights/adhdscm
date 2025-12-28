pub mod ast;
pub mod sexp;
pub mod token;

use std::iter::Peekable;

pub fn main() {
    println!("Hello, world!");
}
// #[derive(Clone, Debug)]
// pub enum Expr {
//     Op(Box<Op>),
//     Number(i32),
//     //TODO:支持多个参数
//     Fncall(Box<Expr>, Vec<Expr>),
//     //TODO 支持let语法
// }
// #[derive(Clone, Debug)]
// pub enum Op {
//     Plus,
//     Minus,
//     Mul,
//     Div,
// }
// // TODO: 减少冗余代码

// // TODO:完善parser,ASTNode
// pub fn parse(tokens: &[Token]) -> Expr {
//     parse_expr(&mut tokens.iter().peekable())
// }

// pub fn parse_expr<'a>(cursor: &mut Peekable<impl Iterator<Item = &'a Token>>) -> Expr {
//     while let Some(t) = cursor.peek() {
//         match t {
//             Token::RParen => {
//                 cursor.next();
//             }
//             Token::LRaren => {
//                 cursor.next();
//                 return parse_expr(cursor);
//             }
//             Token::Number(i) => {
//                 cursor.next();
//                 return Expr::Number(*i);
//             }
//             Token::Plus | Token::Minus | Token::Star | Token::Dash => {
//                 return parse_op(cursor);
//             }
//             Token::Unknow => todo!(),
//             _ => panic!("parser error"),
//         }
//     }
//     todo!()
// }

// pub fn parse_op<'a>(cursor: &mut Peekable<impl Iterator<Item = &'a Token>>) -> Expr {
//     if let Some(op) = cursor.next() {
//         let op = match op {
//             Token::Plus => Expr::Op(Box::new(Op::Plus)),
//             Token::Minus => Expr::Op(Box::new(Op::Minus)),
//             Token::Star => Expr::Op(Box::new(Op::Mul)),
//             Token::Dash => Expr::Op(Box::new(Op::Div)),
//             _ => todo!(),
//         };
//         let mut args = Vec::new();
//         let exp1 = parse_expr(cursor);
//         let exp2 = parse_expr(cursor);
//         args.push(exp1);
//         args.push(exp2);
//         return Expr::Fncall(Box::new(op), args);
//     }
//     todo!()
// }
// pub fn eval_expr(expr: Expr) -> Expr {
//     expr
// }
// pub fn eval(input: &str) {
//     let tokens = lexer(input);
//     let expr = parse(&tokens);
//     let res = eval_expr(expr);
//     println!("eval: {:?}", res);
// }
// #[cfg(test)]
// mod tests {
//     use crate::eval;

//     #[test]
//     pub fn test_plus() {
//         let input = "(+ 112 222)";
//         eval(input);
//     }
//     #[test]
//     pub fn test_minus() {
//         let input = "(- 112 222)";
//         eval(input);
//     }
//     #[test]
//     pub fn test_mul() {
//         let input = "(* 112 222)";
//         eval(input);
//     }
//     #[test]
//     pub fn test_div() {
//         let input = "(/ 112 222)";
//         eval(input);
//     }
//     #[test]
//     pub fn test_expr() {
//         let inputs = [
//             "(+ (+ 1 2) 3)",
//             "(+ 12 (+ 1 2))",
//             "(+ (+ 1 2) (+ 1 2 ))",
//             "(+ (+ (+ 1 2) 2) (+ 1 2))",
//         ];
//         for input in inputs {
//             eval(input);
//         }
//     }
// }
