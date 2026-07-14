# KIRU-LANG Design Decisions

This document explains every deliberate design decision made in KIRU-LANG and the reasoning behind it.

---

## 1. Function-Call Syntax for All Operations

**Decision**: Use function-call syntax `ADD(a, b)` instead of infix operators `a + b`

**Reasoning**:
- **Unambiguous parsing**: No operator precedence rules to remember or implement
- **Token efficiency**: LLM tokenizers handle function names consistently
- **AST-native**: Syntax directly maps to abstract syntax tree structure
- **No special cases**: All operations follow the same pattern
- **AI generation**: Easier for AI to generate without precedence errors

**Trade-off**: Less human-readable, but humans are not the target audience

---

## 2. Explicit Contract Declaration

**Decision**: Every function must declare INPUT, OUTPUT, SIDE_EFFECTS, and STEPS

**Reasoning**:
- **Machine verifiable**: Compiler can verify function bodies match contracts
- **Self-documenting**: Function signature tells you everything about behavior
- **Effect tracking**: Side effects are part of the type system
- **AI confidence**: Clear structure helps AI generate correct code
- **No hidden behavior**: Everything is explicit and visible

**Trade-off**: More verbose, but eliminates ambiguity

---

## 3. RESULT Type Instead of Exceptions

**Decision**: Functions that can fail return `RESULT[T, ERROR]`, no exceptions

**Reasoning**:
- **Errors are values**: Errors are first-class values, not control flow
- **Explicit failure modes**: Function signature declares it can fail
- **No hidden control flow**: No invisible exception propagation
- **Exhaustive handling**: Type system forces error handling
- **Composable**: RESULT types can be chained and transformed

**Trade-off**: More explicit error handling code, but no surprises

---

## 4. OPTIONAL Instead of NULL

**Decision**: Use `OPTIONAL[T]` for values that may not exist, discourage NULL

**Reasoning**:
- **Null safety**: NULL cannot inhabit non-OPTIONAL types
- **Explicit absence**: Absence is part of the type
- **Pattern matching**: OPTIONAL forces explicit handling of NONE case
- **No null pointer exceptions**: Impossible by design
- **Type system guarantee**: Compiler prevents null errors

**Trade-off**: More explicit unwrapping, but eliminates entire class of bugs

---

## 5. Immutable by Default

**Decision**: Variables are immutable by default, mutability requires `SET_MUT`

**Reasoning**:
- **Functional purity**: Encourages pure functions
- **Easier reasoning**: Immutable values don't change
- **Concurrency safe**: Immutable data is thread-safe
- **AI generation**: Easier to reason about data flow
- **Explicit mutation**: Mutation is visible and intentional

**Trade-off**: Some algorithms more verbose, but safer

---

## 6. No Implicit Type Coercion

**Decision**: All type conversions must be explicit (e.g., `FLOAT.FROM_INT(42)`)

**Reasoning**:
- **No surprises**: What you see is what you get
- **Type safety**: Prevents accidental conversions
- **Machine verifiable**: Compiler catches type mismatches
- **Explicit intent**: Conversions are intentional and visible
- **No hidden costs**: Performance implications are visible

**Trade-off**: More verbose, but eliminates subtle bugs

---

## 7. Structural Typing for Structs

**Decision**: Structs are compatible if their structure matches

**Reasoning**:
- **Flexibility**: Different names, same structure = compatible
- **Duck typing**: If it looks like a duck, it's a duck
- **Composition**: Easier to compose types
- **No inheritance**: Composition over inheritance
- **AI generation**: Easier to generate compatible types

**Trade-off**: Less type safety than nominal typing, but more flexible

---

## 8. Explicit Side Effect Declaration

**Decision**: All side effects must be declared in SIDE_EFFECTS clause

**Reasoning**:
- **Effect tracking**: Side effects are part of the type system
- **Pure by default**: Functions are pure unless declared otherwise
- **Machine verifiable**: Compiler checks effect declarations
- **Reasoning**: Easy to see what a function does
- **Composition**: Effect propagation is explicit

**Trade-off**: More boilerplate, but complete transparency

---

## 9. Pattern Matching Over Field Access

**Decision**: Use MATCH for struct field access, no dot notation

**Reasoning**:
- **Exhaustive**: Pattern matching forces handling all cases
- **Destructuring**: Extract multiple fields at once
- **Consistent**: Same syntax for all data access
- **AI generation**: Easier to generate correct patterns
- **No null access**: Can't access fields on NULL

**Trade-off**: More verbose, but safer and more explicit

---

## 10. No Operator Overloading

**Decision**: Operators cannot be overloaded for custom types

**Reasoning**:
- **Predictable**: ADD always means integer/float addition
- **No surprises**: Operators have fixed meanings
- **AI generation**: No ambiguity in operator usage
- **Explicit**: Custom operations use named functions
- **Simple**: Fewer language features to learn

**Trade-off**: Less expressive, but more predictable

---

## 11. Range-Constrained Types

**Decision**: Support `INT[min..max]` for range constraints

**Reasoning**:
- **Domain modeling**: Express valid ranges in types
- **Validation**: Type system enforces constraints
- **Documentation**: Range is part of the type signature
- **AI generation**: Helps AI understand valid values
- **Safety**: Prevents invalid values at compile time

**Trade-off**: More complex type system, but better safety

---

## 12. No Default Parameters

**Decision**: All function parameters must be explicitly provided

**Reasoning**:
- **Explicit**: No hidden default values
- **Unambiguous**: Clear what values are passed
- **AI generation**: No need to remember defaults
- **Simple**: Fewer language features
- **Predictable**: Same call always means same thing

**Trade-off**: More verbose calls, but clearer intent

---

## 13. No Function Overloading

**Decision**: Functions cannot have multiple signatures with same name

**Reasoning**:
- **Unambiguous**: One name = one function
- **AI generation**: No ambiguity in function calls
- **Simple**: Fewer language features
- **Explicit**: Different functions have different names
- **Type checking**: Simpler type checking

**Trade-off**: More function names, but clearer code

---

## 14. Explicit Generic Instantiation

**Decision**: Generic type parameters must be explicitly provided

**Reasoning**:
- **Explicit**: No type inference across boundaries
- **Predictable**: Clear what types are used
- **AI generation**: No need to infer types
- **Simple**: No complex inference algorithm
- **Unambiguous**: One way to instantiate generics

**Trade-off**: More verbose, but clearer intent

---

## 15. VERIFY Marker for AI Uncertainty

**Decision**: Include VERIFY block for AI-uncertain code

**Reasoning**:
- **AI-aware**: Language acknowledges AI authorship
- **Code review**: Flags code needing human review
- **Confidence tracking**: AI can mark uncertain code
- **Tooling**: Can be used by review tools
- **Transparency**: Makes uncertainty visible

**Trade-off**: Extra syntax, but valuable for AI workflows

---

## 16. No Macros or Metaprogramming

**Decision**: No compile-time code generation or macros

**Reasoning**:
- **Simple**: Fewer language features
- **Predictable**: Code is what you see
- **AI generation**: No need to generate macro code
- **Debugging**: No macro expansion to debug
- **Explicit**: All code is written explicitly

**Trade-off**: Less powerful, but simpler and more predictable

---

## 17. No Inheritance, Use Composition

**Decision**: No class inheritance, use struct embedding

**Reasoning**:
- **Simple**: No inheritance hierarchies
- **Composition**: Favor composition over inheritance
- **Explicit**: Relationships are explicit
- **AI generation**: Easier to generate flat structures
- **No fragile base class**: No inheritance problems

**Trade-off**: More explicit composition, but clearer relationships

---

## 18. Flat Scoping

**Decision**: No nested scopes, all variables declared at function level

**Reasoning**:
- **Simple**: No complex scoping rules
- **Explicit**: All variables visible
- **AI generation**: Easier to track variables
- **Predictable**: No shadowing or hidden variables
- **Flat**: Matches AI's flat reasoning

**Trade-off**: Less flexible scoping, but simpler reasoning

---

## 19. No Variadic Functions

**Decision**: Functions cannot accept variable number of arguments

**Reasoning**:
- **Explicit**: Number of arguments is fixed
- **Type checking**: Simpler type checking
- **AI generation**: Clear parameter count
- **Predictable**: Same signature always
- **Use lists**: Variable data uses LIST type

**Trade-off**: Less flexible, but clearer signatures

---

## 20. Compile to LLVM IR

**Decision**: Target LLVM IR for native code generation

**Reasoning**:
- **Performance**: Native machine code execution
- **Portability**: LLVM supports many architectures
- **Optimization**: LLVM's optimization passes
- **Mature**: LLVM is battle-tested
- **Ecosystem**: Rich tooling and support

**Trade-off**: More complex compiler, but better performance

---

## 21. No Reflection

**Decision**: No runtime type inspection or reflection

**Reasoning**:
- **Simple**: No reflection API
- **Performance**: No runtime overhead
- **Explicit**: All types known at compile time
- **AI generation**: No need to generate reflection code
- **Static**: Fully static type system

**Trade-off**: Less dynamic, but simpler and faster

---

## 22. No Global Mutable State

**Decision**: No global variables, all state is local or passed

**Reasoning**:
- **Pure**: Encourages pure functions
- **Explicit**: All dependencies are parameters
- **Testable**: Functions are isolated
- **AI generation**: Easier to reason about data flow
- **Concurrency**: No shared mutable state

**Trade-off**: More parameter passing, but clearer dependencies

---

## 23. Exhaustive Pattern Matching

**Decision**: MATCH must cover all cases or have DEFAULT

**Reasoning**:
- **Safety**: No missing cases
- **Compiler verified**: Type checker enforces exhaustiveness
- **Explicit**: All cases handled
- **AI generation**: Forces complete handling
- **No runtime errors**: Impossible to miss a case

**Trade-off**: More verbose, but eliminates entire class of bugs

---

## 24. Effect Propagation

**Decision**: Functions must declare all effects of called functions

**Reasoning**:
- **Transparency**: All effects visible in signature
- **Compiler verified**: Effect checker enforces propagation
- **Reasoning**: Easy to see what a function does
- **Composition**: Effects compose explicitly
- **Purity**: Pure functions can't call effectful functions

**Trade-off**: More boilerplate, but complete effect tracking

---

## 25. No Undefined Behavior

**Decision**: All operations have defined behavior

**Reasoning**:
- **Safety**: No undefined behavior
- **Predictable**: Same input = same output
- **Compiler verified**: All operations checked
- **AI generation**: No need to avoid undefined behavior
- **Correctness**: Programs behave as specified

**Trade-off**: Some operations return RESULT instead of panicking

---

## 26. Token-Efficient Keywords

**Decision**: Keywords chosen for tokenizer efficiency

**Reasoning**:
- **AI generation**: Common tokens are cheaper
- **Consistency**: Tokenizers handle keywords consistently
- **Performance**: Fewer tokens = faster generation
- **Predictable**: Same keyword = same token
- **Optimized**: Keywords chosen for LLM tokenizers

**Trade-off**: Some keywords less intuitive, but better for AI

---

## 27. No Syntax Sugar

**Decision**: No syntactic shortcuts or convenience syntax

**Reasoning**:
- **Unambiguous**: One way to express each idea
- **Explicit**: All code is written out
- **AI generation**: No need to choose between forms
- **Simple**: Fewer language features
- **Predictable**: Same pattern always

**Trade-off**: More verbose, but eliminates ambiguity

---

## 28. Async via PROMISE and STREAM

**Decision**: Async operations use PROMISE and STREAM types

**Reasoning**:
- **Explicit**: Async is part of the type
- **Composable**: Promises can be chained
- **Type safe**: Async errors are RESULT types
- **Effect tracking**: Async requires side effects
- **Standard**: Familiar async model

**Trade-off**: More explicit async handling, but type safe

---

## 29. No Implicit Conversions

**Decision**: No automatic conversions between types

**Reasoning**:
- **Explicit**: All conversions are visible
- **Type safety**: Prevents accidental conversions
- **Predictable**: No hidden conversions
- **AI generation**: Clear conversion intent
- **Performance**: No hidden costs

**Trade-off**: More verbose, but clearer intent

---

## 30. Module System with Explicit Exports

**Decision**: Modules must explicitly export symbols

**Reasoning**:
- **Explicit**: Clear what is public API
- **Encapsulation**: Private by default
- **AI generation**: Clear module boundaries
- **Simple**: No complex visibility rules
- **Predictable**: Explicit exports only

**Trade-off**: More boilerplate, but clearer API boundaries

---

## Summary of Design Philosophy

KIRU-LANG is designed with these core principles:

1. **AI is the author** — Syntax optimized for AI generation
2. **Machine is the reader** — Compiled to native code, not interpreted
3. **Unambiguous** — One way to express each idea
4. **Explicit** — No implicit behavior or hidden magic
5. **Verifiable** — Compiler can verify all properties
6. **Token-efficient** — Optimized for LLM tokenizers
7. **Safe** — Type system prevents entire classes of bugs
8. **Predictable** — Same input always produces same output

Every design decision serves these principles. The language sacrifices human readability and convenience for AI generation quality and machine verifiability.

---

**Version**: 1.0  
**Status**: Complete design rationale for Phase 1
