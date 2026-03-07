pub mod compiler;
pub mod opcode;
use std::{cell::RefCell, collections::HashMap, fmt::Display, rc::Rc};

use num_traits::ToPrimitive;

use crate::{
    error::EvalError,
    num::{ExactReal, Number, Real},
    value::{self, BindingCell, Closure, ScmValue},
    vm::opcode::Opcode,
};

type Res<T> = Result<T, EvalError>;
#[allow(dead_code)]
pub struct VmCore {
    /// constant map
    pub constmap: Vec<ScmValue>,

    /// instructions
    pub insts: Vec<Instruction>,

    /// 全局变量
    pub globals: HashMap<String, ScmValue>,
    pub ip: usize,
    pub sp: usize,
    pub stack: Vec<ScmValue>,
    pub locals: Vec<BindingCell>,
    pub frames: Vec<StackFrame>,
    pub captures: Vec<BindingCell>,
    pub upvalues: Option<Rc<Vec<BindingCell>>>,
}
#[derive(Clone, Copy, Debug)]
pub struct Instruction {
    op: Opcode,
    payload: usize,
}
impl Instruction {
    pub fn new(op: Opcode, payload: usize) -> Self {
        Self { op, payload }
    }
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({} {})", self.op, self.payload)
    }
}
#[allow(dead_code)]
pub struct StackFrame {
    ip: usize,
    sp: usize,
    locals: Vec<BindingCell>,
    upvalues: Option<Rc<Vec<BindingCell>>>,
}
impl VmCore {
    fn new_binding(value: ScmValue) -> BindingCell {
        Rc::new(RefCell::new(value))
    }

    fn pop_stack(&mut self, context: &str) -> Res<ScmValue> {
        self.stack
            .pop()
            .ok_or_else(|| EvalError::Reason(format!("stack underflow in {}", context)))
    }

    fn pop_n_numbers(&mut self, n: usize, op_name: &'static str) -> Res<Vec<crate::num::Number>> {
        let mut values = Vec::with_capacity(n);
        for _ in 0..n {
            let value = self.pop_stack(op_name)?;
            let ScmValue::Number(number) = value else {
                return Err(EvalError::TypeError {
                    expected: "number",
                    got: value.to_string(),
                });
            };
            values.push(number);
        }
        values.reverse();
        Ok(values)
    }

    fn number_to_usize(number: &Number) -> Option<usize> {
        match number {
            Number::Real(Real::Exact(ExactReal::Int(value))) => value.to_usize(),
            _ => None,
        }
    }

    fn pop_index(&mut self, op_name: &'static str) -> Res<usize> {
        let value = self.pop_stack(op_name)?;
        let ScmValue::Number(number) = value else {
            return Err(EvalError::TypeError {
                expected: "exact non-negative integer",
                got: value.to_string(),
            });
        };

        Self::number_to_usize(&number).ok_or_else(|| EvalError::TypeError {
            expected: "exact non-negative integer",
            got: number.to_string(),
        })
    }

    fn symbol_name(&self, payload: usize, context: &'static str) -> Res<String> {
        let sym = self.constmap.get(payload).ok_or_else(|| {
            EvalError::Reason(format!("const payload out of bounds: {}", payload))
        })?;
        if let ScmValue::Symbol(s) = sym {
            Ok(s.clone())
        } else {
            Err(EvalError::Reason(format!(
                "{} payload is not a symbol",
                context
            )))
        }
    }

    pub fn run(&mut self) -> Res<ScmValue> {
        use Opcode::*;
        loop {
            if self.ip >= self.insts.len() {
                return Err(EvalError::Reason(
                    "instruction pointer out of bounds".to_string(),
                ));
            }
            let inst = self.insts[self.ip];
            self.ip += 1;
            let payload = inst.payload;
            match inst.op {
                Const => {
                    let v = self.constmap.get(payload).ok_or_else(|| {
                        EvalError::Reason(format!("const payload out of bounds: {}", payload))
                    })?;
                    let v = v.clone();
                    self.stack.push(v);
                }
                Halt => {
                    return Ok(self.stack.pop().unwrap_or(ScmValue::Void));
                }
                Add => {
                    let mut sum = crate::num::Number::zero();
                    for _ in 0..payload {
                        let v = self.pop_stack("Add")?;
                        match v {
                            ScmValue::Number(n) => {
                                sum = sum + n;
                            }
                            other => {
                                return Err(EvalError::TypeError {
                                    expected: "number",
                                    got: other.to_string(),
                                });
                            }
                        }
                    }
                    self.stack.push(ScmValue::Number(sum));
                }
                Sub => {
                    if payload == 0 {
                        return Err(EvalError::ArityError {
                            expected: "at least 1",
                            got: 0,
                        });
                    }
                    let mut args = self.pop_n_numbers(payload, "Sub")?;
                    let first = args.remove(0);
                    let acc = if args.is_empty() {
                        first.neg()
                    } else {
                        args.into_iter().fold(first, |acc, arg| acc - arg)
                    };
                    self.stack.push(ScmValue::Number(acc));
                }
                Mul => {
                    let args = self.pop_n_numbers(payload, "Mul")?;
                    let acc = args
                        .into_iter()
                        .fold(crate::num::Number::one(), |acc, arg| acc * arg);
                    self.stack.push(ScmValue::Number(acc));
                }
                Div => {
                    if payload == 0 {
                        return Err(EvalError::ArityError {
                            expected: "at least 1",
                            got: 0,
                        });
                    }
                    let mut args = self.pop_n_numbers(payload, "Div")?;
                    let first = args.remove(0);
                    let acc = if args.is_empty() {
                        crate::num::Number::one() / first
                    } else {
                        args.into_iter().fold(first, |acc, arg| acc / arg)
                    };
                    self.stack.push(ScmValue::Number(acc));
                }
                Pop => {
                    self.stack.pop();
                }
                True => {
                    self.stack.push(ScmValue::Boolean(true));
                }
                False => {
                    self.stack.push(ScmValue::Boolean(false));
                }
                Void => {
                    self.stack.push(ScmValue::Void);
                }
                Nil => {
                    self.stack.push(ScmValue::Nil);
                }
                Jmp => {
                    self.ip = payload;
                }
                JmpIfFalse => {
                    let v = self.pop_stack("JmpIfFalse")?;
                    if let ScmValue::Boolean(false) = v {
                        self.ip = payload;
                    }
                }
                StoreGlobal => {
                    let symbol = self.symbol_name(payload, "StoreGlobal")?;
                    let v = self.pop_stack("StoreGlobal")?;
                    self.globals.insert(symbol, v);
                }
                SetGlobal => {
                    let symbol = self.symbol_name(payload, "SetGlobal")?;
                    let v = self.pop_stack("SetGlobal")?;
                    let slot = self
                        .globals
                        .get_mut(&symbol)
                        .ok_or_else(|| EvalError::UndefinedSymbol(symbol.clone()))?;
                    *slot = v;
                }
                LoadGlobal => {
                    let symbol = self.symbol_name(payload, "LoadGlobal")?;
                    let v = self
                        .globals
                        .get(&symbol)
                        .cloned()
                        .ok_or_else(|| EvalError::UndefinedSymbol(symbol.clone()))?;
                    self.stack.push(v);
                }
                Call => {
                    if self.stack.len() < payload + 1 {
                        return Err(EvalError::Reason("stack underflow in Call".to_string()));
                    }
                    let call_sp = self.stack.len() - 1 - payload;
                    let callee =
                        self.stack.get(call_sp).cloned().ok_or_else(|| {
                            EvalError::Reason("stack underflow in Call".to_string())
                        })?;

                    match callee {
                        ScmValue::Closure(closure) => {
                            let value::Closure {
                                arity,
                                ip,
                                upvalues,
                                slot,
                                ..
                            } = closure;
                            if payload != arity {
                                return Err(EvalError::ArityError {
                                    expected: "closure arity",
                                    got: payload,
                                });
                            }
                            let frame = StackFrame {
                                ip: self.ip,
                                sp: self.sp,
                                locals: std::mem::take(&mut self.locals),
                                upvalues: self.upvalues.take(),
                            };
                            let args = self.stack[(call_sp + 1)..].to_vec();
                            self.upvalues = upvalues.clone();
                            self.frames.push(frame);
                            self.locals = args.into_iter().map(Self::new_binding).collect();
                            self.locals
                                .resize_with(slot, || Self::new_binding(ScmValue::default()));
                            self.sp = call_sp;
                            self.ip = ip;
                        }
                        ScmValue::Builtin(func) => {
                            let args = self.stack[(call_sp + 1)..].to_vec();
                            self.stack.truncate(call_sp);
                            let ret = func(args)?;
                            self.stack.push(ret);
                        }
                        other => {
                            return Err(EvalError::NotAFunction(other.to_string()));
                        }
                    }
                }
                Return => {
                    let ret_v = self.pop_stack("Return")?;
                    let frame = self
                        .frames
                        .pop()
                        .ok_or_else(|| EvalError::Reason("return without frame".to_string()))?;
                    self.stack.truncate(self.sp);
                    self.ip = frame.ip;
                    self.sp = frame.sp;
                    self.locals = frame.locals;
                    self.upvalues = frame.upvalues;
                    self.stack.push(ret_v);
                }
                LoadLocal => {
                    let slot = self.locals.get(payload).ok_or_else(|| {
                        EvalError::Reason("local index out of bounds".to_string())
                    })?;
                    self.stack.push(slot.borrow().clone());
                }
                StoreLocal => {
                    let v = self.pop_stack("StoreLocal")?;
                    let slot = self.locals.get(payload).ok_or_else(|| {
                        EvalError::Reason("local index out of bounds".to_string())
                    })?;
                    *slot.borrow_mut() = v;
                }
                CaptureLocal => {
                    let slot = self.locals.get(payload).ok_or_else(|| {
                        EvalError::Reason("local index out of bounds".to_string())
                    })?;
                    self.captures.push(slot.clone());
                }
                LoadUpValue => {
                    let upvalues = self.upvalues.as_ref().ok_or_else(|| {
                        EvalError::Reason("no upvalues in current frame".to_string())
                    })?;
                    let v = upvalues.get(payload).ok_or_else(|| {
                        EvalError::Reason("upvalue index out of bounds".to_string())
                    })?;
                    self.stack.push(v.borrow().clone());
                }
                StoreUpValue => {
                    let v = self.pop_stack("StoreUpValue")?;
                    let upvalues = self.upvalues.as_ref().ok_or_else(|| {
                        EvalError::Reason("no upvalues in current frame".to_string())
                    })?;
                    let slot = upvalues.get(payload).ok_or_else(|| {
                        EvalError::Reason("upvalue index out of bounds".to_string())
                    })?;
                    *slot.borrow_mut() = v;
                }
                CaptureUpValue => {
                    let upvalues = self.upvalues.as_ref().ok_or_else(|| {
                        EvalError::Reason("no upvalues in current frame".to_string())
                    })?;
                    let slot = upvalues.get(payload).ok_or_else(|| {
                        EvalError::Reason("upvalue index out of bounds".to_string())
                    })?;
                    self.captures.push(slot.clone());
                }
                NewClosure => {
                    let v = self
                        .constmap
                        .get(payload)
                        .ok_or_else(|| {
                            EvalError::Reason(format!("const payload out of bounds: {}", payload))
                        })?
                        .clone();
                    if let ScmValue::Closure(Closure {
                        arity,
                        ip,
                        up_counts,
                        slot,
                        ..
                    }) = v
                    {
                        let mut upvalues = vec![];

                        for _ in 0..up_counts {
                            let slot = if let Some(slot) = self.captures.pop() {
                                slot
                            } else {
                                Self::new_binding(self.pop_stack("NewClosure")?)
                            };
                            upvalues.push(slot);
                        }
                        upvalues.reverse();
                        let v = ScmValue::Closure(Closure {
                            arity,
                            ip,
                            upvalues: Some(Rc::new(upvalues)),
                            up_counts,
                            slot,
                        });
                        self.stack.push(v);
                    } else {
                        return Err(EvalError::Reason(
                            "NewClosure payload is not closure".to_string(),
                        ));
                    }
                }
                Cons => {
                    let cdr = self.pop_stack("Cons")?;
                    let car = self.pop_stack("Cons")?;
                    self.stack.push(ScmValue::Pair(Rc::new(car), Rc::new(cdr)));
                }
                Car => {
                    let pair = self.pop_stack("Car")?;
                    match pair {
                        ScmValue::Pair(car, _) => self.stack.push(car.as_ref().clone()),
                        other => {
                            return Err(EvalError::TypeError {
                                expected: "pair",
                                got: other.to_string(),
                            });
                        }
                    }
                }
                Cdr => {
                    let pair = self.pop_stack("Cdr")?;
                    match pair {
                        ScmValue::Pair(_, cdr) => self.stack.push(cdr.as_ref().clone()),
                        other => {
                            return Err(EvalError::TypeError {
                                expected: "pair",
                                got: other.to_string(),
                            });
                        }
                    }
                }
                PopN => {
                    for _ in 0..payload {
                        self.pop_stack("PopN")?;
                    }
                }
                Dup => {
                    let top = self.pop_stack("Dup")?;
                    self.stack.push(top.clone());
                    self.stack.push(top);
                }
                Swap => {
                    let first = self.pop_stack("Swap first")?;
                    let second = self.pop_stack("Swap second")?;
                    self.stack.push(first);
                    self.stack.push(second);
                }
                Nop => {}
                JmpIfTrue => {
                    let cond = self.pop_stack("JmpIfTure")?;
                    if let ScmValue::Boolean(false) = cond {
                        //do nothing
                    } else {
                        self.ip = payload;
                    }
                }
                JmpIfNil => {
                    let cond = self.pop_stack("JmpIfNil")?;
                    if let ScmValue::Nil = cond {
                        self.ip = payload;
                    }
                }
                VectorLen => {
                    let vec = self.pop_stack("VectorLen")?;
                    match vec {
                        ScmValue::Vec(vec) => {
                            let res = ScmValue::Number(Number::from_int(vec.len() as i64));
                            self.stack.push(res);
                        }
                        other => {
                            return Err(EvalError::TypeError {
                                expected: "vec",
                                got: other.to_string(),
                            });
                        }
                    }
                }
                Eq => {
                    self.eq_impl()?;
                }
                op @ (Lt | Gt | Le | Ge) => {
                    self.order_impl(op)?;
                }
                TailCall => {
                    if self.stack.len() < payload + 1 {
                        return Err(EvalError::Reason("stack underflow in TailCall".to_string()));
                    }
                    let call_sp = self.stack.len() - 1 - payload;
                    let callee = self.stack.get(call_sp).cloned().ok_or_else(|| {
                        EvalError::Reason("stack underflow in TailCall".to_string())
                    })?;
                    match callee {
                        ScmValue::Closure(closure) => {
                            let value::Closure {
                                arity,
                                ip,
                                upvalues,
                                slot,
                                ..
                            } = closure;
                            if payload != arity {
                                return Err(EvalError::ArityError {
                                    expected: "closure arity",
                                    got: payload,
                                });
                            }
                            let args = self.stack[(call_sp + 1)..].to_vec();
                            self.stack.drain(self.sp..call_sp);
                            self.locals = args.into_iter().map(Self::new_binding).collect();
                            self.locals
                                .resize_with(slot, || Self::new_binding(ScmValue::default()));
                            self.ip = ip;
                            self.upvalues = upvalues.clone();
                        }
                        ScmValue::Builtin(func) => {
                            let args = self.stack[(call_sp + 1)..].to_vec();
                            self.stack.truncate(self.sp);
                            let ret = func(args)?;
                            self.stack.push(ret);
                            let frame = self.frames.pop().ok_or_else(|| {
                                EvalError::Reason(
                                    "stack frame underflow in tailcall builtin".into(),
                                )
                            })?;
                            self.ip = frame.ip;
                            self.sp = frame.sp;
                            self.locals = frame.locals;
                            self.upvalues = frame.upvalues;
                        }
                        other => {
                            return Err(EvalError::NotAFunction(other.to_string()));
                        }
                    }
                }
                List => {
                    let mut list = ScmValue::Nil;
                    for _ in 0..payload {
                        let value = self.pop_stack("List")?;
                        list = ScmValue::Pair(Rc::new(value), Rc::new(list));
                    }
                    self.stack.push(list);
                }
                MakeVector => {
                    let mut values = Vec::with_capacity(payload);
                    for _ in 0..payload {
                        values.push(self.pop_stack("MakeVector")?);
                    }
                    values.reverse();
                    self.stack.push(ScmValue::Vec(values));
                }
                VectorRef => {
                    let index = self.pop_index("VectorRef")?;
                    let vec = self.pop_stack("VectorRef")?;
                    match vec {
                        ScmValue::Vec(values) => {
                            let value = values.get(index).cloned().ok_or_else(|| {
                                EvalError::Reason("vector index out of bounds".to_string())
                            })?;
                            self.stack.push(value);
                        }
                        other => {
                            return Err(EvalError::TypeError {
                                expected: "vector",
                                got: other.to_string(),
                            });
                        }
                    }
                }
                ByteVecRef => {
                    let index = self.pop_index("ByteVecRef")?;
                    let bytevec = self.pop_stack("ByteVecRef")?;
                    match bytevec {
                        ScmValue::ByteVec(values) => {
                            let value = values.get(index).copied().ok_or_else(|| {
                                EvalError::Reason("bytevector index out of bounds".to_string())
                            })?;
                            self.stack
                                .push(ScmValue::Number(Number::from_int(i64::from(value))));
                        }
                        other => {
                            return Err(EvalError::TypeError {
                                expected: "bytevector",
                                got: other.to_string(),
                            });
                        }
                    }
                }
                ByteVecLen => {
                    let bytevec = self.pop_stack("ByteVecLen")?;
                    match bytevec {
                        ScmValue::ByteVec(values) => {
                            let len = ScmValue::Number(Number::from_int(values.len() as i64));
                            self.stack.push(len);
                        }
                        other => {
                            return Err(EvalError::TypeError {
                                expected: "bytevector",
                                got: other.to_string(),
                            });
                        }
                    }
                }
                Not => {
                    let value = self.pop_stack("Not")?;
                    let result = matches!(value, ScmValue::Boolean(false));
                    self.stack.push(ScmValue::Boolean(result));
                }

                op @ (IsNil | IsNull | IsPair | IsNumber | IsBoolean | IsSymbol | IsString
                | IsVector | IsByteVec | IsClosure) => {
                    self.is_type_impl(op)?;
                }
            }
        }
    }
    pub fn new(insts: Vec<Instruction>, constmap: Vec<ScmValue>) -> Self {
        Self::with_state(insts, constmap, HashMap::new(), 0, 0)
    }

    pub fn with_state(
        insts: Vec<Instruction>,
        constmap: Vec<ScmValue>,
        globals: HashMap<String, ScmValue>,
        ip: usize,
        slots: usize,
    ) -> Self {
        Self {
            constmap,
            insts,
            ip,
            sp: 0,
            stack: vec![],
            locals: (0..slots)
                .map(|_| Self::new_binding(Default::default()))
                .collect(),
            frames: vec![],
            captures: vec![],
            globals,
            upvalues: None,
        }
    }

    pub fn into_globals(self) -> HashMap<String, ScmValue> {
        self.globals
    }

    fn eq_impl(&mut self) -> Res<()> {
        let rhs = self.pop_stack("Cmp rhs")?;
        let lhs = self.pop_stack("Cmp lhs")?;
        let val = ScmValue::Boolean(lhs == rhs);
        self.stack.push(val);
        Ok(())
    }
    fn order_impl(&mut self, op: Opcode) -> Res<()> {
        let rhs = self.pop_stack("Cmp rhs")?;
        let lhs = self.pop_stack("Cmp lhs")?;
        let ScmValue::Number(lhs) = lhs else {
            return Err(EvalError::TypeError {
                expected: "number",
                got: lhs.to_string(),
            });
        };
        let ScmValue::Number(rhs) = rhs else {
            return Err(EvalError::TypeError {
                expected: "number",
                got: rhs.to_string(),
            });
        };
        use Opcode::*;
        let res = match op {
            Gt => lhs > rhs,
            Lt => lhs < rhs,
            Ge => lhs >= rhs,
            Le => lhs <= rhs,
            _ => unreachable!(),
        };

        self.stack.push(ScmValue::Boolean(res));
        Ok(())
    }
    fn is_type_impl(&mut self, op: Opcode) -> Res<()> {
        use Opcode::*;

        let value = self.pop_stack("IsType")?;
        let is_match = match op {
            IsNil | IsNull => matches!(value, ScmValue::Nil),
            IsPair => matches!(value, ScmValue::Pair(_, _)),
            IsNumber => matches!(value, ScmValue::Number(_)),
            IsBoolean => matches!(value, ScmValue::Boolean(_)),
            IsSymbol => matches!(value, ScmValue::Symbol(_)),
            IsString => matches!(value, ScmValue::Str(_)),
            IsVector => matches!(value, ScmValue::Vec(_)),
            IsByteVec => matches!(value, ScmValue::ByteVec(_)),
            IsClosure => matches!(value, ScmValue::Closure(_) | ScmValue::Builtin(_)),
            _ => unreachable!(),
        };

        self.stack.push(ScmValue::Boolean(is_match));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::num::Number;

    use super::*;
    use crate::vm::Opcode::*;

    fn build_insts(pairs: Vec<(Opcode, usize)>) -> Vec<Instruction> {
        pairs
            .into_iter()
            .map(|(op, payload)| Instruction::new(op, payload))
            .collect()
    }

    fn build_consts(values: Vec<ScmValue>) -> Vec<ScmValue> {
        values
    }

    fn run_vm(insts: Vec<Instruction>, consts: Vec<ScmValue>) -> ScmValue {
        let mut vm = VmCore::new(insts, consts);
        vm.run().unwrap()
    }

    fn run_vm_result(
        insts: Vec<Instruction>,
        consts: Vec<ScmValue>,
    ) -> Result<ScmValue, EvalError> {
        let mut vm = VmCore::new(insts, consts);
        vm.run()
    }

    #[test]
    fn test_add_opcode() {
        let insts = build_insts(vec![
            (Opcode::Const, 0),
            (Opcode::Const, 1),
            (Opcode::Add, 2),
            (Opcode::Halt, 0),
        ]);
        let consts = vec![
            ScmValue::Number(Number::from_inexact(3.0)),
            ScmValue::Number(Number::from_inexact(5.0)),
        ];
        let mut vm = VmCore::new(insts, consts);
        let result = vm.run().unwrap();
        assert_eq!(result, ScmValue::Number(Number::from_inexact(8.0)));
    }

    #[test]
    fn test_define_and_if() {
        let insts = build_insts(vec![
            (Opcode::False, 0),
            (Opcode::StoreGlobal, 0),
            (Opcode::LoadGlobal, 0),
            (Opcode::JmpIfFalse, 6),
            (Opcode::Const, 1),
            (Opcode::Jmp, 7),
            (Opcode::Const, 2),
            (Opcode::Halt, 0),
        ]);
        let consts = vec![
            ScmValue::Symbol("x".to_string()),
            ScmValue::Number(Number::from_inexact(1.0)),
            ScmValue::Number(Number::from_inexact(2.0)),
        ];
        let mut vm = VmCore::new(insts, consts);
        let result = vm.run().unwrap();
        assert_eq!(result, ScmValue::Number(Number::from_inexact(2.0)));
    }

    #[test]
    #[allow(unreachable_code, unused_variables)]
    fn test_call_return() {
        let insts = build_insts(vec![
            (Const, 1),
            (StoreGlobal, 0),
            (LoadGlobal, 0),
            (Const, 2),
            (Const, 3),
            (Call, 2),
            (Halt, 0),
            (LoadLocal, 0),
            (LoadLocal, 1),
            (Opcode::Add, 2),
            (Return, 0),
        ]);
        let closure = Closure {
            arity: 2,
            ip: 7,
            upvalues: None,
            up_counts: 0,
            slot: 2,
        };
        let consts = vec![
            ScmValue::Symbol("f".into()),
            ScmValue::Closure(closure),
            ScmValue::Number(Number::from_int(5)),
            ScmValue::Number(Number::from_int(6)),
        ];

        let mut vm = VmCore::new(insts, consts);
        let result = vm.run().unwrap();
        assert_eq!(result, ScmValue::Number(Number::from_int(11)));
    }

    #[test]
    fn test_vm_exec_if_true_branch() {
        let insts = build_insts(vec![
            (True, 0),
            (JmpIfFalse, 6),
            (Const, 0),
            (Const, 1),
            (Add, 2),
            (Jmp, 9),
            (Const, 2),
            (Const, 3),
            (Add, 2),
            (Halt, 0),
        ]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(10)),
            ScmValue::Number(Number::from_int(20)),
            ScmValue::Number(Number::from_int(100)),
            ScmValue::Number(Number::from_int(200)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(30)));
    }

    #[test]
    fn test_vm_exec_if_false_branch() {
        let insts = build_insts(vec![
            (False, 0),
            (JmpIfFalse, 6),
            (Const, 0),
            (Const, 1),
            (Add, 2),
            (Jmp, 9),
            (Const, 2),
            (Const, 3),
            (Add, 2),
            (Halt, 0),
        ]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(1)),
            ScmValue::Number(Number::from_int(2)),
            ScmValue::Number(Number::from_int(3)),
            ScmValue::Number(Number::from_int(4)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(7)));
    }

    #[test]
    fn test_vm_exec_if_no_else_false_cond() {
        let insts = build_insts(vec![
            (False, 0),
            (JmpIfFalse, 6),
            (Const, 0),
            (Const, 1),
            (Add, 2),
            (Jmp, 7),
            (Void, 0),
            (Halt, 0),
        ]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(5)),
            ScmValue::Number(Number::from_int(5)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Void);
    }

    #[test]
    fn test_vm_exec_if_no_else_true_cond() {
        let insts = build_insts(vec![
            (True, 0),
            (JmpIfFalse, 6),
            (Const, 0),
            (Const, 1),
            (Add, 2),
            (Jmp, 7),
            (Void, 0),
            (Halt, 0),
        ]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(15)),
            ScmValue::Number(Number::from_int(25)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(40)));
    }

    #[test]
    fn test_vm_exec_pop_opcode() {
        let insts = build_insts(vec![(Const, 0), (Pop, 0), (Const, 1), (Halt, 0)]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(1)),
            ScmValue::Number(Number::from_int(2)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(2)));
    }

    #[test]
    fn test_vm_exec_nil_opcode() {
        let insts = build_insts(vec![(Nil, 0), (Halt, 0)]);
        let consts = build_consts(vec![]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Nil);
    }

    #[test]
    fn test_vm_exec_new_closure_with_upvalues() {
        let insts = build_insts(vec![
            (Const, 0),
            (Const, 1),
            (NewClosure, 2),
            (Call, 0),
            (Halt, 0),
            (LoadUpValue, 0),
            (LoadUpValue, 1),
            (Add, 2),
            (Return, 0),
        ]);
        let closure = Closure {
            arity: 0,
            ip: 5,
            upvalues: None,
            up_counts: 2,
            slot: 0,
        };
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(3)),
            ScmValue::Number(Number::from_int(4)),
            ScmValue::Closure(closure),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(7)));
    }

    #[test]
    fn test_vm_call_local_offsets() {
        let insts = build_insts(vec![
            (Const, 0),
            (Const, 1),
            (Call, 1),
            (Halt, 0),
            (Const, 2),
            (StoreLocal, 0),
            (LoadLocal, 0),
            (Return, 0),
        ]);
        let closure = Closure {
            arity: 1,
            ip: 4,
            upvalues: None,
            up_counts: 0,
            slot: 1,
        };
        let consts = build_consts(vec![
            ScmValue::Closure(closure),
            ScmValue::Number(Number::from_int(7)),
            ScmValue::Number(Number::from_int(99)),
        ]);
        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(99)));
    }

    #[test]
    fn test_vm_tailcall_closure_reuses_current_frame_layout() {
        let insts = build_insts(vec![
            (Const, 0),
            (Const, 1),
            (Call, 1),
            (Halt, 0),
            (Const, 2),
            (LoadLocal, 0),
            (TailCall, 1),
            (LoadLocal, 0),
            (Const, 3),
            (Add, 2),
            (Return, 0),
        ]);
        let f = Closure {
            arity: 1,
            ip: 4,
            upvalues: None,
            up_counts: 0,
            slot: 1,
        };
        let g = Closure {
            arity: 1,
            ip: 7,
            upvalues: None,
            up_counts: 0,
            slot: 1,
        };
        let consts = build_consts(vec![
            ScmValue::Closure(f),
            ScmValue::Number(Number::from_int(7)),
            ScmValue::Closure(g),
            ScmValue::Number(Number::from_int(5)),
        ]);

        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(12)));
    }

    #[test]
    fn test_vm_tailcall_builtin_returns_to_caller() {
        fn sum_builtin(args: Vec<ScmValue>) -> Result<ScmValue, EvalError> {
            let mut total = Number::zero();
            for arg in args {
                let ScmValue::Number(number) = arg else {
                    return Err(EvalError::TypeError {
                        expected: "number",
                        got: arg.to_string(),
                    });
                };
                total = total + number;
            }

            Ok(ScmValue::Number(total))
        }

        let insts = build_insts(vec![
            (Const, 0),
            (Call, 0),
            (Halt, 0),
            (Const, 1),
            (Const, 3),
            (Const, 4),
            (Call, 2),
            (Return, 0),
            (Const, 2),
            (LoadLocal, 0),
            (LoadLocal, 1),
            (TailCall, 2),
        ]);
        let wrapper = Closure {
            arity: 0,
            ip: 3,
            upvalues: None,
            up_counts: 0,
            slot: 0,
        };
        let f = Closure {
            arity: 2,
            ip: 8,
            upvalues: None,
            up_counts: 0,
            slot: 2,
        };
        let consts = build_consts(vec![
            ScmValue::Closure(wrapper),
            ScmValue::Closure(f),
            ScmValue::Builtin(sum_builtin),
            ScmValue::Number(Number::from_int(20)),
            ScmValue::Number(Number::from_int(22)),
        ]);

        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(42)));
    }

    #[test]
    fn test_vm_tailcall_closure_checks_arity() {
        let insts = build_insts(vec![
            (Const, 0),
            (Call, 0),
            (Halt, 0),
            (Const, 1),
            (TailCall, 0),
            (Void, 0),
            (Return, 0),
        ]);
        let f = Closure {
            arity: 0,
            ip: 3,
            upvalues: None,
            up_counts: 0,
            slot: 0,
        };
        let g = Closure {
            arity: 1,
            ip: 5,
            upvalues: None,
            up_counts: 0,
            slot: 1,
        };
        let consts = build_consts(vec![ScmValue::Closure(f), ScmValue::Closure(g)]);

        let err = run_vm_result(insts, consts).unwrap_err();
        assert!(matches!(
            err,
            EvalError::ArityError {
                expected: "closure arity",
                got: 0,
            }
        ));
    }

    #[test]
    fn test_vm_exec_is_number_opcode() {
        let insts = build_insts(vec![(Const, 0), (IsNumber, 0), (Halt, 0)]);
        let consts = build_consts(vec![ScmValue::Number(Number::from_int(42))]);

        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Boolean(true));
    }

    #[test]
    fn test_vm_exec_is_null_opcode() {
        let insts = build_insts(vec![(Nil, 0), (IsNull, 0), (Halt, 0)]);
        let consts = build_consts(vec![]);

        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Boolean(true));
    }

    #[test]
    fn test_vm_exec_is_pair_opcode() {
        let insts = build_insts(vec![
            (Const, 0),
            (Const, 1),
            (Cons, 0),
            (IsPair, 0),
            (Halt, 0),
        ]);
        let consts = build_consts(vec![ScmValue::Number(Number::from_int(1)), ScmValue::Nil]);

        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Boolean(true));
    }

    #[test]
    fn test_vm_exec_is_closure_opcode_for_builtin() {
        fn dummy(_: Vec<ScmValue>) -> Result<ScmValue, EvalError> {
            Ok(ScmValue::Void)
        }

        let insts = build_insts(vec![(Const, 0), (IsClosure, 0), (Halt, 0)]);
        let consts = build_consts(vec![ScmValue::Builtin(dummy)]);

        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Boolean(true));
    }

    #[test]
    fn test_vm_exec_list_opcode() {
        let insts = build_insts(vec![
            (Const, 0),
            (Const, 1),
            (Const, 2),
            (List, 3),
            (Halt, 0),
        ]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(1)),
            ScmValue::Number(Number::from_int(2)),
            ScmValue::Number(Number::from_int(3)),
        ]);

        let result = run_vm(insts, consts);
        let expected = ScmValue::Pair(
            Rc::new(ScmValue::Number(Number::from_int(1))),
            Rc::new(ScmValue::Pair(
                Rc::new(ScmValue::Number(Number::from_int(2))),
                Rc::new(ScmValue::Pair(
                    Rc::new(ScmValue::Number(Number::from_int(3))),
                    Rc::new(ScmValue::Nil),
                )),
            )),
        );

        assert_eq!(result, expected);
    }

    #[test]
    fn test_vm_exec_make_vector_opcode() {
        let insts = build_insts(vec![(Const, 0), (Const, 1), (MakeVector, 2), (Halt, 0)]);
        let consts = build_consts(vec![
            ScmValue::Number(Number::from_int(4)),
            ScmValue::Boolean(true),
        ]);

        let result = run_vm(insts, consts);
        assert_eq!(
            result,
            ScmValue::Vec(vec![
                ScmValue::Number(Number::from_int(4)),
                ScmValue::Boolean(true),
            ])
        );
    }

    #[test]
    fn test_vm_exec_vector_ref_opcode() {
        let insts = build_insts(vec![(Const, 0), (Const, 1), (VectorRef, 0), (Halt, 0)]);
        let consts = build_consts(vec![
            ScmValue::Vec(vec![
                ScmValue::Number(Number::from_int(8)),
                ScmValue::Number(Number::from_int(13)),
            ]),
            ScmValue::Number(Number::from_int(1)),
        ]);

        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(13)));
    }

    #[test]
    fn test_vm_exec_bytevec_ref_opcode() {
        let insts = build_insts(vec![(Const, 0), (Const, 1), (ByteVecRef, 0), (Halt, 0)]);
        let consts = build_consts(vec![
            ScmValue::ByteVec(vec![7, 9, 11]),
            ScmValue::Number(Number::from_int(2)),
        ]);

        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(11)));
    }

    #[test]
    fn test_vm_exec_bytevec_len_opcode() {
        let insts = build_insts(vec![(Const, 0), (ByteVecLen, 0), (Halt, 0)]);
        let consts = build_consts(vec![ScmValue::ByteVec(vec![1, 2, 3, 4])]);

        let result = run_vm(insts, consts);
        assert_eq!(result, ScmValue::Number(Number::from_int(4)));
    }

    #[test]
    fn test_vm_exec_not_opcode() {
        let false_case = run_vm(build_insts(vec![(False, 0), (Not, 0), (Halt, 0)]), vec![]);
        assert_eq!(false_case, ScmValue::Boolean(true));

        let truthy_case = run_vm(build_insts(vec![(Nil, 0), (Not, 0), (Halt, 0)]), vec![]);
        assert_eq!(truthy_case, ScmValue::Boolean(false));
    }
}
