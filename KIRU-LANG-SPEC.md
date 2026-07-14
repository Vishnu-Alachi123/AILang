# KIRU-LANG Language Specification v1.0

## Mission Statement

KIRU-LANG is a programming language optimized for AI code generation, not human readability. The AI is the author, the machine is the only reader. Every design decision prioritizes unambiguous generation, token efficiency, and machine-verifiable correctness.

## Core Design Principles

1. **Unambiguous** — One way to express any idea, no exceptions
2. **Token-efficient** — Syntax co-designed with LLM tokenizer chunking patterns
3. **Explicit** — No implicit behavior, no magic, no conventions
4. **Flat** — No hidden state, every dependency declared
5. **AST-native** — Syntax mirrors its abstract syntax tree
6. **Self-verifying** — Contracts, types, and side effects in every declaration
7. **AI-confidence aware** — VERIFY marker for uncertain code blocks

## Execution Model

- **Target**: Compile to LLVM IR for native x86/ARM execution
- **Future target**: WebAssembly
- **Paradigm**: Functional core with controlled imperative escape hatches
- **Purity**: All functions are pure by default
- **Side effects**: Must be explicitly declared in function contracts

## Type System

### Primitive Types

#### Scalar Types
- `INT` — Signed 64-bit integer (range: -2^63 to 2^63-1)
- `INT[min..max]` — Range-constrained integer (e.g., `INT[0..150]`)
- `FLOAT` — IEEE 754 double-precision floating point
- `BOOL` — Boolean (TRUE or FALSE)
- `CHAR` — Single Unicode code point
- `STRING` — UTF-8 encoded string (immutable)
- `BYTE` — Unsigned 8-bit integer (0-255)
- `NULL` — Represents absence of value (use sparingly, prefer OPTIONAL)
- `UUID` — RFC 4122 UUID

#### Composite Types
- `LIST[T]` — Ordered collection of type T
- `MAP[K, V]` — Key-value mapping (K must be hashable)
- `SET[T]` — Unordered unique collection (T must be hashable)
- `TUPLE[T1, T2, ..., Tn]` — Fixed-size heterogeneous collection
- `ENUM` — Named set of discrete values
- `STRUCT` — Named product type with fields
- `OPTIONAL[T]` — Value that may or may not exist (SOME(value) or NONE)
- `RESULT[T, E]` — Success (OK(value)) or failure (ERR(error))

#### System Types
- `FUNC[INPUT, OUTPUT]` — First-class function type
- `TYPE[T]` — Generic type parameter
- `ERROR` — Error value with code and message
- `STREAM[T]` — Asynchronous sequence of values
- `PROMISE[T]` — Asynchronous computation result

### Type Rules

1. **No implicit coercion** — All type conversions must be explicit
2. **Structural typing** — Types are compatible if their structure matches
3. **Generic instantiation** — TYPE parameters must be explicitly bound
4. **Null safety** — NULL cannot be assigned to non-OPTIONAL types
5. **Error propagation** — RESULT types must be unwrapped or propagated

## Function Declaration

Every function follows this exact structure:

```
DEF function_name {
  INPUT: (param1:TYPE1, param2:TYPE2, ...)
  OUTPUT: RETURN_TYPE
  SIDE_EFFECTS: [EFFECT1, EFFECT2, ...]
  STEPS: [
    step1,
    step2,
    ...
  ]
}
```

### Contract Components

#### INPUT
- Declares all function parameters with types
- Supports range constraints: `age:INT[0..150]`
- Empty for zero-parameter functions: `INPUT: ()`

#### OUTPUT
- Declares the return type
- Functions that can fail must return `RESULT[T, ERROR]`
- Functions with no return use `OUTPUT: NULL`

#### SIDE_EFFECTS
- Explicit declaration of all side effects
- Empty list `[]` for pure functions
- Valid effects:
  - `IO.READ` — Read from stdin/files
  - `IO.WRITE` — Write to stdout/files
  - `DB.READ` — Database read
  - `DB.WRITE` — Database write/update/delete
  - `NET.READ` — Network read
  - `NET.WRITE` — Network write
  - `FS.READ` — Filesystem read
  - `FS.WRITE` — Filesystem write/delete
  - `RANDOM` — Non-deterministic random generation
  - `TIME` — Access system time
  - `ENV.READ` — Read environment variables
  - `ENV.WRITE` — Modify environment

#### STEPS
- Sequential list of operations
- Each step is an expression or statement
- Last expression is the implicit return (or explicit RETURN)

## Language Constructs

### Variable Binding

```
SET(variable_name = expression)
```

- Immutable by default
- Scoped to the enclosing block
- Type inferred from expression

### Mutable Variables

```
SET_MUT(variable_name = initial_value)
UPDATE(variable_name = new_value)
```

- Explicit mutability declaration
- UPDATE can only be used on SET_MUT variables

### Conditionals

```
IF(condition, THEN: expression)
IF(condition, THEN: expression, ELSE: expression)
```

- Both branches must return the same type
- Condition must be BOOL

### Pattern Matching

```
MATCH(value, [
  CASE(pattern1): expression1,
  CASE(pattern2): expression2,
  DEFAULT: expression_default
])
```

- Exhaustive matching required (or DEFAULT clause)
- Patterns can be literals, types, or destructuring

### Loops

```
REPEAT(count, BODY: [steps])
WHILE(condition, BODY: [steps])
FOR_EACH(item IN collection, BODY: [steps])
```

- No C-style for loops
- REPEAT for fixed iterations
- WHILE for conditional loops
- FOR_EACH for collection iteration

### Error Handling

```
TRY(
  expression_that_returns_result,
  ON_ERROR: error_handler
)
```

- Unwraps RESULT[T, ERROR]
- ON_ERROR receives the ERROR value
- Alternative: explicit MATCH on RESULT

### Result Construction

```
RESULT.OK(value)
RESULT.ERR(ERROR(code="error_code", message="description"))
```

### Optional Handling

```
OPTIONAL.SOME(value)
OPTIONAL.NONE
```

### Struct Definition

```
STRUCT StructName {
  field1: TYPE1,
  field2: TYPE2,
  ...
}
```

### Struct Instantiation

```
StructName{field1: value1, field2: value2}
```

### Enum Definition

```
ENUM EnumName {
  VARIANT1,
  VARIANT2(TYPE),
  VARIANT3{field1: TYPE1, field2: TYPE2}
}
```

- Simple variants (no data)
- Tuple variants (single unnamed value)
- Struct variants (named fields)

### Module System

```
IMPORT module_name
IMPORT module_name AS alias
IMPORT module_name.{symbol1, symbol2}
EXPORT symbol_name
```

- Explicit imports and exports
- No wildcard imports
- No circular dependencies allowed

### Generics

```
DEF generic_function[TYPE[T]] {
  INPUT: (value:T)
  OUTPUT: T
  SIDE_EFFECTS: []
  STEPS: [
    RETURN value
  ]
}
```

- TYPE parameters declared in square brackets
- Can have multiple type parameters: `[TYPE[T], TYPE[U]]`

### Async Operations

```
PROMISE[T] — Represents future value
AWAIT(promise_expression) — Blocks until promise resolves
STREAM[T] — Asynchronous sequence
STREAM.NEXT(stream) — Get next value from stream
```

### Verification Marker

```
VERIFY {
  STEPS: [
    // AI-uncertain code that needs human review
  ]
}
```

- Marks code blocks that AI is uncertain about
- Does not affect execution
- Used for code review tooling

## Operators

### Arithmetic
- `ADD(a, b)` — Addition
- `SUB(a, b)` — Subtraction
- `MUL(a, b)` — Multiplication
- `DIV(a, b)` — Division (returns RESULT for divide-by-zero)
- `MOD(a, b)` — Modulo
- `POW(a, b)` — Exponentiation
- `NEG(a)` — Negation

### Comparison
- `EQ(a, b)` — Equality
- `NEQ(a, b)` — Inequality
- `LT(a, b)` — Less than
- `LTE(a, b)` — Less than or equal
- `GT(a, b)` — Greater than
- `GTE(a, b)` — Greater than or equal

### Logical
- `AND(a, b)` — Logical AND
- `OR(a, b)` — Logical OR
- `NOT(a)` — Logical NOT

### String Operations
- `STR.CONCAT(s1, s2)` — Concatenate strings
- `STR.LENGTH(s)` — String length
- `STR.SLICE(s, start, end)` — Substring
- `STR.SPLIT(s, delimiter)` — Split into LIST[STRING]
- `STR.JOIN(list, separator)` — Join LIST[STRING]

### Collection Operations
- `LIST.APPEND(list, item)` — Add to end (returns new list)
- `LIST.GET(list, index)` — Get by index (returns OPTIONAL[T])
- `LIST.LENGTH(list)` — List length
- `LIST.MAP(list, func)` — Transform each element
- `LIST.FILTER(list, predicate)` — Keep matching elements
- `LIST.REDUCE(list, initial, func)` — Fold operation
- `MAP.GET(map, key)` — Get value (returns OPTIONAL[V])
- `MAP.SET(map, key, value)` — Set key-value (returns new map)
- `MAP.HAS(map, key)` — Check key existence
- `SET.ADD(set, item)` — Add item (returns new set)
- `SET.HAS(set, item)` — Check membership

## Built-in Functions

### Validation
```
VALIDATE(condition, ON_FAIL: result_expression)
```
- Checks condition, returns ON_FAIL if false
- Used for precondition checking

### Type Conversion
```
INT.FROM_STRING(s) — Returns RESULT[INT, ERROR]
FLOAT.FROM_STRING(s) — Returns RESULT[FLOAT, ERROR]
STRING.FROM_INT(i) — Returns STRING
STRING.FROM_FLOAT(f) — Returns STRING
```

### UUID Generation
```
UUID.GENERATE() — Returns UUID
UUID.FROM_STRING(s) — Returns RESULT[UUID, ERROR]
```

## Error Handling Philosophy

1. **No exceptions** — All errors are values
2. **Explicit failure modes** — Functions declare they can fail via RESULT
3. **Propagation** — Errors propagate through RESULT chains
4. **Recovery** — TRY/ON_ERROR or MATCH for error handling

## Memory Model

1. **Immutable by default** — All values are immutable unless SET_MUT
2. **No manual memory management** — Automatic memory management via LLVM
3. **No pointers** — References are implicit and safe
4. **Copy semantics** — Small types copied, large types reference-counted

## Compilation Model

1. **Parse** — Source → AST
2. **Type check** — Verify all contracts and types
3. **Effect check** — Verify SIDE_EFFECTS declarations match usage
4. **Lower** — AST → LLVM IR
5. **Optimize** — LLVM optimization passes
6. **Codegen** — LLVM IR → native machine code

## What KIRU-LANG Does NOT Have

- No syntax sugar or shortcuts
- No operator overloading
- No implicit type coercion
- No undefined behavior
- No null pointer exceptions (use OPTIONAL)
- No inheritance (use composition)
- No exceptions (use RESULT)
- No macros or metaprogramming
- No reflection
- No global mutable state
- No implicit conversions
- No default parameters
- No variadic functions
- No function overloading

## Reserved Keywords

```
DEF, INPUT, OUTPUT, SIDE_EFFECTS, STEPS, RETURN,
SET, SET_MUT, UPDATE,
IF, THEN, ELSE, MATCH, CASE, DEFAULT,
REPEAT, WHILE, FOR_EACH, IN, BODY,
TRY, ON_ERROR, ON_FAIL,
STRUCT, ENUM, TYPE,
IMPORT, EXPORT, AS,
AWAIT, PROMISE, STREAM,
VERIFY,
INT, FLOAT, BOOL, CHAR, STRING, BYTE, NULL, UUID,
LIST, MAP, SET, TUPLE, OPTIONAL, RESULT, FUNC, ERROR,
TRUE, FALSE, SOME, NONE, OK, ERR,
AND, OR, NOT,
ADD, SUB, MUL, DIV, MOD, POW, NEG,
EQ, NEQ, LT, LTE, GT, GTE,
IO, DB, NET, FS, RANDOM, TIME, ENV, READ, WRITE,
VALIDATE
```

## Comments

```
// Single-line comment
/* Multi-line
   comment */
```

- Comments are for AI context only
- Not part of the formal grammar
- Stripped during parsing

## File Structure

```
// Optional module declaration
MODULE module_name

// Imports
IMPORT dependency1
IMPORT dependency2

// Type definitions
STRUCT TypeName { ... }
ENUM EnumName { ... }

// Function definitions
DEF function1 { ... }
DEF function2 { ... }

// Exports
EXPORT function1
EXPORT TypeName
```

## Naming Conventions

- **Functions**: snake_case (e.g., `calculate_total`)
- **Types**: PascalCase (e.g., `UserAccount`)
- **Variables**: snake_case (e.g., `user_id`)
- **Constants**: UPPER_SNAKE_CASE (e.g., `MAX_RETRIES`)
- **Enum variants**: UPPER_SNAKE_CASE (e.g., `SUCCESS`, `FAILURE`)

## Token Efficiency Considerations

1. **Keyword selection** — Common operations use short tokens
2. **Delimiter choice** — Braces, brackets, and parens chosen for tokenizer efficiency
3. **Whitespace** — Significant only as separator, not for structure
4. **Identifier length** — No artificial limits, but shorter is better for tokens

## Machine Verifiability

Every program can be mechanically verified for:
1. **Type correctness** — All types match
2. **Effect correctness** — All side effects declared
3. **Exhaustiveness** — All MATCH cases covered
4. **Null safety** — No NULL in non-OPTIONAL contexts
5. **Error handling** — All RESULT types handled
6. **Contract compliance** — Function bodies match contracts

---

**Version**: 1.0  
**Status**: Complete specification for Phase 1  
**Next Phase**: EBNF Grammar Definition
