# KIRU-LANG — An AI-Optimized Programming Language

**Mission**: Design and build a programming language from scratch that is optimized for AI code generation — not for human readability. The AI is the author, the machine is the only reader.

---

## Overview

KIRU-LANG is a statically-typed, functional programming language designed specifically for AI code generation. Every design decision prioritizes:

- **Unambiguous generation** — One way to express any idea
- **Token efficiency** — Syntax co-designed with LLM tokenizers
- **Machine verifiability** — Complete static verification of correctness

---

## Compiler & Running Programs

The `compiler/` directory contains a working Rust implementation of the KIRU
toolchain. The front-end (lexer → parser → type/effect checks) and a
**tree-walking interpreter** run with no external dependencies — you do **not**
need LLVM installed to build or run programs.

```bash
cd compiler
cargo build              # builds the compiler + `kiruc` CLI (no LLVM needed)
cargo test               # 32 tests: lexer, parser, and interpreter

# Run a program with the interpreter:
cargo run -- run ../examples/runnable/factorial.kiru --entry fact --args 5
#   -> 120
cargo run -- run ../examples/runnable/fizzbuzz_classify.kiru
#   -> 15 -> FizzBuzz / 9 -> Fizz / 10 -> Buzz / 7 -> 7 / done

# Static-check a file without running it:
cargo run -- check ../examples/runnable/factorial.kiru
```

### `kiruc` commands
| Command | Description |
|---------|-------------|
| `kiruc run FILE [--entry NAME] [--args N...]` | Parse, check, and execute with the interpreter |
| `kiruc check FILE` | Run all front-end checks, report errors, don't execute |
| `kiruc ir FILE` | Emit LLVM IR (native backend is WIP — see below) |
| `kiruc build FILE` | Native executable (WIP, requires the `llvm` feature) |

### LLVM backend is opt-in
Native code generation via `inkwell`/LLVM is gated behind a Cargo feature so the
default toolchain builds anywhere:

```bash
cargo build --features llvm   # requires a system LLVM 17 install
```

### Interpreter support matrix
Runnable today (see `examples/runnable/`):
- ✅ `DEF` functions, recursion, and user-function calls
- ✅ Builtin operators: `ADD SUB MUL DIV MOD POW NEG`, comparisons
  (`EQ NEQ LT LTE GT GTE`), logic (`AND OR NOT`), plus `STR`, `LEN`, `PRINT`
- ✅ `IF(cond, THEN:, ELSE:)`, `MATCH` (literal / identifier / `DEFAULT`)
- ✅ `SET` / `SET_MUT` / `UPDATE`, `RETURN`, list literals, string concatenation
- ✅ `STRUCT` construction and `SOME`/`NONE`/`OK`/`ERR` constructors

Parsed and specified, but not yet fully executed (see the 20 spec examples in
`examples/`): bracket generics (`RESULT[T, E]`), lambdas, dotted method calls
(`LIST.REDUCE`, `FLOAT.FROM_INT`), range-constrained types (`INT[0..63]`), and
the full effect system. These are the next implementation targets.

---

## Key Features

### Execution Model
- **Target**: Compiles to LLVM IR for native x86/ARM execution
- **Paradigm**: Functional core with controlled imperative escape hatches
- **Purity**: All functions are pure by default
- **Side effects**: Must be explicitly declared in function contracts

### Type System
- **Static typing** — All types known at compile time
- **Null safety** — NULL cannot inhabit non-OPTIONAL types
- **Error handling** — RESULT types instead of exceptions
- **Effect tracking** — Side effects are part of the type system
- **Structural typing** — Types compatible if structure matches

### Language Features
- **Explicit contracts** — Every function declares INPUT, OUTPUT, SIDE_EFFECTS, STEPS
- **Pattern matching** — Exhaustive matching with compiler verification
- **Generics** — Type parameters with explicit instantiation
- **Async** — PROMISE and STREAM types for async operations
- **VERIFY marker** — AI can flag uncertain code for human review

---

## Documentation

### Phase 1 Deliverables

1. **[KIRU-LANG-SPEC.md](KIRU-LANG-SPEC.md)** — Complete language specification
   - Type system
   - Language constructs
   - Built-in functions
   - Memory model
   - Compilation model

2. **[KIRU-LANG-GRAMMAR.ebnf](KIRU-LANG-GRAMMAR.ebnf)** — Formal EBNF grammar
   - Deterministic grammar
   - Complete syntax specification
   - Lexical elements

3. **[TYPE-SYSTEM-RULES.md](TYPE-SYSTEM-RULES.md)** — Type system rules
   - Type checking algorithm
   - Type inference rules
   - Effect checking
   - Error handling

4. **[DESIGN-DECISIONS.md](DESIGN-DECISIONS.md)** — Design rationale
   - 30 key design decisions
   - Reasoning behind each choice
   - Trade-offs and philosophy

5. **[examples/](examples/)** — 20 example programs
   - Basic math operations
   - String manipulation
   - Structs and enums
   - Error handling
   - Pattern matching
   - Collections
   - Generics
   - Modules
   - Async operations
   - Full CRUD application

---

## Example Code

### Hello World

```kiru
DEF main {
  INPUT: ()
  OUTPUT: NULL
  SIDE_EFFECTS: [IO.WRITE]
  STEPS: [
    IO.PRINTLN("Hello, World!"),
    RETURN NULL
  ]
}
```

### Function with Error Handling

```kiru
DEF divide {
  INPUT: (a:INT, b:INT)
  OUTPUT: RESULT[INT, ERROR]
  SIDE_EFFECTS: []
  STEPS: [
    IF(EQ(b, 0),
      THEN: RETURN RESULT.ERR(ERROR(
        code="division_by_zero",
        message="Cannot divide by zero"
      )),
      ELSE: RETURN RESULT.OK(DIV(a, b))
    )
  ]
}
```

### Struct and Pattern Matching

```kiru
STRUCT User {
  id: UUID,
  name: STRING,
  age: INT[0..150]
}

DEF is_adult {
  INPUT: (user:User)
  OUTPUT: BOOL
  SIDE_EFFECTS: []
  STEPS: [
    MATCH(user, [
      CASE(User{id: i, name: n, age: a}):
        RETURN GTE(a, 18)
    ])
  ]
}
```

### Database CRUD

```kiru
DEF create_user {
  INPUT: (name:STRING, age:INT)
  OUTPUT: RESULT[UUID, ERROR]
  SIDE_EFFECTS: [DB.WRITE]
  STEPS: [
    VALIDATE(
      GT(age, 0),
      ON_FAIL: RETURN RESULT.ERR(ERROR(
        code="invalid_age",
        message="Age must be positive"
      ))
    ),
    SET(user_id = UUID.GENERATE()),
    SET(result = DB.INSERT(
      table="users",
      data={name: name, age: age, id: user_id}
    )),
    TRY(result, ON_ERROR: (err) -> RETURN RESULT.ERR(err)),
    RETURN RESULT.OK(user_id)
  ]
}
```

---

## Type System Highlights

### Primitive Types
- `INT`, `FLOAT`, `BOOL`, `CHAR`, `STRING`, `BYTE`, `UUID`, `NULL`
- Range constraints: `INT[0..150]`

### Composite Types
- `LIST[T]`, `MAP[K, V]`, `SET[T]`, `TUPLE[T1, T2, ...]`
- `OPTIONAL[T]`, `RESULT[T, E]`
- `STRUCT`, `ENUM`

### System Types
- `FUNC[INPUT, OUTPUT]`, `TYPE[T]`, `ERROR`
- `PROMISE[T]`, `STREAM[T]`

---

## Design Principles

1. **Unambiguous** — One way to express any idea, no exceptions
2. **Token-efficient** — Syntax co-designed with LLM tokenizer chunking
3. **Explicit** — No implicit behavior, no magic, no conventions
4. **Flat** — No hidden state, every dependency declared
5. **AST-native** — Syntax mirrors its abstract syntax tree
6. **Self-verifying** — Contracts, types, and side effects in every declaration
7. **AI-confidence aware** — VERIFY marker for uncertain code blocks

---

## What KIRU-LANG Does NOT Have

- ❌ No syntax sugar or shortcuts
- ❌ No operator overloading
- ❌ No implicit type coercion
- ❌ No undefined behavior
- ❌ No null pointer exceptions (use OPTIONAL)
- ❌ No inheritance (use composition)
- ❌ No exceptions (use RESULT)
- ❌ No macros or metaprogramming
- ❌ No reflection
- ❌ No global mutable state

---

## Type System Guarantees

If a program type-checks, the following are guaranteed:

1. ✅ **No type errors at runtime** — All types match
2. ✅ **No null pointer exceptions** — NULL cannot inhabit non-OPTIONAL types
3. ✅ **No unhandled errors** — All RESULT types must be unwrapped
4. ✅ **No missing cases** — Pattern matching is exhaustive
5. ✅ **No hidden side effects** — All effects declared in contracts
6. ✅ **No undefined behavior** — All operations well-defined
7. ✅ **No implicit conversions** — All type changes explicit

**The type system is the specification** — if it compiles, it's correct (modulo logic errors).

---

## Example Programs

The `examples/` directory contains 20 complete programs demonstrating:

1. **01_basic_math.kiru** — Arithmetic operations and safe division
2. **02_string_manipulation.kiru** — String operations and transformations
3. **03_structs.kiru** — Struct definitions and usage
4. **04_enums.kiru** — Enum definitions and pattern matching
5. **05_error_handling.kiru** — RESULT type and error propagation
6. **06_optional_handling.kiru** — OPTIONAL type operations
7. **07_loops.kiru** — REPEAT, WHILE, FOR_EACH constructs
8. **08_pattern_matching.kiru** — Advanced pattern matching
9. **09_collections.kiru** — LIST, MAP, SET operations
10. **10_generics.kiru** — Generic functions and type parameters
11. **11_modules.kiru** — Module definition and exports
12. **12_module_usage.kiru** — Importing and using modules
13. **13_async_promises.kiru** — Async operations with PROMISE
14. **14_streams.kiru** — Async streams and processing
15. **15_validation.kiru** — Input validation and preconditions
16. **16_io_operations.kiru** — File I/O and user input
17. **17_database_operations.kiru** — Database CRUD operations
18. **18_verify_marker.kiru** — VERIFY blocks for uncertain code
19. **19_recursion.kiru** — Recursive functions
20. **20_full_crud_app.kiru** — Complete CRUD application

---

## Next Steps (Future Phases)

### Phase 2: Compiler Implementation
- ✅ Lexer and parser
- ✅ Tree-walking interpreter (default execution backend)
- 🚧 Type checker (pass-through scaffold in place)
- 🚧 Effect checker (pass-through scaffold in place)
- 🚧 LLVM IR code generation (opt-in `llvm` feature)

### Phase 3: Standard Library
- Core data structures
- I/O operations
- Network operations
- Database drivers
- Testing framework

### Phase 4: Tooling
- Language server protocol (LSP)
- Formatter
- Linter
- Package manager
- Build system

### Phase 5: WebAssembly Target
- WASM code generation
- Browser runtime
- Node.js integration

---

## Philosophy

KIRU-LANG is designed for a world where AI writes most code. It optimizes for:

- **AI generation quality** over human readability
- **Machine verification** over human intuition
- **Explicit contracts** over implicit conventions
- **Token efficiency** over syntactic elegance
- **Unambiguous semantics** over flexible interpretation

The language acknowledges that AI is the author and the machine is the reader. Humans are reviewers and decision-makers, not the primary audience for the syntax.

---

## License

This specification is released under the MIT License.

---

## Contributing

This is Phase 1 (specification). Contributions to the specification are welcome via:
- Clarifications to ambiguous rules
- Additional example programs
- Corrections to grammar or type rules
- Improvements to documentation

---

## Contact

For questions, suggestions, or discussions about KIRU-LANG, please open an issue.

---

**Version**: 1.0  
**Status**: Phase 2 in progress — working lexer, parser, and interpreter (`cargo test`: 32 passing). Programs run today via `kiruc run`.  
**Next Phase**: Type/effect checking and the LLVM native backend
