---
name: Cria language design project
description: User is building a new programming language called Cria from scratch
type: project
---

User started a new programming language project called **Cria** (directory: criascript).

**Why:** Full language design exercise — professional quality, like Rust/Go/Swift teams.

**Stack:** Implemented in Rust as a Cargo workspace with these crates:
- `cria-compiler` (criac binary + lib) — lexer, parser, AST, type checker, IR, codegen
- `cria-runtime` — bytecode VM, tri-color GC, work-stealing async scheduler
- `cria` (CLI) — init, build, run, test, fmt, lint, repl, pkg, doc, lsp commands
- `cria-pkg` — package manager with lockfile and registry support
- `cria-lsp` — LSP server using tower-lsp + tokio
- VS Code extension in TypeScript
- Standard library in `.cria` files under `std/`

**Current state (2026-04-20):** Phase 0 complete.
- Lexer: fully implemented (all tokens, interpolated strings, Unicode)
- Parser: fully implemented (recursive descent + Pratt)
- AST: fully defined (all node types)
- Type checker: HM inference skeleton with unification
- Codegen: stubs (LLVM native, WASM, bytecode)
- Workspace compiles with zero errors

**How to apply:** When the user asks about the Cria project, remember this context. The next steps are HIR lowering, bytecode VM execution, and filling in the codegen backends.
