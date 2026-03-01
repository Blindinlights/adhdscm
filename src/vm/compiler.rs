use crate::ast::{ApplyExpr, DefineExpr, IfExpr, LambdaExpr};
use crate::{ast::Expr, value::ScmValue, vm::Instruction};

pub struct Compiler {
    pub insts: Vec<Instruction>,
    pub consts: Vec<ScmValue>,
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
            self.insts.push(Instruction {
                op: Const,
                payload: idx,
            });
        } else {
            match expr {
                Expr::If(if_expr) => {
                    self.compile_if(if_expr);
                }
                Expr::Apply(apply_expr) => {
                    self.compile_apply(apply_expr);
                }
                Expr::Nil => {
                    self.insts.push(Instruction {
                        op: Nil,
                        payload: 0,
                    });
                }
                Expr::Boolean(b) => {
                    self.insts.push(Instruction {
                        op: if *b { True } else { False },
                        payload: 0,
                    });
                }
                _ => todo!(),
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
        self.insts.push(Instruction {
            op: JmpIfFalse,
            payload: 0,
        });
        self.compile(then_branch);
        let jmp_end_idx = self.insts.len();
        self.insts.push(Instruction {
            op: Jmp,
            payload: 0,
        });
        self.insts[jmp_false_idx].payload = self.insts.len();
        if let Some(b) = else_branch {
            self.compile(b);
        } else {
            self.insts.push(Instruction {
                op: Void,
                payload: 0,
            });
        }
        self.insts[jmp_end_idx].payload = self.insts.len();
    }
    fn compile_apply(&mut self, ApplyExpr { func, args }: &ApplyExpr) {
        let arity = args.len();
        for e in args {
            self.compile(e);
        }
        match func {
            Expr::Symbol(s) => match s.as_str() {
                "+" | "add" => {
                    assert_eq!(args.len(), 2, "Only binary add supported for now");
                    self.insts.push(Instruction {
                        op: Add,
                        payload: arity,
                    });
                }
                _ => {
                    let idx = self.add_const(ScmValue::Symbol(s.clone()));
                    self.insts.push(Instruction {
                        op: LoadGlobal,
                        payload: idx,
                    });
                    self.insts.push(Instruction {
                        op: Call,
                        payload: args.len(),
                    });
                }
            },
            Expr::Lambda(_) => unimplemented!(),
            _ => todo!(),
        }
    }
    fn compile_define(&mut self, DefineExpr { id: _, value: _ }: &DefineExpr) {
        todo!()
    }
    fn compile_lambda(&mut self, LambdaExpr { args: _, body: _ }: &LambdaExpr) {
        todo!()
    }
    fn compile_symbol(&mut self, sym: String) {
        let idx = self.add_const(ScmValue::Symbol(sym));
        self.insts.push(Instruction {
            op: LoadGlobal,
            payload: idx,
        });
    }
}
fn expr_to_const(expr: &Expr) -> Option<ScmValue> {
    use crate::value::Value::*;
    match expr {
        Expr::Number(number) => Some(Number(number.clone())),
        Expr::Char(c) => Some(Char(*c)),
        Expr::Str(s) => Some(Str(s.clone())),
        _ => None,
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
