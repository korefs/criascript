# Cria Language Specification v0.1.0

> "Code that reads like thought, runs like metal."

---

## 1. Overview

**Cria** is a statically-typed, compiled, multi-paradigm programming language designed for productive systems programming, backend services, CLI tooling, and WebAssembly targets. It combines the safety of Rust, the expressiveness of Swift, and the simplicity of Go — without sacrificing any of the three.

### Design Pillars

1. **Fearless expressiveness** — powerful features should have readable syntax
2. **Zero-cost abstractions** — generics, traits, closures compile to efficient code
3. **Explicit over magic** — no hidden allocations, no implicit conversions
4. **Errors are values** — no exceptions; `Result[T, E]` and `Option[T]` everywhere
5. **Structured concurrency** — async/await with a deterministic task model
6. **Batteries included** — rich stdlib, official formatter, linter, package manager

### Target Platforms

- Native binaries (Linux, macOS, Windows) via LLVM
- WebAssembly (WASM + WASI)
- Bytecode VM for scripting / REPL

### Implementation Language

**Rust** — chosen for:
- Zero-cost abstractions for the compiler's own hot paths
- Memory safety guarantees in the compiler itself
- Excellent LLVM bindings (`inkwell`)
- Strong ecosystem for compiler tooling (`logos`, `chumsky`, `miette`)

---

## 2. Syntax

### 2.1 Variables and Constants

```cria
// Immutable binding (default)
let x = 42
let name: String = "Alice"

// Mutable binding
var count = 0
count += 1

// Constants (compile-time evaluated)
const MAX_SIZE: Int = 1024
const PI: Float = 3.14159265358979
```

### 2.2 Primitive Types

| Type      | Size    | Example                |
|-----------|---------|------------------------|
| `Int`     | 64-bit  | `42`, `-7`             |
| `Int32`   | 32-bit  | `42i32`                |
| `Int64`   | 64-bit  | `42i64`                |
| `Uint`    | 64-bit  | `42u`                  |
| `Float`   | 64-bit  | `3.14`                 |
| `Float32` | 32-bit  | `3.14f32`              |
| `Bool`    | 1-bit   | `true`, `false`        |
| `Char`    | 4-byte  | `'a'`, `'\n'`          |
| `String`  | heap    | `"hello"`              |
| `Byte`    | 8-bit   | `0xFFu8`               |
| `Unit`    | 0-bit   | `()`                   |
| `Never`   | 0-bit   | `!` (diverging)        |

### 2.3 Collections

```cria
// List (dynamic array)
let nums: List[Int] = [1, 2, 3, 4, 5]
let mixed = [1, 2, 3]               // inferred: List[Int]

// Map
let scores: Map[String, Int] = {"alice": 95, "bob": 87}

// Set
let tags: Set[String] = #{"rust", "cria", "wasm"}

// Tuple
let pair: (Int, String) = (42, "hello")
let (n, s) = pair                    // destructuring

// Fixed-size Array
let buf: [Byte; 1024] = [0; 1024]

// Slice (view into array/list)
let view: &[Int] = nums[1..3]
```

### 2.4 String Interpolation

```cria
let name = "World"
let msg = "Hello, $name!"
let expr = "2 + 2 = ${2 + 2}"
let multiline = """
    Hello,
    $name!
"""
```

### 2.5 Conditionals

```cria
// If-elif-else (expression)
let label = if score >= 90 { "A" }
            elif score >= 80 { "B" }
            elif score >= 70 { "C" }
            else { "F" }

// Unless (syntactic sugar)
unless user.is_banned {
    process(user)
}
```

### 2.6 Loops

```cria
// For-in (iterator protocol)
for item in list {
    print(item)
}

// Range
for i in 0..10 { }        // exclusive: 0,1..9
for i in 0..=10 { }       // inclusive: 0,1..10

// While
var n = 10
while n > 0 {
    n -= 1
}

// Loop (infinite, break with value)
let result = loop {
    let val = compute()
    if val.is_ready() { break val }
}

// For with index
for (i, item) in list.enumerate() {
    print("[$i] $item")
}

// Comprehensions
let squares = [x * x for x in 0..10]
let evens   = [x for x in 0..100 if x % 2 == 0]
let doubled = {k: v * 2 for (k, v) in map}
```

### 2.7 Functions

```cria
// Basic function
fn add(a: Int, b: Int) -> Int {
    a + b          // implicit return (last expression)
}

// With default parameters
fn greet(name: String, prefix: String = "Hello") -> String {
    "$prefix, $name!"
}

// Named arguments at call site
greet(name: "Alice", prefix: "Hi")

// Variadic
fn sum(nums: ...Int) -> Int {
    nums.fold(0, |acc, x| acc + x)
}

// Multiple return values via tuple
fn minmax(list: List[Int]) -> (Int, Int) {
    (list.min(), list.max())
}
let (lo, hi) = minmax([3, 1, 4, 1, 5, 9])

// Generic function
fn first[T](list: List[T]) -> Option[T] {
    if list.is_empty() { None }
    else { Some(list[0]) }
}

// Higher-order function
fn map_list[A, B](list: List[A], f: fn(A) -> B) -> List[B] {
    [f(x) for x in list]
}

// Inline function (no body braces for single expression)
fn double(x: Int) -> Int = x * 2
```

### 2.8 Closures

```cria
// Full syntax
let add = |a: Int, b: Int| -> Int { a + b }

// Inferred types
let square = |x| x * x

// Capture by reference (default for immutable)
let factor = 3
let triple = |x| x * factor

// Capture by move
let data = load_data()
spawn move || process(data)

// As argument
let doubled = [1,2,3].map(|x| x * 2)
let odds    = [1,2,3,4,5].filter(|x| x % 2 != 0)
```

### 2.9 Structs

```cria
struct Point {
    x: Float
    y: Float
}

// Constructor shorthand
let p = Point { x: 1.0, y: 2.0 }
let q = Point { x: 3.0, ..p }     // spread/update syntax

impl Point {
    // Associated function (static method)
    fn origin() -> Point {
        Point { x: 0.0, y: 0.0 }
    }

    // Method (takes self)
    fn distance(self, other: Point) -> Float {
        ((self.x - other.x).pow(2.0) + (self.y - other.y).pow(2.0)).sqrt()
    }

    // Mutable method
    fn translate(self, dx: Float, dy: Float) {
        self.x += dx
        self.y += dy
    }
}
```

### 2.10 Enums (Algebraic Data Types)

```cria
enum Shape {
    Circle { radius: Float }
    Rectangle { width: Float, height: Float }
    Triangle { base: Float, height: Float }
    Point
}

impl Shape {
    fn area(self) -> Float {
        match self {
            Circle { radius } => PI * radius * radius
            Rectangle { width, height } => width * height
            Triangle { base, height } => 0.5 * base * height
            Point => 0.0
        }
    }
}

// Option type (built-in enum)
enum Option[T] {
    Some(T)
    None
}

// Result type (built-in enum)
enum Result[T, E] {
    Ok(T)
    Err(E)
}
```

### 2.11 Traits

```cria
trait Drawable {
    fn draw(self)
    fn bounding_box(self) -> (Point, Point)

    // Default implementation
    fn is_visible(self) -> Bool {
        let (min, max) = self.bounding_box()
        min != max
    }
}

// Trait with associated type
trait Iterator {
    type Item
    fn next(self) -> Option[Self.Item]

    fn map[B](self, f: fn(Self.Item) -> B) -> MapIter[Self, B] {
        MapIter { inner: self, func: f }
    }
}

// Trait bounds
fn print_all[T: Drawable + Debug](items: List[T]) {
    for item in items {
        item.draw()
        print(debug(item))
    }
}

// Where clause (for complex bounds)
fn transform[A, B](x: A) -> B
where
    A: Into[B] + Clone,
    B: Default
{
    x.into()
}
```

### 2.12 Interfaces (Structural Typing)

```cria
// Interface uses duck typing — no explicit impl required
interface HasName {
    name: String
    fn greet(self) -> String
}

fn introduce(x: HasName) {
    print(x.greet())
}

// Any struct with a `name: String` field and `greet` method satisfies HasName
struct Person { name: String, age: Int }
impl Person {
    fn greet(self) -> String { "Hi, I'm $self.name" }
}
// Person satisfies HasName automatically
```

### 2.13 Generics

```cria
// Generic struct
struct Stack[T] {
    items: List[T]
}

impl[T] Stack[T] {
    fn new() -> Stack[T] { Stack { items: [] } }
    fn push(self, item: T) { self.items.push(item) }
    fn pop(self) -> Option[T] { self.items.pop() }
    fn peek(self) -> Option[&T] { self.items.last() }
}

// Const generics
struct Matrix[T, const ROWS: Int, const COLS: Int] {
    data: [[T; COLS]; ROWS]
}

// Phantom types
struct Tagged[T, Phantom] {
    value: T
}
type Meters = Tagged[Float, struct Meters]
type Seconds = Tagged[Float, struct Seconds]
// Cannot accidentally pass Meters where Seconds expected
```

### 2.14 Pattern Matching

```cria
match value {
    // Literal
    0 => "zero"
    1 | 2 | 3 => "small"

    // Range
    4..=10 => "medium"

    // Struct destructure
    Point { x: 0.0, y } => "on y-axis at $y"
    Point { x, y } if x == y => "on diagonal"

    // Enum destructure
    Some(v) if v > 100 => "big value: $v"
    Some(v) => "value: $v"
    None => "nothing"

    // Tuple
    (0, _) => "starts with zero"
    (x, y) => "pair: $x, $y"

    // List
    [] => "empty"
    [head, ..tail] => "head=$head, rest=$tail"

    // Binding with @
    n @ 1..=5 => "small: $n"

    // Wildcard
    _ => "other"
}

// If-let (single pattern)
if let Some(user) = find_user(id) {
    print(user.name)
}

// While-let
while let Some(item) = queue.pop() {
    process(item)
}
```

### 2.15 Async/Await

```cria
// Async function returns Future[T] implicitly
async fn fetch(url: String) -> Result[Response, HttpError] {
    let resp = await http.get(url)?
    Ok(resp)
}

// Await with error propagation
async fn load_user(id: Int) -> Result[User, AppError] {
    let data = await db.query("SELECT * FROM users WHERE id = $id")?
    let user = User.from_row(data)?
    Ok(user)
}

// Concurrent execution
async fn parallel_fetch(urls: List[String]) -> List[Result[String, HttpError]] {
    let futures = urls.map(|url| fetch(url))
    await Future.all(futures)
}

// Select (race)
let result = await select {
    v = chan1.recv() => process_a(v)
    v = chan2.recv() => process_b(v)
    timeout(5s) => Err(Error.Timeout)
}

// Spawning tasks
let handle = spawn async {
    expensive_computation()
}
let result = await handle
```

### 2.16 Error Handling

```cria
// ? operator propagates errors
fn parse_config(path: String) -> Result[Config, Error] {
    let text = fs.read_to_string(path)?    // returns Err if fails
    let config = Config.parse(text)?
    Ok(config)
}

// try block
let result = try {
    let a = op_a()?
    let b = op_b(a)?
    transform(b)
}

// Custom error types
@derive(Debug)
enum AppError {
    Io(IoError)
    Parse(String)
    NotFound { resource: String }
}

impl From[IoError] for AppError {
    fn from(e: IoError) -> AppError {
        AppError.Io(e)
    }
}

// Error context (like anyhow)
let data = fs.read(path).context("reading config file")?

// Panic (non-recoverable)
panic("invariant violated: $message")
assert(condition, "message")
unreachable()
```

### 2.17 Modules and Imports

```cria
// Defining a module (file: src/math.cria)
module math

pub fn sqrt(x: Float) -> Float { ... }
pub const E: Float = 2.71828

// Nested module
pub module trig {
    pub fn sin(x: Float) -> Float { ... }
    pub fn cos(x: Float) -> Float { ... }
}

// Imports
use std.io.{print, println, eprintln}
use std.collections.{Map, Set, List}
use math.trig.{sin, cos}
use math.trig.*            // glob import
use super.utils            // parent module

// Aliasing
use std.collections.HashMap as Dict
use very.long.module.name as short

// Re-exporting
pub use internal.impl_detail as PublicApi
```

### 2.18 Macros

```cria
// Declarative macro
macro vec![items*] {
    {
        var _v = List.new()
        $(
            _v.push($items);
        )*
        _v
    }
}

// Usage
let v = vec![1, 2, 3, 4, 5]

// Built-in macros
println!("Hello, {}!", name)      // formatted print
dbg!(value)                       // debug print with location
assert!(x > 0)                    // assertion
assert_eq!(a, b)                  // equality assertion
todo!()                           // marks unimplemented code
unreachable!()                    // marks unreachable code
include_str!("file.txt")          // embed file as string
env!("HOME")                      // read env var at compile time
```

### 2.19 Attributes / Decorators

```cria
@derive(Debug, Clone, Eq, Hash, Serialize, Deserialize)
struct Config {
    host: String
    port: Int
    debug: Bool = false
}

@deprecated("use new_api() instead")
fn old_api() { ... }

@inline
fn hot_path(x: Int) -> Int { x * 2 }

@test
fn test_addition() {
    assert_eq!(add(2, 3), 5)
}

@bench
fn bench_sort(b: Bench) {
    b.iter(|| large_list.sort())
}

@cfg(target = "wasm32")
fn wasm_only() { ... }
```

---

## 3. Type System

### 3.1 Static Typing with Full Inference

```cria
let x = 42              // Int
let y = 3.14            // Float
let s = "hello"         // String
let b = true            // Bool
let v = [1, 2, 3]       // List[Int]
let f = |x| x + 1      // fn(Int) -> Int
```

### 3.2 Null Safety

There is no `null` in Cria. Absence is represented by `Option[T]`:

```cria
fn find(id: Int) -> Option[User] { ... }

// Must handle the None case
match find(42) {
    Some(user) => greet(user)
    None => print("not found")
}

// Safe chaining
let name = find(42)?.name   // Option[String]

// Unwrap with default
let name = find(42).unwrap_or(User.guest()).name

// Unwrap or panic
let user = find(42).unwrap()   // panics if None
```

### 3.3 Immutability by Default

```cria
let x = [1, 2, 3]      // immutable — cannot push/pop
var y = [1, 2, 3]      // mutable — can modify

fn process(items: &[Int]) { }       // immutable borrow
fn mutate(items: &var [Int]) { }    // mutable borrow
```

### 3.4 Ownership and Borrowing (Simplified)

Cria uses **region-based memory management** — simpler than Rust lifetimes but still without a GC:

```cria
// Move semantics (default for heap types)
let a = String.from("hello")
let b = a                   // a is moved into b
// print(a)                 // ERROR: a was moved

// Clone explicitly
let c = b.clone()

// Borrow (reference)
fn print_name(s: &String) {
    print(s)
}
print_name(&b)              // b still valid

// Region annotation (rare, for advanced use)
fn longest[r](a: &r String, b: &r String) -> &r String {
    if a.len() > b.len() { a } else { b }
}
```

### 3.5 Union Types

```cria
type JsonValue = Int | Float | String | Bool | List[JsonValue] | Map[String, JsonValue] | Unit

fn parse_json(input: String) -> Result[JsonValue, ParseError] { ... }
```

### 3.6 Effect System (Experimental)

```cria
// Functions declare their effects
fn read_file(path: String) -> String
    effects IO
{ ... }

fn pure_transform(x: Int) -> Int
    effects none          // guaranteed pure
{ x * 2 }

// Effect handler
handle IO {
    read_file("config.toml")
} with {
    IO.read(path) => mock_fs.get(path)
}
```

---

## 4. Compiler Architecture

```
Source Code
    │
    ▼
┌─────────────────────────────────────────────┐
│                   LEXER                      │
│  Source → Token stream                      │
│  Handles: keywords, literals, operators     │
└─────────────────┬───────────────────────────┘
                  │ Vec<Token>
                  ▼
┌─────────────────────────────────────────────┐
│                   PARSER                     │
│  Tokens → AST (recursive descent)           │
│  Produces: typed expression tree            │
└─────────────────┬───────────────────────────┘
                  │ AST
                  ▼
┌─────────────────────────────────────────────┐
│               NAME RESOLVER                  │
│  Resolves identifiers to their declarations │
│  Builds: symbol table, scope tree           │
└─────────────────┬───────────────────────────┘
                  │ Resolved AST
                  ▼
┌─────────────────────────────────────────────┐
│              TYPE CHECKER                    │
│  Hindley-Milner with extensions             │
│  Infers types, checks borrow rules          │
│  Validates: generics, traits, lifetimes     │
└─────────────────┬───────────────────────────┘
                  │ Typed AST
                  ▼
┌─────────────────────────────────────────────┐
│                 LOWERING                     │
│  Typed AST → HIR (High-level IR)            │
│  Desugars: for-loops, ?, match, closures    │
└─────────────────┬───────────────────────────┘
                  │ HIR
                  ▼
┌─────────────────────────────────────────────┐
│               OPTIMIZER                      │
│  Inline, DCE, constant folding              │
│  Monomorphization of generics               │
│  Closure capture analysis                   │
└─────────────────┬───────────────────────────┘
                  │ Optimized HIR
                  ▼
┌──────────┬──────────────────────────────────┐
│  LLVM    │          WASM BACKEND            │
│  Backend │  via wasm-encoder / walrus       │
│  (native)│                                  │
└──────────┴──────────────────────────────────┘
```

### 4.1 Memory Management

- **Stack allocation** for values known at compile time
- **Arena allocation** for AST nodes and short-lived data
- **Reference counting** (ARC) for shared heap data, with cycle detection
- **Linear types** (values used exactly once) skip ref-counting entirely
- **Optional GC** for scripting mode (tracing GC, disabled for systems mode)

### 4.2 Async Runtime

- **M:N threading** — N OS threads, M green tasks
- **Work-stealing scheduler** (similar to tokio)
- **Structured concurrency** — tasks are scoped to their spawner
- **Backpressure-aware channels**

---

## 5. CLI Reference

```bash
# Initialize project
cria init my-project
cria init --lib my-lib

# Build
cria build                    # debug build
cria build --release          # optimized
cria build --target wasm32    # WebAssembly
cria build --target linux-x64 # cross-compile

# Run
cria run                      # build + run
cria run -- --my-flag value   # pass args

# Test
cria test                     # all tests
cria test my_module           # filter
cria test --bench             # benchmarks only

# Format
cria fmt                      # format all files
cria fmt --check              # check without modifying

# Lint
cria lint                     # run linter
cria lint --fix               # auto-fix

# REPL
cria repl

# Package management
cria pkg add serde@^1.0
cria pkg remove serde
cria pkg update
cria pkg publish

# Documentation
cria doc                      # generate docs
cria doc --open               # open in browser

# LSP
cria lsp                      # start language server
```

---

## 6. Package Format (`cria.toml`)

```toml
[package]
name = "my-app"
version = "0.1.0"
authors = ["Alice <alice@example.com>"]
description = "A Cria application"
license = "MIT"
edition = "2024"

[dependencies]
http = "^2.1"
serde = { version = "^1.0", features = ["json"] }
local-lib = { path = "../local-lib" }

[dev-dependencies]
test-utils = "^0.5"

[build]
target = "native"        # native | wasm32 | bytecode
optimize = "speed"       # speed | size | debug

[[bin]]
name = "my-app"
path = "src/main.cria"

[[lib]]
name = "my-lib"
path = "src/lib.cria"
```

---

## 7. Standard Library Modules

| Module              | Contents                                      |
|---------------------|-----------------------------------------------|
| `std.core`          | `Option`, `Result`, `Iterator`, primitives    |
| `std.io`            | `print`, `read`, `File`, `Stdin`, `Stdout`    |
| `std.fs`            | `File`, `Dir`, `Path`                         |
| `std.math`          | Numeric functions, constants                  |
| `std.collections`   | `List`, `Map`, `Set`, `Queue`, `Stack`        |
| `std.string`        | String manipulation                           |
| `std.async`         | `Future`, `Channel`, `select`, `spawn`        |
| `std.http`          | HTTP client/server                            |
| `std.json`          | JSON parsing/serialization                    |
| `std.process`       | Process, env, args                            |
| `std.sync`          | `Mutex`, `RwLock`, `Atomic`                   |
| `std.net`           | TCP, UDP, sockets                             |
| `std.time`          | `Duration`, `Instant`, `DateTime`             |
| `std.test`          | Test framework, assertions, mocks             |

---

## 8. FFI

```cria
// C FFI
@extern("C")
fn printf(fmt: *Byte, ...) -> Int

// Calling C code
@link("libc")
module c {
    @extern("C")
    pub fn malloc(size: Uint) -> *mut Byte
    
    @extern("C")
    pub fn free(ptr: *mut Byte)
}

// Embedding C
@c_code("""
    #include <stdio.h>
    int add_c(int a, int b) { return a + b; }
""")
@extern("C")
fn add_c(a: Int32, b: Int32) -> Int32

// Python FFI (via PyO3-like bridge)
@python
import numpy as np
let arr = np.array([1, 2, 3])

// Rust FFI
@rust_ffi
fn fast_sort(items: &var [Int]) {
    items.sort_unstable()
}
```

---

## 9. Example Programs

### Hello World
```cria
fn main() {
    println!("Hello, World!")
}
```

### HTTP Server
```cria
use std.http.{Server, Request, Response}

async fn handle(req: Request) -> Response {
    match req.path {
        "/" => Response.ok("Welcome to Cria!")
        "/ping" => Response.ok("pong")
        _ => Response.not_found("404 Not Found")
    }
}

async fn main() -> Result[(), Error] {
    let server = Server.new("0.0.0.0:8080")
    println!("Listening on :8080")
    await server.serve(handle)?
    Ok(())
}
```

### Fibonacci (recursive + memoized)
```cria
use std.collections.Map

fn fib(n: Int) -> Int {
    match n {
        0 | 1 => n
        _ => fib(n - 1) + fib(n - 2)
    }
}

fn fib_memo(n: Int, memo: &var Map[Int, Int]) -> Int {
    if let Some(v) = memo.get(n) { return v }
    let result = match n {
        0 | 1 => n
        _ => fib_memo(n - 1, memo) + fib_memo(n - 2, memo)
    }
    memo.insert(n, result)
    result
}

fn main() {
    var memo: Map[Int, Int] = {}
    for i in 0..=40 {
        println!("fib($i) = ${fib_memo(i, &var memo)}")
    }
}
```

### Generic Data Structure
```cria
@derive(Debug)
struct BinaryTree[T: Ord] {
    root: Option[Box[Node[T]]]
}

@derive(Debug)
struct Node[T] {
    value: T
    left: Option[Box[Node[T]]]
    right: Option[Box[Node[T]]]
}

impl[T: Ord] BinaryTree[T] {
    fn new() -> Self { BinaryTree { root: None } }

    fn insert(self, value: T) {
        fn insert_node(node: &var Option[Box[Node[T]]], value: T) {
            match node {
                None => {
                    *node = Some(Box.new(Node { value, left: None, right: None }))
                }
                Some(n) => {
                    if value < n.value { insert_node(&var n.left, value) }
                    elif value > n.value { insert_node(&var n.right, value) }
                }
            }
        }
        insert_node(&var self.root, value)
    }

    fn contains(self, value: &T) -> Bool {
        fn search(node: &Option[Box[Node[T]]], value: &T) -> Bool {
            match node {
                None => false
                Some(n) => {
                    if value == &n.value { true }
                    elif value < &n.value { search(&n.left, value) }
                    else { search(&n.right, value) }
                }
            }
        }
        search(&self.root, value)
    }
}
```

---

*Specification version 0.1.0 — subject to change during development.*
