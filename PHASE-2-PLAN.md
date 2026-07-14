# KIRU-LANG Phase 2: Compiler Implementation Plan

## Overview

Phase 2 implements a complete compiler for KIRU-LANG that compiles `.kiru` source files to native machine code via LLVM IR.

---

## Architecture

```
Source Code (.kiru)
    │
    ▼
┌─────────────┐
│   Lexer     │ → Tokens
└─────────────┘
    │
    ▼
┌─────────────┐
│   Parser    │ → AST (Abstract Syntax Tree)
└─────────────┘
    │
    ▼
┌─────────────┐
│ Type Checker│ → Typed AST
└─────────────┘
    │
    ▼
┌─────────────┐
│Effect Checker│ → Effect-verified AST
└─────────────┘
    │
    ▼
┌─────────────┐
│ LLVM Codegen│ → LLVM IR
└─────────────┘
    │
    ▼
┌─────────────┐
│  LLVM Opt   │ → Optimized IR
└─────────────┘
    │
    ▼
┌─────────────┐
│ Native Gen  │ → Machine Code
└─────────────┘
    │
    ▼
Executable Binary
```

---

## Implementation Language: Rust

**Why Rust:**
- Memory safety without garbage collection
- Excellent LLVM bindings (inkwell)
- Strong type system
- Pattern matching (perfect for AST traversal)
- Fast compilation and execution
- Great error handling with Result types

---

## Project Structure

```
kiru-compiler/
├── Cargo.toml                 # Rust project configuration
├── src/
│   ├── main.rs               # CLI entry point
│   ├── lib.rs                # Library root
│   ├── lexer/
│   │   ├── mod.rs            # Lexer module
│   │   ├── token.rs          # Token definitions
│   │   └── tests.rs          # Lexer tests
│   ├── parser/
│   │   ├── mod.rs            # Parser module
│   │   ├── ast.rs            # AST node definitions
│   │   └── tests.rs          # Parser tests
│   ├── typechecker/
│   │   ├── mod.rs            # Type checker module
│   │   ├── types.rs          # Type definitions
│   │   ├── inference.rs      # Type inference
│   │   └── tests.rs          # Type checker tests
│   ├── effectchecker/
│   │   ├── mod.rs            # Effect checker module
│   │   └── tests.rs          # Effect checker tests
│   ├── codegen/
│   │   ├── mod.rs            # LLVM code generation
│   │   ├── llvm_builder.rs   # LLVM IR builder
│   │   └── tests.rs          # Codegen tests
│   ├── error.rs              # Error types and reporting
│   └── utils.rs              # Utility functions
├── tests/
│   ├── integration/          # Integration tests
│   └── fixtures/             # Test .kiru files
└── examples/                 # Example programs
```

---

## Phase 2 Milestones

### Milestone 1: Lexer (Week 1)
- [x] Token definitions
- [ ] Lexer implementation
- [ ] Keyword recognition
- [ ] Identifier parsing
- [ ] Literal parsing (INT, FLOAT, STRING, CHAR, BOOL)
- [ ] Operator recognition
- [ ] Comment handling
- [ ] Error reporting with line/column numbers
- [ ] Lexer tests (100+ test cases)

### Milestone 2: Parser (Week 2-3)
- [ ] AST node definitions
- [ ] Recursive descent parser
- [ ] Function definition parsing
- [ ] Type expression parsing
- [ ] Expression parsing
- [ ] Statement parsing
- [ ] Pattern parsing
- [ ] Module system parsing
- [ ] Error recovery
- [ ] Parser tests (200+ test cases)

### Milestone 3: Type Checker (Week 4-5)
- [ ] Type representation
- [ ] Symbol table
- [ ] Type inference for variable bindings
- [ ] Type checking for expressions
- [ ] Type checking for function calls
- [ ] Pattern match exhaustiveness checking
- [ ] RESULT/OPTIONAL unwrapping verification
- [ ] Generic type instantiation
- [ ] Type error reporting
- [ ] Type checker tests (150+ test cases)

### Milestone 4: Effect Checker (Week 6)
- [ ] Effect representation
- [ ] Effect propagation checking
- [ ] Pure function verification
- [ ] Effect error reporting
- [ ] Effect checker tests (50+ test cases)

### Milestone 5: LLVM Code Generation (Week 7-9)
- [ ] LLVM context setup
- [ ] Function code generation
- [ ] Expression code generation
- [ ] Control flow (IF, MATCH, loops)
- [ ] Memory management
- [ ] Built-in function implementations
- [ ] String handling
- [ ] Collection types (LIST, MAP, SET)
- [ ] RESULT/OPTIONAL representation
- [ ] Codegen tests (100+ test cases)

### Milestone 6: Optimization & Native Code (Week 10)
- [ ] LLVM optimization passes
- [ ] Native code generation (x86-64)
- [ ] Native code generation (ARM64)
- [ ] Executable linking
- [ ] End-to-end tests

### Milestone 7: CLI & Tooling (Week 11)
- [ ] Command-line interface
- [ ] Compiler flags (--output, --optimize, --target)
- [ ] Error message formatting
- [ ] Build system integration
- [ ] Documentation

### Milestone 8: Standard Library Basics (Week 12)
- [ ] Core I/O functions
- [ ] String operations
- [ ] List operations
- [ ] Map operations
- [ ] File I/O
- [ ] Basic error types

---

## Dependencies (Cargo.toml)

```toml
[package]
name = "kiru-compiler"
version = "0.1.0"
edition = "2021"

[dependencies]
inkwell = { version = "0.4", features = ["llvm17-0"] }
clap = { version = "4.5", features = ["derive"] }
anyhow = "1.0"
thiserror = "1.0"
logos = "0.14"  # Fast lexer generator
codespan-reporting = "0.11"  # Beautiful error messages
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

[dev-dependencies]
criterion = "0.5"  # Benchmarking
pretty_assertions = "1.4"
```

---

## Key Design Decisions

### 1. Lexer: Use `logos` crate
- Fast regex-based lexer generation
- Compile-time lexer generation
- Zero-copy token parsing

### 2. Parser: Recursive Descent
- Simple and maintainable
- Good error recovery
- Matches EBNF grammar structure

### 3. AST: Strongly Typed
- Each node type is a Rust enum variant
- Span information for error reporting
- Immutable after construction

### 4. Type Checker: Two-Pass
- Pass 1: Collect all type definitions
- Pass 2: Check function bodies

### 5. LLVM: Use `inkwell` crate
- Safe Rust bindings to LLVM
- Type-safe IR construction
- Supports LLVM 17

### 6. Error Reporting: Use `codespan-reporting`
- Beautiful error messages with source context
- Color-coded output
- Multiple error reporting

---

## Testing Strategy

### Unit Tests
- Each module has comprehensive unit tests
- Test individual functions and edge cases
- Use property-based testing where applicable

### Integration Tests
- End-to-end compilation tests
- Compile and run example programs
- Verify output correctness

### Fuzzing
- Fuzz lexer with random input
- Fuzz parser with random tokens
- Find edge cases and crashes

### Benchmarks
- Lexer performance
- Parser performance
- Type checker performance
- Codegen performance

---

## Error Handling

### Lexer Errors
- Unexpected character
- Unterminated string
- Invalid number format
- Invalid escape sequence

### Parser Errors
- Unexpected token
- Missing token
- Invalid syntax
- Unclosed delimiter

### Type Errors
- Type mismatch
- Undefined variable
- Undefined function
- Non-exhaustive pattern match
- RESULT not unwrapped
- OPTIONAL not unwrapped
- Effect mismatch

### Effect Errors
- Undeclared side effect
- Pure function calling effectful function
- Effect propagation violation

---

## Performance Goals

- **Lexer**: > 100 MB/s
- **Parser**: > 50 MB/s
- **Type Checker**: > 10 MB/s
- **Codegen**: > 5 MB/s
- **End-to-end**: Compile 10,000 LOC in < 1 second

---

## Deliverables

1. ✅ Working lexer with comprehensive tests
2. ✅ Working parser producing valid AST
3. ✅ Working type checker with error reporting
4. ✅ Working effect checker
5. ✅ Working LLVM code generator
6. ✅ CLI tool (`kiruc`) for compilation
7. ✅ Test suite with 500+ tests
8. ✅ Documentation for compiler internals
9. ✅ Example programs that compile and run

---

## Next Steps

1. Set up Rust project structure
2. Implement lexer with token definitions
3. Write lexer tests
4. Implement parser with AST definitions
5. Write parser tests
6. Continue through milestones...

---

**Status**: 🚀 PHASE 2 STARTING  
**Timeline**: 12 weeks  
**Goal**: Working compiler from .kiru to native executable
