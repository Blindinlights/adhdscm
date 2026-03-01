# Agent Guidelines for adhdscm

## Build & Test Commands
- Build: `cargo build`
- Release build: `cargo build --release`
- Run: `cargo run`
- Check (compile without codegen): `cargo check`
- Run tests: `cargo test`
- Run specific test: `cargo test test_name`
- Run tests with output: `cargo test -- --nocapture`
- Lint with clippy: `cargo clippy`
- Format check: `cargo fmt --check`
- Format code: `cargo fmt`

## Code Style
- Follow Rust naming conventions: PascalCase for types, snake_case for variables/functions.
- Use `rustfmt` for formatting (default settings).
- Imports: group std, external, internal; use `use` statements at module top.
- Error handling: Prefer `Result` over `panic!`; avoid `unwrap()` in production code.
- Use `todo!()` for unfinished implementations (existing TODOs in code).
- Derive `Debug` and `Clone` for enums/structs when appropriate.
- Keep functions small and focused; add doc comments for public APIs.
- Match patterns: use exhaustive matching or `_ => todo!()`.

## Commit Message Convention
- Follow Conventional Commits: `<type>(<scope>): <subject>`.
- `type` options: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
- `scope` is optional; use a module/area like `parser`, `lexer`, `cli`.
- `subject` is imperative, concise, and has no trailing period.
- Optional `body` explains why/what changed; optional `footer` for `Closes #123` and `BREAKING CHANGE: ...`.
- Example:
  - `feat(parser): add support for multiple args`
- Commit template: `commit-template.txt` (replace placeholders; remove unused lines).
- With jj-vcs, use `jj describe` to edit the working-copy commit description.

## Project Structure
- `src/main.rs`: Main entry point, lexer, parser, evaluator, and tests.
- `src/sexp.rs`: S-expression atom definitions (currently minimal).
- Tests are in `#[cfg(test)]` modules within the same file.
- No external dependencies currently.

## Notes
- Existing TODOs: support more tokens, floats, multiple args, let syntax, reduce redundancy.
- No Cursor/Copilot rules found.
- Use `cargo test` to verify changes; ensure all tests pass before committing.
- Address clippy warnings before committing.
