# KIRU-LANG Language Overview

A visual guide to KIRU-LANG's structure and design.

---

## Language Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                        KIRU-LANG                            │
│                                                             │
│  AI-Optimized Programming Language                         │
│  "The AI is the author, the machine is the reader"         │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      SOURCE CODE (.kiru)                    │
│                                                             │
│  • Function definitions with contracts                      │
│  • Struct and enum definitions                              │
│  • Module imports and exports                               │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                         COMPILER                            │
│                                                             │
│  1. Lexer        → Tokens                                   │
│  2. Parser       → AST                                      │
│  3. Type Checker → Verified AST                             │
│  4. Effect Check → Effect-verified AST                      │
│  5. LLVM Codegen → LLVM IR                                  │
│  6. Optimization → Optimized IR                             │
│  7. Native Gen   → Machine Code                             │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    NATIVE EXECUTABLE                        │
│                                                             │
│  • x86-64 machine code                                      │
│  • ARM machine code                                         │
│  • (Future: WebAssembly)                                    │
└─────────────────────────────────────────────────────────────┘
```

---

## Type System Hierarchy

```
                        ALL TYPES
                            │
        ┌───────────────────┼───────────────────┐
        │                   │                   │
    PRIMITIVE          COMPOSITE            SYSTEM
        │                   │                   │
        ├─ INT              ├─ LIST[T]          ├─ FUNC[I,O]
        ├─ INT[min..max]    ├─ MAP[K,V]         ├─ TYPE[T]
        ├─ FLOAT            ├─ SET[T]           ├─ ERROR
        ├─ BOOL             ├─ TUPLE[...]       ├─ PROMISE[T]
        ├─ CHAR             ├─ OPTIONAL[T]      └─ STREAM[T]
        ├─ STRING           ├─ RESULT[T,E]
        ├─ BYTE             ├─ STRUCT
        ├─ UUID             └─ ENUM
        └─ NULL
```

---

## Function Structure

```
DEF function_name {
  ┌──────────────────────────────────────────────┐
  │ INPUT: (param1:TYPE1, param2:TYPE2)          │  ← Parameters
  └──────────────────────────────────────────────┘
  ┌──────────────────────────────────────────────┐
  │ OUTPUT: RETURN_TYPE                          │  ← Return type
  └──────────────────────────────────────────────┘
  ┌──────────────────────────────────────────────┐
  │ SIDE_EFFECTS: [EFFECT1, EFFECT2]             │  ← Side effects
  └──────────────────────────────────────────────┘
  ┌──────────────────────────────────────────────┐
  │ STEPS: [                                     │  ← Function body
  │   step1,                                     │
  │   step2,                                     │
  │   RETURN result                              │
  │ ]                                            │
  └──────────────────────────────────────────────┘
}
```

---

## Error Handling Flow

```
Function Call
     │
     ▼
Returns RESULT[T, ERROR]
     │
     ├─────────────┬─────────────┐
     │             │             │
     ▼             ▼             ▼
RESULT.OK(value)  TRY(...)   MATCH(...)
     │             │             │
     ▼             ▼             ├─ CASE(OK(v)): use value
Use value     Unwrap or       │
              propagate       └─ CASE(ERR(e)): handle error
              error
```

---

## Pattern Matching Flow

```
MATCH(value, [...])
     │
     ├─ CASE(pattern1): expr1
     │       │
     │       └─ Pattern matches? → Execute expr1
     │
     ├─ CASE(pattern2): expr2
     │       │
     │       └─ Pattern matches? → Execute expr2
     │
     └─ DEFAULT: expr_default
             │
             └─ No match above? → Execute expr_default
```

---

## Side Effect Categories

```
                    SIDE_EFFECTS
                         │
        ┌────────────────┼────────────────┐
        │                │                │
       I/O            DATABASE         NETWORK
        │                │                │
    ┌───┴───┐        ┌───┴───┐        ┌───┴───┐
  READ   WRITE     READ   WRITE     READ   WRITE
    │      │         │      │         │      │
  stdin  stdout     DB     DB       HTTP   HTTP
  files  files    SELECT INSERT    GET    POST
                         UPDATE
                         DELETE

        │                │                │
   FILESYSTEM         SYSTEM           ENVIRONMENT
        │                │                │
    ┌───┴───┐        ┌───┴───┐        ┌───┴───┐
  READ   WRITE     RANDOM   TIME    READ   WRITE
    │      │         │        │       │      │
  files  files    RNG()   NOW()    ENV    ENV
  dirs   dirs                       vars   vars
```

---

## Type Checking Process

```
1. PARSE
   Source → AST
   
2. NAME RESOLUTION
   Resolve identifiers
   Check for undefined variables
   
3. TYPE INFERENCE
   Infer types for variable bindings
   Propagate types through expressions
   
4. TYPE CHECKING
   ├─ Check assignments
   ├─ Check function calls
   ├─ Check pattern exhaustiveness
   └─ Check RESULT/OPTIONAL unwrapping
   
5. EFFECT CHECKING
   ├─ Verify side effects declared
   ├─ Check effect propagation
   └─ Ensure pure functions stay pure
   
6. CONTRACT VERIFICATION
   ├─ Verify function bodies match contracts
   ├─ Verify STEPS produce OUTPUT type
   └─ Verify all code paths return

✅ TYPE-SAFE PROGRAM
```

---

## Data Flow: Immutable by Default

```
Immutable (default):
SET(x = 42)
    │
    └─ x = 42 (cannot change)

Mutable (explicit):
SET_MUT(counter = 0)
    │
    ├─ counter = 0
    │
UPDATE(counter = ADD(counter, 1))
    │
    └─ counter = 1 (can change)
```

---

## Module System

```
┌─────────────────────────────────────┐
│         MODULE math_utils           │
│                                     │
│  DEF add { ... }                    │
│  DEF multiply { ... }               │
│  DEF internal_helper { ... }        │  ← Private
│                                     │
│  EXPORT add                         │
│  EXPORT multiply                    │
└─────────────────────────────────────┘
                │
                │ IMPORT math_utils
                ▼
┌─────────────────────────────────────┐
│         MODULE calculator           │
│                                     │
│  IMPORT math_utils                  │
│                                     │
│  DEF calculate {                    │
│    SET(result = math_utils.add(...))│
│    ...                              │
│  }                                  │
│                                     │
│  EXPORT calculate                   │
└─────────────────────────────────────┘
```

---

## Async Execution Model

```
Synchronous:
func1() → func2() → func3() → result

Asynchronous with PROMISE:
func1() → PROMISE[T]
            │
            ▼
         AWAIT(promise)
            │
            ▼
          value:T

Asynchronous with STREAM:
func1() → STREAM[T]
            │
            ├─ STREAM.NEXT() → PROMISE[OPTIONAL[T]]
            │                        │
            │                        ├─ SOME(value) → process
            │                        └─ NONE → end
            │
            └─ Repeat until NONE
```

---

## Generic Type Instantiation

```
Generic Definition:
DEF identity[TYPE[T]] {
  INPUT: (value:T)
  OUTPUT: T
  ...
}

Generic Call (explicit):
identity[INT](42)
    │      │    │
    │      │    └─ Argument: 42
    │      └────── Type parameter: INT
    └───────────── Function: identity

Result: 42:INT
```

---

## RESULT Type Composition

```
Function A → RESULT[T1, ERROR]
                │
                ├─ OK(value1) → Function B(value1) → RESULT[T2, ERROR]
                │                                          │
                │                                          ├─ OK(value2) → Success
                │                                          └─ ERR(error) → Propagate
                │
                └─ ERR(error) → Propagate immediately
```

---

## OPTIONAL Type Handling

```
OPTIONAL[T]
    │
    ├─ SOME(value:T)
    │       │
    │       └─ Use value
    │
    └─ NONE
            │
            └─ Provide default or handle absence
```

---

## Compilation Pipeline

```
.kiru source file
    │
    ▼
┌─────────────┐
│   LEXER     │  → Tokens
└─────────────┘
    │
    ▼
┌─────────────┐
│   PARSER    │  → AST (Abstract Syntax Tree)
└─────────────┘
    │
    ▼
┌─────────────┐
│ TYPE CHECK  │  → Typed AST
└─────────────┘
    │
    ▼
┌─────────────┐
│EFFECT CHECK │  → Effect-verified AST
└─────────────┘
    │
    ▼
┌─────────────┐
│ LLVM CODEGEN│  → LLVM IR
└─────────────┘
    │
    ▼
┌─────────────┐
│ LLVM OPT    │  → Optimized LLVM IR
└─────────────┘
    │
    ▼
┌─────────────┐
│ NATIVE GEN  │  → Machine code (x86/ARM)
└─────────────┘
    │
    ▼
Executable binary
```

---

## Language Design Principles

```
┌─────────────────────────────────────────────────────────┐
│                   DESIGN PRINCIPLES                     │
├─────────────────────────────────────────────────────────┤
│                                                         │
│  1. UNAMBIGUOUS      → One way to express each idea     │
│                                                         │
│  2. TOKEN-EFFICIENT  → Optimized for LLM tokenizers     │
│                                                         │
│  3. EXPLICIT         → No implicit behavior             │
│                                                         │
│  4. FLAT             → No hidden state                  │
│                                                         │
│  5. AST-NATIVE       → Syntax mirrors AST               │
│                                                         │
│  6. SELF-VERIFYING   → Contracts enable verification    │
│                                                         │
│  7. AI-AWARE         → VERIFY marker for uncertainty    │
│                                                         │
└─────────────────────────────────────────────────────────┘
```

---

## Type Safety Guarantees

```
┌─────────────────────────────────────────────────────────┐
│              IF IT COMPILES, IT'S SAFE                  │
├─────────────────────────────────────────────────────────┤
│                                                         │
│  ✅ No type errors at runtime                           │
│  ✅ No null pointer exceptions                          │
│  ✅ No unhandled errors                                 │
│  ✅ No missing pattern match cases                      │
│  ✅ No hidden side effects                              │
│  ✅ No undefined behavior                               │
│  ✅ No implicit type conversions                        │
│                                                         │
│  The type system is the specification.                  │
│                                                         │
└─────────────────────────────────────────────────────────┘
```

---

## Comparison: Traditional vs KIRU-LANG

```
TRADITIONAL LANGUAGES          KIRU-LANG
─────────────────────────────────────────────────────────
Infix operators (a + b)    →   Function calls ADD(a, b)
Exceptions                 →   RESULT[T, ERROR]
null/nil/None              →   OPTIONAL[T]
Implicit side effects      →   Explicit SIDE_EFFECTS
Operator precedence        →   No precedence (all functions)
Implicit type coercion     →   Explicit conversions
Default parameters         →   All parameters required
Function overloading       →   Unique function names
Type inference everywhere  →   Local inference only
Inheritance                →   Composition
Global state               →   No global mutable state
Macros/metaprogramming     →   No macros
Reflection                 →   No reflection
Human-optimized syntax     →   AI-optimized syntax
```

---

## Example: Full Function Anatomy

```
DEF create_user {
  ┌────────────────────────────────────────────────────┐
  │ INPUT: (name:STRING, age:INT[0..150])              │
  │                                                    │
  │ • name: STRING (any valid UTF-8 string)            │
  │ • age: INT constrained to 0-150                    │
  └────────────────────────────────────────────────────┘
  
  ┌────────────────────────────────────────────────────┐
  │ OUTPUT: RESULT[UUID, ERROR]                        │
  │                                                    │
  │ • Success: UUID of created user                    │
  │ • Failure: ERROR with code and message             │
  └────────────────────────────────────────────────────┘
  
  ┌────────────────────────────────────────────────────┐
  │ SIDE_EFFECTS: [DB.WRITE]                           │
  │                                                    │
  │ • Declares this function writes to database        │
  │ • Compiler verifies all DB.WRITE calls             │
  └────────────────────────────────────────────────────┘
  
  ┌────────────────────────────────────────────────────┐
  │ STEPS: [                                           │
  │   // Validate age                                  │
  │   VALIDATE(                                        │
  │     GT(age, 0),                                    │
  │     ON_FAIL: RETURN RESULT.ERR(...)               │
  │   ),                                               │
  │                                                    │
  │   // Generate UUID                                 │
  │   SET(user_id = UUID.GENERATE()),                 │
  │                                                    │
  │   // Insert into database                          │
  │   DB.INSERT(                                       │
  │     table="users",                                 │
  │     data={name, age, user_id}                      │
  │   ),                                               │
  │                                                    │
  │   // Return success                                │
  │   RETURN RESULT.OK(user_id)                        │
  │ ]                                                  │
  └────────────────────────────────────────────────────┘
}
```

---

## The KIRU-LANG Philosophy

```
┌─────────────────────────────────────────────────────────┐
│                                                         │
│              "The AI is the author,                     │
│               the machine is the reader."               │
│                                                         │
│  Every design decision optimizes for:                   │
│                                                         │
│  • AI code generation quality                           │
│  • Machine verification completeness                    │
│  • Unambiguous semantics                                │
│  • Token efficiency                                     │
│  • Explicit contracts                                   │
│                                                         │
│  Humans are reviewers and decision-makers,              │
│  not the primary audience for the syntax.               │
│                                                         │
└─────────────────────────────────────────────────────────┘
```

---

**Version**: 1.0  
**For complete details**: See [KIRU-LANG-SPEC.md](KIRU-LANG-SPEC.md)
