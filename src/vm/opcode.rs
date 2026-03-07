use strum::{AsRefStr, Display};

/// Bytecode instructions executed by the VM.
///
/// This VM is a stack machine. Most instructions read their operands from the
/// top of the stack and push their result back onto the stack.
///
/// General conventions:
///
/// - `payload` is an instruction-specific immediate operand stored alongside
///   the opcode.
/// - Jump payloads are absolute instruction indices in the instruction stream.
/// - `Const`, `LoadGlobal`, `StoreGlobal`, and `NewClosure` use `payload` as an
///   index into the constant pool.
/// - Arithmetic instructions use `payload` as argument count when applicable.
/// - Local slots are addressed relative to the current call frame.
/// - Several opcodes are currently reserved for future implementation. Their
///   behavior is documented here even if the VM does not execute them yet.
#[derive(Debug, Clone, Copy, PartialEq, Display, AsRefStr)]
#[non_exhaustive]
pub enum Opcode {
    /// Push a value from the constant pool onto the stack.
    ///
    /// Stack: `.. -> .. value`
    /// Payload: constant pool index.
    Const,
    /// Discard the top value on the stack.
    ///
    /// Stack: `.. value -> ..`
    /// Payload: unused.
    Pop,
    /// Discard `payload` values from the top of the stack.
    ///
    /// Stack: `.. a b c -> ..` when `payload = 3`
    /// Payload: number of values to remove.
    PopN,
    /// Duplicate the top value on the stack.
    ///
    /// Stack: `.. value -> .. value value`
    /// Payload: unused.
    Dup,
    /// Swap the top two stack values.
    ///
    /// Stack: `.. a b -> .. b a`
    /// Payload: unused.
    Swap,
    /// Do nothing.
    ///
    /// Stack: unchanged.
    /// Payload: unused.
    Nop,

    /// Load a global binding and push its value onto the stack.
    ///
    /// Stack: `.. -> .. value`
    /// Payload: constant pool index of a symbol.
    LoadGlobal,
    /// Pop a value and store it into a global binding.
    ///
    /// Stack: `.. value -> ..`
    /// Payload: constant pool index of a symbol.
    StoreGlobal,
    /// Pop a value and update an existing global binding.
    ///
    /// Stack: `.. value -> ..`
    /// Payload: constant pool index of a symbol.
    SetGlobal,
    /// Load a local variable from the current frame.
    ///
    /// Stack: `.. -> .. value`
    /// Payload: local slot index relative to the current frame.
    LoadLocal,
    /// Pop a value and store it into a local slot in the current frame.
    ///
    /// Stack: `.. value -> ..`
    /// Payload: local slot index relative to the current frame.
    StoreLocal,
    /// Capture a local binding cell for closure creation.
    ///
    /// Stack: unchanged.
    /// Payload: local slot index relative to the current frame.
    CaptureLocal,
    /// Load a captured upvalue from the current closure.
    ///
    /// Stack: `.. -> .. value`
    /// Payload: upvalue index in the closure environment.
    LoadUpValue,
    /// Pop a value and store it into a captured upvalue cell.
    ///
    /// Stack: `.. value -> ..`
    /// Payload: upvalue index in the closure environment.
    StoreUpValue,
    /// Capture an upvalue binding cell for closure creation.
    ///
    /// Stack: unchanged.
    /// Payload: upvalue index in the closure environment.
    CaptureUpValue,

    /// Jump unconditionally to an instruction index.
    ///
    /// Stack: unchanged.
    /// Payload: absolute instruction pointer.
    Jmp,
    /// Pop a value and jump if it is the boolean `#f`.
    ///
    /// Stack: `.. cond -> ..`
    /// Payload: absolute instruction pointer.
    JmpIfFalse,
    /// Pop a value and jump if it is truthy under the VM's branching rules.
    ///
    /// Stack: `.. cond -> ..`
    /// Payload: absolute instruction pointer.
    JmpIfTrue,
    /// Pop a value and jump if it is the empty list.
    ///
    /// Stack: `.. value -> ..`
    /// Payload: absolute instruction pointer.
    JmpIfNil,

    /// Call the function value below the top `payload` arguments.
    ///
    /// Stack: `.. callee arg1 .. argN -> .. result`
    /// Payload: argument count.
    Call,
    /// Tail-call the function value below the top `payload` arguments.
    ///
    /// Intended to reuse the current frame instead of pushing a new one.
    ///
    /// Stack: `.. callee arg1 .. argN -> .. result`
    /// Payload: argument count.
    TailCall,
    /// Call a builtin function identified directly by the instruction stream.
    ///
    /// This can avoid loading a builtin through the global environment first.
    ///
    /// Stack: `.. arg1 .. argN -> .. result`
    /// Payload: builtin identifier or builtin table index.
    // CallBuiltin,

    /// Return from the current call frame.
    ///
    /// Stack: `.. return_value -> caller_stack .. return_value`
    /// Payload: unused.
    Return,

    /// Construct a pair from the top two stack values.
    ///
    /// Stack: `.. car cdr -> .. pair`
    /// Payload: unused.
    Cons,
    /// Extract the `car` field from a pair.
    ///
    /// Stack: `.. pair -> .. car`
    /// Payload: unused.
    Car,
    /// Extract the `cdr` field from a pair.
    ///
    /// Stack: `.. pair -> .. cdr`
    /// Payload: unused.
    Cdr,
    /// Build a proper list from the top `payload` values.
    ///
    /// Stack: `.. a b c -> .. (a b c)` when `payload = 3`
    /// Payload: number of list elements.
    List,

    /// Construct an immutable vector from the top `payload` stack values.
    ///
    /// Stack: `.. a b c -> .. #(a b c)` when `payload = 3`
    /// Payload: number of vector elements.
    MakeVector,
    /// Read an element from a vector.
    ///
    /// Stack: `.. vector index -> .. value`
    /// Payload: unused.
    VectorRef,
    /// Compute the length of a vector.
    ///
    /// Stack: `.. vector -> .. len`
    /// Payload: unused.
    VectorLen,
    /// Read an element from a bytevector.
    ///
    /// Stack: `.. bytevec index -> .. byte`
    /// Payload: unused.
    ByteVecRef,
    /// Compute the length of a bytevector.
    ///
    /// Stack: `.. bytevec -> .. len`
    /// Payload: unused.
    ByteVecLen,

    /// Materialize a closure object from a closure template in the constant pool.
    ///
    /// The VM pops the captured upvalues from the stack and stores them inside
    /// the new closure.
    ///
    /// Stack: `.. up1 .. upN -> .. closure`
    /// Payload: constant pool index of a closure template.
    NewClosure,
    /// Stop execution and return the top stack value.
    ///
    /// Stack: `.. value -> result`
    /// Payload: unused.
    Halt,

    /// Pop `payload` numbers, add them, and push the sum.
    ///
    /// Stack: `.. a b c -> .. (a + b + c)`
    /// Payload: argument count.
    Add,
    /// Pop `payload` numbers, subtract them, and push the result.
    ///
    /// Unary subtraction negates its single operand.
    ///
    /// Stack: `.. a b -> .. (a - b)`
    /// Payload: argument count.
    Sub,
    /// Pop `payload` numbers, multiply them, and push the product.
    ///
    /// Stack: `.. a b c -> .. (a * b * c)`
    /// Payload: argument count.
    Mul,
    /// Pop `payload` numbers, divide them, and push the result.
    ///
    /// Unary division computes the reciprocal.
    ///
    /// Stack: `.. a b -> .. (a / b)`
    /// Payload: argument count.
    Div,
    /// Compare two values for equality.
    ///
    /// Stack: `.. lhs rhs -> .. bool`
    /// Payload: unused.
    Eq,
    /// Compare whether the left operand is less than the right operand.
    ///
    /// Stack: `.. lhs rhs -> .. bool`
    /// Payload: unused.
    Lt,
    /// Compare whether the left operand is greater than the right operand.
    ///
    /// Stack: `.. lhs rhs -> .. bool`
    /// Payload: unused.
    Gt,
    /// Compare whether the left operand is less than or equal to the right operand.
    ///
    /// Stack: `.. lhs rhs -> .. bool`
    /// Payload: unused.
    Le,
    /// Compare whether the left operand is greater than or equal to the right operand.
    ///
    /// Stack: `.. lhs rhs -> .. bool`
    /// Payload: unused.
    Ge,
    /// Compute boolean negation.
    ///
    /// Stack: `.. value -> .. bool`
    /// Payload: unused.
    Not,

    /// Test whether the top value is the distinguished empty-list object.
    ///
    /// Stack: `.. value -> .. bool`
    /// Payload: unused.
    IsNil,
    /// Test whether the top value is the empty list.
    ///
    /// This is effectively the predicate form of [`Opcode::IsNil`].
    ///
    /// Stack: `.. value -> .. bool`
    /// Payload: unused.
    IsNull,
    /// Test whether the top value is a pair.
    ///
    /// Stack: `.. value -> .. bool`
    /// Payload: unused.
    IsPair,
    /// Test whether the top value is a number.
    ///
    /// Stack: `.. value -> .. bool`
    /// Payload: unused.
    IsNumber,
    /// Test whether the top value is a boolean.
    ///
    /// Stack: `.. value -> .. bool`
    /// Payload: unused.
    IsBoolean,
    /// Test whether the top value is a symbol.
    ///
    /// Stack: `.. value -> .. bool`
    /// Payload: unused.
    IsSymbol,
    /// Test whether the top value is a string.
    ///
    /// Stack: `.. value -> .. bool`
    /// Payload: unused.
    IsString,
    /// Test whether the top value is a vector.
    ///
    /// Stack: `.. value -> .. bool`
    /// Payload: unused.
    IsVector,
    /// Test whether the top value is a bytevector.
    ///
    /// Stack: `.. value -> .. bool`
    /// Payload: unused.
    IsByteVec,
    /// Test whether the top value is a closure.
    ///
    /// Stack: `.. value -> .. bool`
    /// Payload: unused.
    IsClosure,

    /// Push boolean true onto the stack.
    ///
    /// Stack: `.. -> .. #t`
    /// Payload: unused.
    True,
    /// Push boolean false onto the stack.
    ///
    /// Stack: `.. -> .. #f`
    /// Payload: unused.
    False,
    /// Push the VM's void value onto the stack.
    ///
    /// Stack: `.. -> .. void`
    /// Payload: unused.
    Void,
    /// Push the empty list onto the stack.
    ///
    /// Stack: `.. -> .. nil`
    /// Payload: unused.
    Nil,
}
impl Opcode {
    pub fn arity_count(&self) -> Option<usize> {
        use Opcode::*;

        match self {
            Eq | Lt | Gt | Le | Ge | Cons | VectorRef | ByteVecRef => Some(2),
            Car | Cdr | VectorLen | ByteVecLen | Not | IsNil | IsNull | IsPair | IsNumber
            | IsBoolean | IsSymbol | IsString | IsVector | IsByteVec | IsClosure => Some(1),
            Add | Sub | Mul | Div | List | MakeVector | Call | TailCall => None,
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Opcode;

    #[test]
    fn test_opcode_arity_count_for_fixed_arity_builtins() {
        assert_eq!(Opcode::Cons.arity_count(), Some(2));
        assert_eq!(Opcode::Car.arity_count(), Some(1));
        assert_eq!(Opcode::IsVector.arity_count(), Some(1));
    }

    #[test]
    fn test_opcode_arity_count_returns_none_for_variadic_and_non_builtin_ops() {
        assert_eq!(Opcode::Add.arity_count(), None);
        assert_eq!(Opcode::List.arity_count(), None);
        assert_eq!(Opcode::Call.arity_count(), None);
        assert_eq!(Opcode::Const.arity_count(), None);
    }
}
