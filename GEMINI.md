# ADHD SCM (Scheme Interpreter)

A simple Scheme interpreter written in Rust, featuring a REPL and support for complex number types.

## Project Overview

- **Purpose:** An educational Scheme interpreter implementation.
- **Technologies:**
  - **Language:** Rust (Edition 2024)
  - **Big Numbers:** `num-bigint` and `num-rational` for exact arithmetic.
  - **REPL:** `rustyline` for an interactive terminal experience with history.
  - **Error Handling:** `thiserror` for structured error reporting.
- **Architecture:**
  - `src/lexer.rs` & `src/token.rs`: Tokenization of Scheme source.
  - `src/sexp.rs`: Parsing tokens into S-expressions (`Sexpr`).
  - `src/ast.rs`: Mapping S-expressions to an Abstract Syntax Tree (`Expr`).
  - `src/eval.rs`: AST evaluation logic, including built-in functions and environment management.
  - `src/value.rs`: Runtime representation of Scheme values (Number, Boolean, Pair, Closure, etc.).
  - `src/num.rs`: Comprehensive number system supporting exact (integers, rationals) and inexact (floats) reals, and complex numbers.
  - `src/env.rs`: Scoped environment for variable bindings.

## Building and Running

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (latest stable version recommended).

### Commands
- **Run REPL:** `cargo run`
- **Build:** `cargo build`
- **Test:** `cargo test`
- **Lint:** `cargo clippy`
- **Format:** `cargo fmt`

### REPL Usage
Start the REPL with `cargo run`. You can then enter Scheme expressions:
```scheme
> (define (square x) (* x x))
#<void>
> (square 5)
25
> (let ((x 10) (y 20)) (+ x y))
30
> (+ 1/2 1/3)
5/6
> (+ 1+2i 3-4i)
4-2i
> :q
```

## Development Conventions

- **Environment Management:** Uses `Rc<RefCell<Env>>` to handle shared mutable state in a scoped environment.
- **Data Types:** Scheme values are represented by the `Value` enum. AST nodes are represented by the `Expr` enum.
- **Parsing:** Follows a pipeline: `Source -> Tokens -> S-expressions -> AST`.
- **Testing:** Unit tests are co-located in the source files (at the bottom of each module). Always add tests when adding new features or fixing bugs.
- **Error Handling:** Use `EvalError` for runtime errors and `ParseError` for syntax errors.
