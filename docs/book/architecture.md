# Cria Compiler Architecture

## Pipeline

```
.cria source
    │
    ▼ Lexer (compiler/src/lexer/)
    │  Hand-written, O(n), no backtracking
    │  Produces: Vec<Token> with Span info
    │
    ▼ Parser (compiler/src/parser/)
    │  Recursive descent + Pratt for expressions
    │  Produces: Module (untyped AST)
    │
    ▼ Name Resolver [TODO]
    │  Resolves all Ident nodes to their declarations
    │  Builds: SymbolTable, ScopeTree
    │
    ▼ Type Checker (compiler/src/typechecker/)
    │  Hindley-Milner with trait constraints
    │  Infers all types, checks borrow rules
    │  Produces: TypedModule
    │
    ▼ HIR Lowering (compiler/src/ir/)
    │  Desugars complex AST into flat three-address code
    │  Inlines: for-loops, ?, match, list comprehensions
    │
    ▼ Optimizer [TODO]
    │  Inline small functions
    │  Dead code elimination (DCE)
    │  Constant folding / propagation
    │  Monomorphize generics
    │
    ├─▶ LLVM Backend (compiler/src/codegen/)
    │    Uses inkwell (Rust LLVM bindings)
    │    Emits: native object files (.o)
    │    Linked with: cria-runtime, libc
    │
    ├─▶ WASM Backend
    │    Uses wasm-encoder
    │    Emits: .wasm binary (WASM + WASI)
    │
    └─▶ Bytecode VM Backend
         Emits: .criac bytecode
         Executed by: cria-runtime VM
```

## Key Design Decisions

### Why Recursive Descent + Pratt?

Recursive descent is predictable, easy to debug, and produces great error messages. Pratt parsing for expressions gives us correct operator precedence without complex grammar transformations.

### Why Hindley-Milner?

HM gives us full type inference with a clean mathematical foundation. We extend it with:
- Trait constraints (similar to Haskell typeclasses / Rust traits)
- Row polymorphism for structural typing (interfaces)
- Effect rows (experimental)

### Why HIR (not go straight to LLVM)?

The HIR layer lets us:
1. Share optimization passes across backends
2. Test the optimizer independently
3. Emit readable IR for debugging
4. Implement the bytecode backend without LLVM

### Memory Model

| Mode           | Strategy                     | When used                    |
|----------------|------------------------------|------------------------------|
| Systems mode   | ARC + linear types           | `cria build --release`       |
| Scripting mode | ARC + tracing GC             | `cria run`, REPL             |
| Embedded mode  | Arena allocation             | WASM, embedded targets       |

ARC (Atomic Reference Counting) handles the common case. Linear types (single-use values) skip ref-counting entirely. The tracing GC only runs to collect reference cycles in scripting mode.

## Directory Structure

```
criascript/
├── compiler/            # criac — the compiler
│   └── src/
│       ├── lexer/       # Tokenizer
│       ├── parser/      # AST builder
│       ├── ast/         # AST node definitions
│       ├── typechecker/ # HM type inference
│       ├── ir/          # HIR (three-address code)
│       └── codegen/     # LLVM / WASM / bytecode backends
├── runtime/             # cria-runtime — VM + GC + scheduler
│   └── src/
│       ├── vm.rs        # Stack-based bytecode VM
│       ├── gc.rs        # Tri-color mark-and-sweep GC
│       ├── scheduler.rs # Work-stealing async scheduler
│       └── value.rs     # Runtime value representation
├── cli/                 # cria — the user-facing CLI
├── package-manager/     # cria-pkg — dependency resolution
├── lsp/                 # cria-lsp — Language Server
├── std/                 # Standard library (written in Cria)
│   ├── core/            # Option, Result, Iterator, primitives
│   ├── io/              # I/O, File, Stdin, Stdout
│   ├── collections/     # List, Map, Set, Queue
│   ├── async/           # Future, Channel, spawn
│   └── math/            # Numeric functions
├── vscode-extension/    # VS Code extension
└── docs/                # Documentation
```

## Roadmap

| Phase | Milestone                                         | Status    |
|-------|---------------------------------------------------|-----------|
| 0     | Lexer + AST + Parser (complete grammar)           | ✅ Done   |
| 1     | Type checker (basic HM)                           | 🔄 WIP    |
| 2     | HIR lowering + bytecode VM                        | 📋 Planned|
| 3     | LLVM backend (native binary)                      | 📋 Planned|
| 4     | Standard library (core modules)                   | 📋 Planned|
| 5     | WASM backend                                      | 📋 Planned|
| 6     | Package manager + registry                        | 📋 Planned|
| 7     | LSP + VS Code extension                           | 📋 Planned|
| 8     | Self-hosting (bootstrap compiler in Cria)         | 🔮 Future |
