# KIRU-LANG Compiler

The official compiler for KIRU-LANG, an AI-optimized programming language.

## Overview

`kiruc` compiles KIRU-LANG source files (`.kiru`) to native executables via LLVM IR.

## Installation

### Prerequisites

- Rust 1.70 or later
- LLVM 17.0
- Cargo

### Build from Source

```bash
cd compiler
cargo build --release
```

The compiled binary will be at `target/release/kiruc`.

## Usage

### Compile to Executable

```bash
kiruc build input.kiru -o output
```

With optimizations:

```bash
kiruc build input.kiru -o output --optimize
```

### Generate LLVM IR

```bash
kiruc ir input.kiru -o output.ll
```

### Check for Errors

```bash
kiruc check input.kiru
```

### Show Version

```bash
kiruc version
```

## Compiler Architecture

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
│   Parser    │ → AST
└─────────────┘
    │
    ▼
┌─────────────┐
│ Type Checker│ → Typed AST
└─────────────┘
    │
    ▼
┌─────────────┐
│Effect Checker│ → Verified AST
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
```

## Development

### Run Tests

```bash
cargo test
```

### Run Benchmarks

```bash
cargo bench
```

### Run Specific Test

```bash
cargo test test_lex_keywords
```

## Project Structure

```
compiler/
├── src/
│   ├── main.rs              # CLI entry point
│   ├── lib.rs               # Library root
│   ├── lexer/
│   │   ├── mod.rs           # Lexer implementation
│   │   └── token.rs         # Token definitions
│   ├── parser/
│   │   ├── mod.rs           # Parser implementation
│   │   └── ast.rs           # AST definitions
│   ├── typechecker/
│   │   └── mod.rs           # Type checker
│   ├── effectchecker/
│   │   └── mod.rs           # Effect checker
│   ├── codegen/
│   │   └── mod.rs           # LLVM code generation
│   ├── error.rs             # Error types
│   └── utils.rs             # Utilities
├── tests/                   # Integration tests
└── Cargo.toml              # Dependencies
```

## Current Status

### ✅ Milestone 1: Lexer (COMPLETE)
- [x] Token definitions
- [x] Lexer implementation
- [x] Keyword recognition
- [x] Identifier parsing
- [x] Literal parsing
- [x] Operator recognition
- [x] Comment handling
- [x] Error reporting
- [x] Comprehensive tests

### 🚧 Milestone 2: Parser (IN PROGRESS)
- [x] AST node definitions
- [ ] Recursive descent parser
- [ ] Function definition parsing
- [ ] Type expression parsing
- [ ] Expression parsing
- [ ] Statement parsing
- [ ] Pattern parsing
- [ ] Module system parsing
- [ ] Error recovery
- [ ] Parser tests

### 📋 Milestone 3: Type Checker (TODO)
- [ ] Type representation
- [ ] Symbol table
- [ ] Type inference
- [ ] Type checking
- [ ] Pattern exhaustiveness
- [ ] RESULT/OPTIONAL verification
- [ ] Generic instantiation
- [ ] Error reporting
- [ ] Tests

### 📋 Milestone 4: Effect Checker (TODO)
- [ ] Effect representation
- [ ] Effect propagation
- [ ] Pure function verification
- [ ] Error reporting
- [ ] Tests

### 📋 Milestone 5: LLVM Codegen (TODO)
- [ ] LLVM context setup
- [ ] Function codegen
- [ ] Expression codegen
- [ ] Control flow
- [ ] Memory management
- [ ] Built-in functions
- [ ] String handling
- [ ] Collections
- [ ] RESULT/OPTIONAL
- [ ] Tests

### 📋 Milestone 6: Optimization (TODO)
- [ ] LLVM optimization passes
- [ ] Native code generation
- [ ] Executable linking
- [ ] End-to-end tests

## Contributing

Contributions are welcome! Please see the main KIRU-LANG repository for contribution guidelines.

## License

MIT License - see LICENSE file for details.

## Links

- [KIRU-LANG Specification](../KIRU-LANG-SPEC.md)
- [Grammar](../KIRU-LANG-GRAMMAR.ebnf)
- [Type System Rules](../TYPE-SYSTEM-RULES.md)
- [Design Decisions](../DESIGN-DECISIONS.md)
