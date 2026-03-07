use crate::ast::{
    ApplyExpr, Binding, DefineExpr, IfExpr, LambdaExpr, LetBase, LetExpr, LetRecExpr, LetStarExpr,
    SetExpr,
};
use crate::error::EvalError;
use crate::sexp::{Sexpr, SexprKind};
use crate::value::Closure;
use crate::vm::opcode::Opcode;
use crate::{ast::Expr, value::ScmValue, vm::Instruction};
use std::collections::HashMap;
use std::rc::Rc;

type Res<T> = Result<T, EvalError>;

enum SymbolAccess {
    Local(usize),
    UpValue(usize),
    Global(usize),
}

fn build_intrisic_map() -> HashMap<&'static str, Opcode> {
    use Opcode::*;
    [
        ("+", Add),
        ("add", Add),
        ("-", Sub),
        ("sub", Sub),
        ("*", Mul),
        ("mul", Mul),
        ("/", Div),
        ("div", Div),
        ("=", Eq),
        ("eq", Eq),
        ("<", Lt),
        ("lt", Lt),
        (">", Gt),
        ("gt", Gt),
        ("<=", Le),
        ("le", Le),
        (">=", Ge),
        ("ge", Ge),
        ("cons", Cons),
        ("car", Car),
        ("cdr", Cdr),
        ("list", List),
        ("vector", MakeVector),
        ("vector-ref", VectorRef),
        ("vector-length", VectorLen),
        ("bytevector-u8-ref", ByteVecRef),
        ("bytevector-length", ByteVecLen),
        ("not", Not),
        ("nil?", IsNil),
        ("null?", IsNull),
        ("pair?", IsPair),
        ("number?", IsNumber),
        ("boolean?", IsBoolean),
        ("symbol?", IsSymbol),
        ("string?", IsString),
        ("vector?", IsVector),
        ("bytevector?", IsByteVec),
        ("procedure?", IsClosure),
        ("closure?", IsClosure),
    ]
    .into_iter()
    .collect()
}
pub struct Compiler {
    pub insts: Vec<Instruction>,
    pub consts: Vec<ScmValue>,
    pub locals: Vec<Vec<String>>,
    pub slots: Vec<usize>,
    pub frees: Vec<Vec<String>>,
    pub intrinsic: HashMap<&'static str, Opcode>,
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
            locals: vec![vec![]],
            frees: vec![vec![]],
            intrinsic: build_intrisic_map(),
            slots: vec![0],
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

    pub fn compile(&mut self, expr: &Expr, tail: bool) -> Res<()> {
        if let Some(v) = expr_to_const(expr) {
            let idx = self.add_const(v);
            self.insts.push(Instruction::new(Const, idx));
            Ok(())
        } else {
            #[allow(unused_variables)]
            match expr {
                Expr::Begin(exprs) => self.compile_begin(exprs, tail),
                Expr::If(if_expr) => self.compile_if(if_expr, tail),
                Expr::Symbol(s) => {
                    self.compile_symbol(s);
                    Ok(())
                }
                Expr::Apply(apply_expr) => self.compile_apply(apply_expr, tail),
                Expr::Define(define_expr) => self.compile_define(define_expr),
                Expr::Set(set_expr) => self.compile_set(set_expr),
                Expr::Nil => {
                    self.insts.push(Instruction::new(Nil, 0));
                    Ok(())
                }
                Expr::Boolean(b) => {
                    self.insts
                        .push(Instruction::new(if *b { True } else { False }, 0));
                    Ok(())
                }
                Expr::Lambda(lambda_expr) => self.compile_lambda(lambda_expr),
                Expr::Let(let_expr) => self.compile_let(let_expr, tail),
                Expr::LetRec(letrec_expr) => self.compile_letrec(letrec_expr, tail),
                Expr::LetStar(letstar_expr) => self.compile_letstar(letstar_expr, tail),
                Expr::Vector(_) | Expr::ByteVec(_) | Expr::Quote(_) => {
                    unreachable!("const-capable expressions should be handled by expr_to_const")
                }
                _ => Err(EvalError::Reason(
                    "unsupported expression for vm compiler".to_string(),
                )),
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
        tail: bool,
    ) -> Res<()> {
        self.compile(cond, false)?;
        let jmp_false_idx = self.insts.len();
        self.insts.push(Instruction::new(JmpIfFalse, 0));
        self.compile(then_branch, tail)?;
        let jmp_end_idx = self.insts.len();
        self.insts.push(Instruction::new(Jmp, 0));
        self.insts[jmp_false_idx].payload = self.insts.len();
        if let Some(b) = else_branch {
            self.compile(b, tail)?;
        } else {
            self.insts.push(Instruction::new(Void, 0));
        }
        self.insts[jmp_end_idx].payload = self.insts.len();
        Ok(())
    }
    fn compile_begin(&mut self, exprs: &[Expr], tail: bool) -> Res<()> {
        if exprs.is_empty() {
            self.insts.push(Instruction::new(Void, 0));
            return Ok(());
        }

        for expr in &exprs[..exprs.len() - 1] {
            self.compile(expr, false)?;
            self.insts.push(Instruction::new(Pop, 0));
        }

        self.compile(&exprs[exprs.len() - 1], tail)
    }
    fn compile_apply(&mut self, ApplyExpr { func, args }: &ApplyExpr, tail: bool) -> Res<()> {
        if let Expr::Symbol(s) = func
            && let Some(op) = self.intrinsic.get(s.as_str()).copied()
        {
            let payload = if let Some(expected) = op.arity_count() {
                if expected != args.len() {
                    return Err(EvalError::Reason(format!(
                        "intrinsic `{}` expects {} args, got {}",
                        s,
                        expected,
                        args.len()
                    )));
                }
                0
            } else {
                args.len()
            };

            for e in args {
                self.compile(e, false)?;
            }
            self.insts.push(Instruction::new(op, payload));
            return Ok(());
        }

        self.compile(func, false)?;
        for e in args {
            self.compile(e, false)?;
        }
        let op = if tail { TailCall } else { Call };
        self.insts.push(Instruction::new(op, args.len()));
        Ok(())
    }
    fn compile_let(&mut self, LetExpr { base, .. }: &LetExpr, tail: bool) -> Res<()> {
        let LetBase { bindings, body } = base;
        let current_locals = self.locals.last().cloned().expect("local stack underflow");
        let idx = current_locals.len();
        self.ensure_local_slots(idx + bindings.len());

        for (offset, Binding { init, .. }) in bindings.iter().enumerate() {
            self.compile(init, false)?;
            self.insts.push(Instruction::new(StoreLocal, idx + offset));
        }

        let mut let_locals = current_locals;
        let_locals.extend(bindings.iter().map(|binding| binding.symbol.clone()));
        self.locals.push(let_locals);
        self.compile(body, tail)?;
        self.locals.pop().expect("local stack underflow");
        Ok(())
    }
    fn compile_letrec(&mut self, LetRecExpr(base): &LetRecExpr, tail: bool) -> Res<()> {
        let LetBase { bindings, body } = base;
        let current_locals = self.locals.last().cloned().expect("local stack underflow");
        let idx = current_locals.len();
        self.ensure_local_slots(idx + bindings.len());

        let mut let_locals = current_locals;
        let_locals.extend(bindings.iter().map(|binding| binding.symbol.clone()));
        self.locals.push(let_locals);

        for (offset, Binding { init, .. }) in bindings.iter().enumerate() {
            self.compile(init, false)?;
            self.insts.push(Instruction::new(StoreLocal, idx + offset));
        }

        self.compile(body, tail)?;
        self.locals.pop().expect("local stack underflow");
        Ok(())
    }
    fn compile_letstar(&mut self, LetStarExpr(base): &LetStarExpr, tail: bool) -> Res<()> {
        let LetBase { bindings, body } = base;
        let current_locals = self.locals.last().cloned().expect("local stack underflow");
        let idx = current_locals.len();
        self.ensure_local_slots(idx + bindings.len());

        let mut visible_locals = current_locals;
        for (offset, Binding { symbol, init }) in bindings.iter().enumerate() {
            self.locals.push(visible_locals.clone());
            self.compile(init, false)?;
            self.locals.pop().expect("local stack underflow");
            self.insts.push(Instruction::new(StoreLocal, idx + offset));
            visible_locals.push(symbol.clone());
        }

        self.locals.push(visible_locals);
        self.compile(body, tail)?;
        self.locals.pop().expect("local stack underflow");
        Ok(())
    }
    fn ensure_local_slots(&mut self, required_slots: usize) {
        let current_slot = self.slots.last_mut().expect("slot stack underflow");
        if required_slots > *current_slot {
            *current_slot = required_slots;
        }
    }
    fn compile_define(&mut self, DefineExpr { id, value }: &DefineExpr) -> Res<()> {
        if self.locals.len() != 1 {
            return Err(EvalError::Reason(
                "define in lambda/let is not allowed".to_string(),
            ));
        }
        self.compile(value, false)?;
        let idx = self.add_const(ScmValue::Symbol(id.clone()));
        self.insts.push(Instruction::new(StoreGlobal, idx));
        Ok(())
    }
    fn compile_set(&mut self, SetExpr { id, value }: &SetExpr) -> Res<()> {
        self.compile(value, false)?;
        match self.resolve_symbol(id) {
            SymbolAccess::Local(idx) => self.insts.push(Instruction::new(StoreLocal, idx)),
            SymbolAccess::UpValue(idx) => self.insts.push(Instruction::new(StoreUpValue, idx)),
            SymbolAccess::Global(idx) => self.insts.push(Instruction::new(SetGlobal, idx)),
        }
        self.insts.push(Instruction::new(Void, 0));
        Ok(())
    }
    fn compile_lambda(&mut self, LambdaExpr { param: args, body }: &LambdaExpr) -> Res<()> {
        let jump_idx = self.insts.len();
        self.insts.push(Instruction::new(Jmp, 0));

        self.locals.push(args.clone());
        self.slots.push(args.len());
        self.frees.push(vec![]);
        let ip = self.insts.len();
        let arity = args.len();
        self.compile(body, true)?;
        self.insts.push(Instruction::new(Return, 0));

        let over_body_ip = self.insts.len();
        self.insts[jump_idx].payload = over_body_ip;
        self.locals.pop().unwrap();
        let slot = self.slots.pop().unwrap();
        let current_free = self.frees.pop().expect("free underflow");
        for sym in &current_free {
            self.compile_capture_symbol(sym);
        }
        let closure = Closure {
            arity,
            ip,
            upvalues: None,
            up_counts: current_free.len(),
            slot,
        };
        let payload = self.add_const(ScmValue::Closure(closure));
        self.insts.push(Instruction::new(NewClosure, payload));
        Ok(())
    }
    fn compile_capture_symbol(&mut self, sym: &String) {
        match self.resolve_symbol(sym) {
            SymbolAccess::Local(idx) => self.insts.push(Instruction::new(CaptureLocal, idx)),
            SymbolAccess::UpValue(idx) => self.insts.push(Instruction::new(CaptureUpValue, idx)),
            SymbolAccess::Global(_) => {
                panic!("attempted to capture global symbol `{}` as an upvalue", sym)
            }
        }
    }
    fn compile_symbol(&mut self, sym: &String) {
        match self.resolve_symbol(sym) {
            SymbolAccess::Local(idx) => self.insts.push(Instruction::new(LoadLocal, idx)),
            SymbolAccess::UpValue(idx) => self.insts.push(Instruction::new(LoadUpValue, idx)),
            SymbolAccess::Global(idx) => self.insts.push(Instruction::new(LoadGlobal, idx)),
        }
    }

    fn resolve_symbol(&mut self, sym: &String) -> SymbolAccess {
        if let Some(current_local) = self.locals.last() {
            if let Some(idx) = current_local.iter().rposition(|s| s == sym) {
                return SymbolAccess::Local(idx);
            }

            let current_frees = self.frees.last_mut().unwrap();
            if let Some(idx) = current_frees.iter().position(|s| s == sym) {
                return SymbolAccess::UpValue(idx);
            }

            let is_in_outer_scope = self
                .locals
                .iter()
                .rev()
                .skip(1)
                .any(|scope| scope.iter().any(|s| s == sym));

            if is_in_outer_scope {
                let idx = current_frees.len();
                current_frees.push(sym.clone());
                return SymbolAccess::UpValue(idx);
            }
        }

        let idx = self.add_const(ScmValue::Symbol(sym.clone()));
        SymbolAccess::Global(idx)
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
        compiler.compile(&Expr::If(if_expr), false).unwrap();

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
        compiler.compile(&Expr::If(if_expr), false).unwrap();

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
        compiler.compile(&Expr::If(if_expr), false).unwrap();

        let expected_insts =
            expect!["[(False 0),(JmpIfFalse 6),(Const 0),(Const 1),(Add 2),(Jmp 7),(Void 0),]"];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect!["[Number(Real(Exact(Int(7)))), Number(Real(Exact(Int(8))))]"];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_begin_discards_intermediate_values() {
        let expr = Expr::Begin(vec![
            Expr::Number(Number::from_int(1)),
            Expr::Number(Number::from_int(2)),
            Expr::Number(Number::from_int(3)),
        ]);

        let mut compiler = Compiler::new();
        compiler.compile(&expr, false).unwrap();

        let expected_insts = expect!["[(Const 0),(Pop 0),(Const 1),(Pop 0),(Const 2),]"];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect![
            "[Number(Real(Exact(Int(1)))), Number(Real(Exact(Int(2)))), Number(Real(Exact(Int(3))))]"
        ];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_empty_begin_produces_void() {
        let expr = Expr::Begin(vec![]);

        let mut compiler = Compiler::new();
        compiler.compile(&expr, false).unwrap();

        let expected_insts = expect!["[(Void 0),]"];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect!["[]"];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_global_set() {
        let expr = Expr::Set(Box::new(SetExpr {
            id: "x".to_string(),
            value: Expr::Number(Number::from_int(1)),
        }));

        let mut compiler = Compiler::new();
        compiler.compile(&expr, false).unwrap();

        let expected_insts = expect!["[(Const 0),(SetGlobal 1),(Void 0),]"];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect!["[Number(Real(Exact(Int(1)))), Symbol(\"x\")]"];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_fixed_arity_intrinsic() {
        let expr = Expr::Apply(Box::new(ApplyExpr {
            func: Expr::Symbol("cons".to_string()),
            args: vec![
                Expr::Number(Number::from_int(1)),
                Expr::Number(Number::from_int(2)),
            ],
        }));

        let mut compiler = Compiler::new();
        compiler.compile(&expr, false).unwrap();

        let expected_insts = expect!["[(Const 0),(Const 1),(Cons 0),]"];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect!["[Number(Real(Exact(Int(1)))), Number(Real(Exact(Int(2))))]"];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_non_intrinsic_still_uses_call() {
        let expr = Expr::Apply(Box::new(ApplyExpr {
            func: Expr::Symbol("foo".to_string()),
            args: vec![Expr::Number(Number::from_int(1))],
        }));

        let mut compiler = Compiler::new();
        compiler.compile(&expr, false).unwrap();

        let expected_insts = expect!["[(LoadGlobal 0),(Const 1),(Call 1),]"];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect!["[Symbol(\"foo\"), Number(Real(Exact(Int(1))))]"];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_lambda_body_call_uses_tailcall() {
        let expr = Expr::Lambda(Box::new(LambdaExpr {
            param: vec!["x".to_string()],
            body: Expr::Apply(Box::new(ApplyExpr {
                func: Expr::Symbol("foo".to_string()),
                args: vec![Expr::Symbol("x".to_string())],
            })),
        }));

        let mut compiler = Compiler::new();
        compiler.compile(&expr, false).unwrap();

        let expected_insts = expect![
            "[(Jmp 5),(LoadGlobal 0),(LoadLocal 0),(TailCall 1),(Return 0),(NewClosure 1),]"
        ];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect![
            "[Symbol(\"foo\"), Closure(Closure { arity: 1, ip: 1, upvalues: None, up_counts: 0, slot: 1 })]"
        ];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_lambda_begin_body_only_tails_last_expr() {
        let expr = Expr::Lambda(Box::new(LambdaExpr {
            param: vec!["x".to_string()],
            body: Expr::Begin(vec![
                Expr::Apply(Box::new(ApplyExpr {
                    func: Expr::Symbol("foo".to_string()),
                    args: vec![Expr::Symbol("x".to_string())],
                })),
                Expr::Apply(Box::new(ApplyExpr {
                    func: Expr::Symbol("bar".to_string()),
                    args: vec![Expr::Symbol("x".to_string())],
                })),
            ]),
        }));

        let mut compiler = Compiler::new();
        compiler.compile(&expr, false).unwrap();

        let expected_insts = expect![
            "[(Jmp 9),(LoadGlobal 0),(LoadLocal 0),(Call 1),(Pop 0),(LoadGlobal 1),(LoadLocal 0),(TailCall 1),(Return 0),(NewClosure 2),]"
        ];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect![
            "[Symbol(\"foo\"), Symbol(\"bar\"), Closure(Closure { arity: 1, ip: 1, upvalues: None, up_counts: 0, slot: 1 })]"
        ];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_nested_lambda_captures_outer_local_cell() {
        let expr = Expr::Lambda(Box::new(LambdaExpr {
            param: vec!["x".to_string()],
            body: Expr::Lambda(Box::new(LambdaExpr {
                param: vec![],
                body: Expr::Symbol("x".to_string()),
            })),
        }));

        let mut compiler = Compiler::new();
        compiler.compile(&expr, false).unwrap();

        let expected_insts = expect![
            "[(Jmp 7),(Jmp 4),(LoadUpValue 0),(Return 0),(CaptureLocal 0),(NewClosure 0),(Return 0),(NewClosure 1),]"
        ];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect![
            "[Closure(Closure { arity: 0, ip: 2, upvalues: None, up_counts: 1, slot: 0 }), Closure(Closure { arity: 1, ip: 1, upvalues: None, up_counts: 0, slot: 1 })]"
        ];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_if_tail_branches_use_tailcall() {
        let expr = Expr::Lambda(Box::new(LambdaExpr {
            param: vec!["x".to_string()],
            body: Expr::If(Box::new(IfExpr {
                cond: Expr::Symbol("x".to_string()),
                then_branch: Expr::Apply(Box::new(ApplyExpr {
                    func: Expr::Symbol("foo".to_string()),
                    args: vec![Expr::Symbol("x".to_string())],
                })),
                else_branch: Some(Expr::Apply(Box::new(ApplyExpr {
                    func: Expr::Symbol("bar".to_string()),
                    args: vec![Expr::Symbol("x".to_string())],
                }))),
            })),
        }));

        let mut compiler = Compiler::new();
        compiler.compile(&expr, false).unwrap();

        let expected_insts = expect![
            "[(Jmp 11),(LoadLocal 0),(JmpIfFalse 7),(LoadGlobal 0),(LoadLocal 0),(TailCall 1),(Jmp 10),(LoadGlobal 1),(LoadLocal 0),(TailCall 1),(Return 0),(NewClosure 2),]"
        ];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect![
            "[Symbol(\"foo\"), Symbol(\"bar\"), Closure(Closure { arity: 1, ip: 1, upvalues: None, up_counts: 0, slot: 1 })]"
        ];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_only_outer_tail_position_uses_tailcall() {
        let expr = Expr::Lambda(Box::new(LambdaExpr {
            param: vec!["x".to_string()],
            body: Expr::Apply(Box::new(ApplyExpr {
                func: Expr::Apply(Box::new(ApplyExpr {
                    func: Expr::Symbol("foo".to_string()),
                    args: vec![Expr::Symbol("x".to_string())],
                })),
                args: vec![Expr::Apply(Box::new(ApplyExpr {
                    func: Expr::Symbol("bar".to_string()),
                    args: vec![Expr::Symbol("x".to_string())],
                }))],
            })),
        }));

        let mut compiler = Compiler::new();
        compiler.compile(&expr, false).unwrap();

        let expected_insts = expect![
            "[(Jmp 9),(LoadGlobal 0),(LoadLocal 0),(Call 1),(LoadGlobal 1),(LoadLocal 0),(Call 1),(TailCall 1),(Return 0),(NewClosure 2),]"
        ];
        expected_insts.assert_eq(&insts_to_string(&compiler.insts));
        let expected_const = expect![
            "[Symbol(\"foo\"), Symbol(\"bar\"), Closure(Closure { arity: 1, ip: 1, upvalues: None, up_counts: 0, slot: 1 })]"
        ];
        expected_const.assert_eq(&format!("{:?}", compiler.consts));
    }

    #[test]
    fn test_compile_intrinsic_arity_mismatch_returns_error() {
        let expr = Expr::Apply(Box::new(ApplyExpr {
            func: Expr::Symbol("car".to_string()),
            args: vec![
                Expr::Number(Number::from_int(1)),
                Expr::Number(Number::from_int(2)),
            ],
        }));

        let mut compiler = Compiler::new();
        let err = compiler.compile(&expr, false).unwrap_err();

        assert_eq!(err.to_string(), "intrinsic `car` expects 1 args, got 2");
        assert!(compiler.insts.is_empty());
        assert!(compiler.consts.is_empty());
    }
}
