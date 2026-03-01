# Contributing

## Commit Message Convention

Format:

```
<type>(<scope>): <subject>

<body>

<footer>
```

Rules:
- `type` options: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
- `scope` is optional; use a module/area like `parser`, `lexer`, `cli`.
- `subject` is imperative, concise, and has no trailing period.
- `body` explains why/what changed when needed.
- `footer` can include `Closes #123` and `BREAKING CHANGE: ...`.

Examples:
- `fix(lexer): handle empty input safely`
- `feat(parser): add support for multiple args`

## Commit Template (jj-vcs)

This repo provides a template file: `commit-template.txt`.

Quick use:
1. Run `jj describe` to open the editor for the working-copy commit.
2. Paste the contents of `commit-template.txt`.
3. Replace placeholders and delete any unused lines before saving.

Optional: auto-prefill the description in jj

You can set a local (per-repo) draft template in jj config:

```
[templates]
draft_commit_description = '''
<type>(<scope>): <subject>

Why:
- <why>

What:
- <what>

Closes #<issue>
BREAKING CHANGE: <details>
'''
```

Edit it with:

```
jj config edit --repo
```

Note: jj stores repo/workspace config outside the repository for security, so this setting is local to your machine.
