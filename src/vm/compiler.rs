use crate::ast::{ApplyExpr, DefineExpr, IfExpr, LambdaExpr};
use crate::sexp::{Sexpr, SexprKind};
use crate::value::Closure;
use crate::{ast::Expr, value::ScmValue, vm::Instruction};
use std::rc::Rc;

pub struct Compiler {
    pub insts: Vec<Instruction>,
    pub consts: Vec<ScmValue>,
    pub locals: Vec<Vec<String>>,
    pub frees: Vec<Vec<String>>,
}
use crate::vm::Opcode::*;
#[allow(dead_code)]
impl Default for Compiler {
    fn default() -> Self {
        Self::new()
    }
}
impl Compiler {
    pub fn new() -> Self {
        Self {
            insts: vec![],
            consts: vec![],
            locals: vec![],
            frees: vec![],
        }
    }

    fn add_const(&mut self, val: ScmValue) -> usize {
        if let Some(idx) = self.get_const_idx(&val) {
            idx
        } else {
            self.consts.push(val);
            self.consts.len() - 1
        }
    }
    fn get_const_idx(&mut self, val: &ScmValue) -> Option<usize> {
        self.consts.iter().position(|v| v == val)
    }

    pub fn compile(&mut self, expr: &Expr) {
        if let Some(v) = expr_to_const(expr) {
            let idx = self.add_const(v);
            self.insts.push(Instruction::new(Const, idx));
        } else {
            #[allow(unused_variables)]
            match expr {
                Expr::If(if_expr) => {
                    self.compile_if(if_expr);
                }
                Expr::Symbol(s) => {
                    self.compile_symbol(s);
                }
                Expr::Apply(apply_expr) => {
                    self.compile_apply(apply_expr);
                }
                Expr::Define(define_expr) => {
                    self.compile_define(define_expr);
                }
                Expr::Nil => {
                    self.insts.push(Instruction::new(Nil, 0));
                }
                Expr::Boolean(b) => {
                    self.insts
                        .push(Instruction::new(if *b { True } else { False }, 0));
                }
                Expr::Lambda(lambda_expr) => self.compile_lambda(lambda_expr),
                Expr::Vector(_) | Expr::ByteVec(_) | Expr::Quote(_) => {
                    unreachable!("const-capable expressions should be handled by expr_to_const")
                }
                _ => unimplemented!(),
            }
        }
    }
    fn compile_if(
        &mut self,
        IfExpr {
            cond,
            then_branch,
            else_branch,
        }: &IfExpr,
    ) {
        self.compile(cond);
        let jmp_false_idx = self.insts.len();
        self.insts.push(Instruction::new(JmpIfFalse, 0));
        self.compile(then_branch);
        let jmp_end_idx = self.insts.len();
        self.insts.push(Instruction::new(Jmp, 0));
        self.insts[jmp_false_idx].payload = self.insts.len();
        if let Some(b) = else_branch {
            self.compile(b);
        } else {
            self.insts.push(Instruction::new(Void, 0));
        }
        self.insts[jmp_end_idx].payload = self.insts.len();
    }
    fn compile_apply(&mut self, ApplyExpr { func, args }: &ApplyExpr) {
        if let Expr::Symbol(s) = func
            && matches!(s.as_str(), "+" | "add")
        {
            for e in args {
                self.compile(e);
            }
            self.insts.push(Instruction::new(Add, args.len()));
            return;
        }

        self.compile(func);
        for e in args {
            self.compile(e);
        }
        self.insts.push(Instruction::new(Call, args.len()));
    }
    fn compile_define(&mut self, DefineExpr { id, value }: &DefineExpr) {
        if !self.locals.is_empty() {
            panic!("define in lambda/let is not allowed")
        }
        self.compile(value);
        let idx = self.add_const(ScmValue::Symbol(id.clone()));
        self.insts.push(Instruction::new(StoreGlobal, idx));
    }
    fn compile_lambda(&mut self, LambdaExpr { param: args, body }: &LambdaExpr) {
        let jump_idx = self.insts.len();
        self.insts.push(Instruction::new(Jmp, 0));

        self.locals.push(args.clone());
        self.frees.push(vec![]);
        let ip = self.insts.len();
        let arity = args.len();
        self.compile(body);
        self.insts.push(Instruction::new(Return, 0));

        let over_body_ip = self.insts.len();
        self.insts[jump_idx].payload = over_body_ip;
        self.locals.pop();
        let current_free = self.frees.pop().expect("free underflow");
        for sym in &current_free {
            self.compile_symbol(sym);
        }
        let closure = Closure {
            arity,
            ip,
            upvalues: None,
            up_counts: current_free.len(),
        };
        let payload = self.add_const(ScmValue::Closure(closure));
        self.insts.push(Instruction::new(NewClosure, payload));
    }
    fn compile_symbol(&mut self, sym: &String) {
        if let Some(current_local) = self.locals.last() {
            //  在当前局部作用域查找
            if let Some(idx) = current_local.iter().position(|s| s == sym) {
                self.insts.push(Instruction::new(LoadLocal, idx));
                return;
            }

            let current_frees = self.frees.last_mut().unwrap();

            //  在已捕获的自由变量(UpValue)中查找
            if let Some(idx) = current_frees.iter().position(|s| s == sym) {
                self.insts.push(Instruction::new(LoadUpValue, idx));
                return;
            }

            //  在外层局部作用域中查找
            let is_in_outer_scope = self
                .locals
                .iter()
                .rev()
                .skip(1)
                .any(|scope| scope.iter().any(|s| s == sym));

            if is_in_outer_scope {
                let idx = current_frees.len();
                current_frees.push(sym.clone());
                self.insts.push(Instruction::new(LoadUpValue, idx));
                return;
            }
        }

        //  若无局部作用域, 或在所有局部/外层作用域都未找到, 则作为全局变量处理
        let idx = self.add_const(ScmValue::Symbol(sym.clone()));
        self.insts.push(Instruction::new(LoadGlobal, idx));
    }
}
fn expr_to_const(expr: &Expr) -> Option<ScmValue> {
    use crate::value::Value::*;
    match expr {
        Expr::Number(number) => Some(Number(number.clone())),
        Expr::Char(c) => Some(Char(*c)),
        Expr::Str(s) => Some(Str(s.clone())),
        Expr::ByteVec(items) => Some(ByteVec(items.clone())),
        Expr::Vector(exprs) => exprs
            .iter()
            .map(expr_to_const)
            .collect::<Option<std::vec::Vec<_>>>()
            .map(Vec),
        Expr::Quote(sexpr) => sexpr_to_const(sexpr),
        _ => None,
    }
}

fn sexpr_to_const(sexpr: &Sexpr) -> Option<ScmValue> {
    use crate::value::Value::*;
    match &sexpr.kind {
        SexprKind::Nil => Some(Nil),
        SexprKind::Symbol(s) => Some(Symbol(s.clone())),
        SexprKind::Boolean(b) => Some(Boolean(*b)),
        SexprKind::Number(n) => Some(Number(n.clone())),
        SexprKind::Char(c) => Some(Char(*c)),
        SexprKind::String(s) => Some(Str(s.clone())),
        SexprKind::ByteVector(items) => Some(ByteVec(items.clone())),
        SexprKind::Vector(items) => items
            .iter()
            .map(sexpr_to_const)
            .collect::<Option<std::vec::Vec<_>>>()
            .map(Vec),
        SexprKind::Pair(car, cdr) => {
            let car = sexpr_to_const(car)?;
            let cdr = sexpr_to_const(cdr)?;
            Some(Pair(Rc::new(car), Rc::new(cdr)))
        }
    }
}

#[cfg(test)]
mod tests {
    use expect_test::expect;

    use super::*;
    use crate::num::Number;

    fn insts_to_string(insts: &Vec<Instruction>) -> String {
        let mut s = String::new();
        for i in insts {
            let fmt = format!("{},", i);
            s.push_str(&fmt);
        }
        format!("[{}]", s)
    }

    #[test]
    fn test_compile_if_false_branch() {
        let cond = Expr::Boolean(false);
        let then_branch = Expr::Apply(Box::new(ApplyExpr {
            func: Expr::Symbol("+".to_string()),
            args: vec![
                Expr::Number(Number::from_int(1)),
                Expr::Number(Number::from_int(2)),
            ],
        }));
        let else_branch = Expr::Apply(Box::new(ApplyExpr {
            func: Expr::Symbol("+".to_string()),
            args: vec![
                Expr::Number(Number::from_int(3)),
                Expr::Number(Number::from_int(4)),
            ],
        }));

        let if_expr = Box::new(IfExpr {
            cond,
            then_branch,
            else_branch: Some(else_branch),
        });

        let mut compiler = Compiler::new();
        compiler.compile(&Expr::If(if_expr));

        let expected_instst = expect![
            "[(False 0),(JmpIfFalse 6),(Const 0),(Const 1),(Add 2),(Jmp 9),(Const 2),(Const 3),(Add 2),]"
        ];
        expected_instst.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect![
            "[Number(Real(Exact(Int(1)))), Number(Real(Exact(Int(2)))), Number(Real(Exact(Int(3)))), Number(Real(Exact(Int(4))))]"
        ];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_if_true_branch() {
        let cond = Expr::Boolean(true);
        let then_branch = Expr::Apply(Box::new(ApplyExpr {
            func: Expr::Symbol("+".to_string()),
            args: vec![
                Expr::Number(Number::from_int(5)),
                Expr::Number(Number::from_int(10)),
            ],
        }));
        let else_branch = Expr::Apply(Box::new(ApplyExpr {
            func: Expr::Symbol("+".to_string()),
            args: vec![
                Expr::Number(Number::from_int(100)),
                Expr::Number(Number::from_int(200)),
            ],
        }));

        let if_expr = Box::new(IfExpr {
            cond,
            then_branch,
            else_branch: Some(else_branch),
        });

        let mut compiler = Compiler::new();
        compiler.compile(&Expr::If(if_expr));

        let expected_insts = expect![
            "[(True 0),(JmpIfFalse 6),(Const 0),(Const 1),(Add 2),(Jmp 9),(Const 2),(Const 3),(Add 2),]"
        ];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect![
            "[Number(Real(Exact(Int(5)))), Number(Real(Exact(Int(10)))), Number(Real(Exact(Int(100)))), Number(Real(Exact(Int(200))))]"
        ];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_if_no_else() {
        let cond = Expr::Boolean(false);
        let then_branch = Expr::Apply(Box::new(ApplyExpr {
            func: Expr::Symbol("+".to_string()),
            args: vec![
                Expr::Number(Number::from_int(7)),
                Expr::Number(Number::from_int(8)),
            ],
        }));

        let if_expr = Box::new(IfExpr {
            cond,
            then_branch,
            else_branch: None,
        });

        let mut compiler = Compiler::new();
        compiler.compile(&Expr::If(if_expr));

        let expected_insts =
            expect!["[(False 0),(JmpIfFalse 6),(Const 0),(Const 1),(Add 2),(Jmp 7),(Void 0),]"];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect!["[Number(Real(Exact(Int(7)))), Number(Real(Exact(Int(8))))]"];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }
}
