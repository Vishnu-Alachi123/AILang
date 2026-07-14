# KIRU-LANG Type System Rules

## Overview

The KIRU-LANG type system is designed for complete static verification. Every type error must be caught at compile time. No runtime type errors are possible in well-typed programs.

## Core Principles

1. **Static typing** — All types known at compile time
2. **Structural typing** — Types compatible if structure matches
3. **No implicit coercion** — All conversions explicit
4. **Null safety** — NULL cannot inhabit non-OPTIONAL types
5. **Effect tracking** — Side effects part of type contract
6. **Exhaustiveness** — Pattern matching must cover all cases

---

## Type Categories

### 1. Scalar Types

#### INT
- **Representation**: Signed 64-bit integer
- **Range**: -9,223,372,036,854,775,808 to 9,223,372,036,854,775,807
- **Constrained INT**: `INT[min..max]` restricts range
  - Example: `INT[0..150]` for age validation
  - Compile-time error if literal outside range
  - Runtime validation required for computed values

#### FLOAT
- **Representation**: IEEE 754 double-precision (64-bit)
- **Special values**: Infinity, -Infinity, NaN
- **Operations**: Standard arithmetic, comparison (NaN != NaN)

#### BOOL
- **Values**: `TRUE`, `FALSE`
- **Operations**: AND, OR, NOT
- **No truthiness**: Only BOOL values in conditions

#### CHAR
- **Representation**: Single Unicode code point (U+0000 to U+10FFFF)
- **Encoding**: UTF-32 internally
- **Operations**: Equality, ordering

#### STRING
- **Representation**: UTF-8 encoded immutable byte sequence
- **Operations**: Concatenation, slicing, splitting, length
- **Indexing**: Returns OPTIONAL[CHAR] (may be out of bounds)

#### BYTE
- **Representation**: Unsigned 8-bit integer (0-255)
- **Use case**: Binary data, low-level operations

#### UUID
- **Representation**: RFC 4122 UUID (128-bit)
- **Generation**: `UUID.GENERATE()`
- **Parsing**: `UUID.FROM_STRING(s)` returns `RESULT[UUID, ERROR]`

#### NULL
- **Use**: Represents absence (discouraged, use OPTIONAL instead)
- **Restriction**: Cannot be assigned to non-OPTIONAL types

---

### 2. Composite Types

#### LIST[T]
- **Structure**: Ordered, indexed collection of type T
- **Immutability**: Operations return new lists
- **Indexing**: `LIST.GET(list, index)` returns `OPTIONAL[T]`
- **Type rule**: All elements must be type T

#### MAP[K, V]
- **Structure**: Key-value mapping
- **Key constraint**: K must be hashable (INT, STRING, UUID, BOOL, CHAR, BYTE)
- **Lookup**: `MAP.GET(map, key)` returns `OPTIONAL[V]`
- **Immutability**: Operations return new maps

#### SET[T]
- **Structure**: Unordered unique collection
- **Element constraint**: T must be hashable
- **Membership**: `SET.HAS(set, item)` returns BOOL
- **Immutability**: Operations return new sets

#### TUPLE[T1, T2, ..., Tn]
- **Structure**: Fixed-size heterogeneous collection
- **Access**: Pattern matching or positional destructuring
- **Type rule**: Each position has fixed type
- **Example**: `TUPLE[STRING, INT, BOOL]`

#### OPTIONAL[T]
- **Purpose**: Represents value that may not exist
- **Variants**:
  - `OPTIONAL.SOME(value)` — Contains value of type T
  - `OPTIONAL.NONE` — No value
- **Unwrapping**: Must use MATCH or TRY
- **Type rule**: Cannot use T where OPTIONAL[T] expected

#### RESULT[T, E]
- **Purpose**: Represents computation that may fail
- **Variants**:
  - `RESULT.OK(value)` — Success with value of type T
  - `RESULT.ERR(error)` — Failure with error of type E
- **Unwrapping**: Must use TRY or MATCH
- **Convention**: E is typically ERROR type
- **Type rule**: Functions that can fail must return RESULT

---

### 3. System Types

#### FUNC[INPUT, OUTPUT]
- **Purpose**: First-class function type
- **Structure**: INPUT is parameter tuple type, OUTPUT is return type
- **Example**: `FUNC[TUPLE[INT, INT], INT]` for binary int function
- **Closure**: Can capture immutable variables from scope

#### TYPE[T]
- **Purpose**: Generic type parameter
- **Usage**: In function/struct definitions
- **Binding**: Must be instantiated with concrete type
- **Example**: `DEF identity[TYPE[T]] { INPUT: (x:T), OUTPUT: T, ... }`

#### ERROR
- **Structure**: Built-in struct with fields:
  - `code: STRING` — Machine-readable error code
  - `message: STRING` — Human-readable description
- **Construction**: `ERROR(code="error_code", message="description")`
- **Usage**: Typically in `RESULT[T, ERROR]`

#### STREAM[T]
- **Purpose**: Asynchronous sequence of values
- **Operations**:
  - `STREAM.NEXT(stream)` — Returns `PROMISE[OPTIONAL[T]]`
  - End of stream indicated by `OPTIONAL.NONE`
- **Side effects**: STREAM operations require appropriate SIDE_EFFECTS

#### PROMISE[T]
- **Purpose**: Asynchronous computation result
- **Unwrapping**: `AWAIT(promise)` blocks until resolved
- **Type rule**: AWAIT can only be used in functions with async side effects
- **Composition**: Can chain with THEN/CATCH operations

---

## Type Checking Rules

### Rule 1: Assignment Compatibility

```
Variable of type T can be assigned value of type U if and only if:
  - T and U are identical types, OR
  - T and U are structurally equivalent (for STRUCT types)
```

**Examples**:
- ✅ `SET(x:INT = 42)`
- ✅ `SET(y:OPTIONAL[INT] = OPTIONAL.SOME(42))`
- ❌ `SET(z:INT = OPTIONAL.SOME(42))` — Type mismatch
- ❌ `SET(w:INT = "hello")` — Type mismatch

### Rule 2: Function Application

```
Function call f(arg1, arg2, ..., argN) is well-typed if:
  - f has type FUNC[TUPLE[T1, T2, ..., TN], R]
  - arg1 has type T1, arg2 has type T2, ..., argN has type TN
  - Result has type R
```

### Rule 3: Conditional Branches

```
IF(condition, THEN: expr1, ELSE: expr2) is well-typed if:
  - condition has type BOOL
  - expr1 and expr2 have the same type T
  - Result has type T
```

**Note**: Both branches must return same type (no implicit NULL)

### Rule 4: Pattern Matching Exhaustiveness

```
MATCH(value, cases) is well-typed if:
  - All cases cover all possible values of value's type, OR
  - A DEFAULT case is provided
  - All case expressions have the same type T
  - Result has type T
```

**Exhaustiveness checking**:
- BOOL: Must have TRUE and FALSE cases (or DEFAULT)
- ENUM: Must have case for each variant (or DEFAULT)
- OPTIONAL: Must have SOME and NONE cases (or DEFAULT)
- RESULT: Must have OK and ERR cases (or DEFAULT)

### Rule 5: Loop Body Types

```
Loop expressions (REPEAT, WHILE, FOR_EACH) have type NULL
  - Loop bodies execute for side effects only
  - Cannot return values from loops
  - Use LIST.MAP/FILTER/REDUCE for transformations
```

### Rule 6: RESULT Unwrapping

```
TRY(expr, ON_ERROR: handler) is well-typed if:
  - expr has type RESULT[T, E]
  - handler has type FUNC[E, T]
  - Result has type T
```

**Alternative**: Explicit MATCH on RESULT
```
MATCH(result, [
  CASE(RESULT.OK(value)): use_value,
  CASE(RESULT.ERR(error)): handle_error
])
```

### Rule 7: OPTIONAL Unwrapping

```
OPTIONAL[T] must be unwrapped via:
  - MATCH with SOME/NONE cases
  - TRY with ON_ERROR (if converted to RESULT)
  - Default value: MATCH(opt, [CASE(SOME(v)): v, DEFAULT: default_val])
```

### Rule 8: Generic Type Instantiation

```
Generic function DEF f[TYPE[T]] { ... } called as f[INT](args)
  - T is bound to INT throughout function body
  - All occurrences of T must be consistent
  - Type parameters must be explicitly provided (no inference)
```

### Rule 9: Struct Field Access

```
Given struct_value of type StructName with field field_name:TYPE
  - Access via pattern matching in MATCH
  - Or destructuring in SET: SET(StructName{field_name: x} = struct_value)
```

**No dot notation**: All access via pattern matching

### Rule 10: Collection Type Constraints

```
LIST[T]: T can be any type
MAP[K, V]: K must be hashable (INT, STRING, UUID, BOOL, CHAR, BYTE)
SET[T]: T must be hashable
```

**Hashable types**: INT, FLOAT, BOOL, CHAR, STRING, BYTE, UUID, ENUM (without data)

---

## Type Inference

KIRU-LANG uses **local type inference** only:

1. **Variable binding**: Type inferred from right-hand side
   ```
   SET(x = 42)  // x has type INT
   SET(y = "hello")  // y has type STRING
   ```

2. **Function parameters**: Must be explicitly annotated
   ```
   INPUT: (x:INT, y:STRING)  // Required
   ```

3. **Function return**: Must be explicitly declared
   ```
   OUTPUT: RESULT[UUID, ERROR]  // Required
   ```

4. **Generic instantiation**: Must be explicit
   ```
   identity[INT](42)  // Required, not identity(42)
   ```

**No global inference**: Types never inferred across function boundaries

---

## Structural Typing for Structs

Two struct types are compatible if they have the same fields with the same types:

```
STRUCT Person {
  name: STRING,
  age: INT
}

STRUCT User {
  name: STRING,
  age: INT
}
```

**Person and User are structurally equivalent** — can be used interchangeably

**Nominal typing for ENUMs**: Enum types are distinct even if structurally similar

---

## Effect Type System

Functions declare side effects in SIDE_EFFECTS clause:

```
DEF read_file {
  INPUT: (path:STRING)
  OUTPUT: RESULT[STRING, ERROR]
  SIDE_EFFECTS: [FS.READ]
  STEPS: [...]
}
```

### Effect Checking Rules

1. **Pure functions**: `SIDE_EFFECTS: []` cannot call functions with effects
2. **Effect propagation**: Function with effects can call pure or effectful functions
3. **Effect declaration**: All effects must be declared (no hidden effects)
4. **Effect categories**:
   - `IO.READ`, `IO.WRITE` — Standard I/O
   - `DB.READ`, `DB.WRITE` — Database operations
   - `NET.READ`, `NET.WRITE` — Network operations
   - `FS.READ`, `FS.WRITE` — Filesystem operations
   - `RANDOM` — Non-deterministic random generation
   - `TIME` — System time access
   - `ENV.READ`, `ENV.WRITE` — Environment variables

### Effect Composition

```
If function f calls function g:
  - f.SIDE_EFFECTS must include all of g.SIDE_EFFECTS
  - Compile error if f omits any of g's effects
```

**Example**:
```
DEF helper {
  SIDE_EFFECTS: [DB.READ]
  ...
}

DEF main {
  SIDE_EFFECTS: [DB.READ, IO.WRITE]  // Must include DB.READ
  STEPS: [
    helper(),  // OK
    ...
  ]
}
```

---

## Null Safety

### Rule: NULL is not a member of any type except OPTIONAL

```
✅ SET(x:OPTIONAL[INT] = OPTIONAL.NONE)
❌ SET(y:INT = NULL)  // Compile error
```

### Handling absence:

1. **Use OPTIONAL[T]** for values that may not exist
2. **Use RESULT[T, ERROR]** for operations that may fail
3. **Never use NULL** except in legacy interop (discouraged)

### OPTIONAL unwrapping:

```
DEF get_user_age {
  INPUT: (user_id:UUID)
  OUTPUT: INT
  SIDE_EFFECTS: [DB.READ]
  STEPS: [
    SET(user_opt = DB.GET_USER(user_id)),
    MATCH(user_opt, [
      CASE(OPTIONAL.SOME(user)): RETURN user.age,
      CASE(OPTIONAL.NONE): RETURN 0
    ])
  ]
}
```

---

## Error Handling Type Rules

### Rule: Functions that can fail must return RESULT[T, ERROR]

```
✅ OUTPUT: RESULT[UUID, ERROR]
❌ OUTPUT: UUID  // If function can fail
```

### Error propagation:

```
DEF create_user {
  INPUT: (name:STRING, age:INT)
  OUTPUT: RESULT[UUID, ERROR]
  SIDE_EFFECTS: [DB.WRITE]
  STEPS: [
    // Validate returns RESULT[NULL, ERROR]
    TRY(
      VALIDATE(GT(age, 0), ON_FAIL: RESULT.ERR(ERROR(code="invalid_age", message="Age must be positive"))),
      ON_ERROR: (err) -> RETURN RESULT.ERR(err)
    ),
    
    SET(user_id = UUID.GENERATE()),
    
    // DB.INSERT returns RESULT[NULL, ERROR]
    TRY(
      DB.INSERT(table="users", data={name, age, user_id}),
      ON_ERROR: (err) -> RETURN RESULT.ERR(err)
    ),
    
    RETURN RESULT.OK(user_id)
  ]
}
```

### TRY expression type rule:

```
TRY(expr:RESULT[T, E], ON_ERROR: handler:FUNC[E, T]) -> T
```

---

## Generic Type Rules

### Generic Function Definition

```
DEF map[TYPE[T], TYPE[U]] {
  INPUT: (list:LIST[T], func:FUNC[T, U])
  OUTPUT: LIST[U]
  SIDE_EFFECTS: []
  STEPS: [
    RETURN LIST.MAP(list, func)
  ]
}
```

### Generic Instantiation

```
// Explicit type parameters required
SET(result = map[INT, STRING](numbers, int_to_string))
```

### Type Parameter Constraints

Currently no trait/interface system, so:
- No constraints on TYPE parameters
- Runtime errors if operations not supported
- Future: Add trait system for constraints

---

## Async Type Rules

### PROMISE[T]

```
DEF fetch_data {
  INPUT: (url:STRING)
  OUTPUT: PROMISE[RESULT[STRING, ERROR]]
  SIDE_EFFECTS: [NET.READ]
  STEPS: [
    RETURN HTTP.GET(url)  // Returns PROMISE
  ]
}
```

### AWAIT type rule:

```
AWAIT(promise:PROMISE[T]) -> T
```

**Restriction**: AWAIT can only be used in functions with async side effects (NET, DB, etc.)

### STREAM[T]

```
DEF read_lines {
  INPUT: (path:STRING)
  OUTPUT: STREAM[STRING]
  SIDE_EFFECTS: [FS.READ]
  STEPS: [
    RETURN FS.STREAM_LINES(path)
  ]
}
```

### STREAM.NEXT type rule:

```
STREAM.NEXT(stream:STREAM[T]) -> PROMISE[OPTIONAL[T]]
```

---

## Type Conversion Rules

### No implicit conversions

All conversions must be explicit:

```
❌ SET(x:FLOAT = 42)  // INT to FLOAT
✅ SET(x:FLOAT = FLOAT.FROM_INT(42))

❌ SET(s:STRING = 42)  // INT to STRING
✅ SET(s:STRING = STRING.FROM_INT(42))
```

### Conversion functions return RESULT for fallible conversions:

```
INT.FROM_STRING("42") -> RESULT[INT, ERROR]
FLOAT.FROM_STRING("3.14") -> RESULT[FLOAT, ERROR]
UUID.FROM_STRING("...") -> RESULT[UUID, ERROR]
```

### Infallible conversions return direct value:

```
STRING.FROM_INT(42) -> STRING
STRING.FROM_FLOAT(3.14) -> STRING
```

---

## Type Checking Algorithm

### Phase 1: Parse
- Source code → AST
- Syntax errors reported

### Phase 2: Name Resolution
- Resolve all identifiers to declarations
- Check for undefined variables/functions
- Check for duplicate definitions

### Phase 3: Type Inference
- Infer types for variable bindings
- Propagate types through expressions

### Phase 4: Type Checking
- Check all assignments for compatibility
- Check function calls match signatures
- Check pattern matching exhaustiveness
- Check RESULT/OPTIONAL unwrapping

### Phase 5: Effect Checking
- Verify all side effects declared
- Check effect propagation through call graph
- Ensure pure functions don't call effectful functions

### Phase 6: Contract Verification
- Verify function bodies match INPUT/OUTPUT contracts
- Verify STEPS produce OUTPUT type
- Verify all code paths return

---

## Type Error Messages

Type errors must be precise and actionable:

### Example 1: Type mismatch
```
Error: Type mismatch in assignment
  Expected: INT
  Got: STRING
  Location: line 42, column 15
  
  SET(x:INT = "hello")
              ^^^^^^^
```

### Example 2: Missing RESULT unwrap
```
Error: RESULT[T, E] must be unwrapped
  Location: line 55, column 10
  
  SET(user_id = create_user("Alice", 30))
                ^^^^^^^^^^^^^^^^^^^^^^^^^
  
  Suggestion: Use TRY(..., ON_ERROR: ...) or MATCH
```

### Example 3: Non-exhaustive pattern match
```
Error: Non-exhaustive pattern match
  Missing cases: OPTIONAL.NONE
  Location: line 67, column 5
  
  MATCH(user_opt, [
    CASE(OPTIONAL.SOME(user)): user.name
  ])
  
  Suggestion: Add CASE(OPTIONAL.NONE) or DEFAULT clause
```

---

## Summary of Type System Guarantees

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

**Version**: 1.0  
**Status**: Complete type system rules for Phase 1
