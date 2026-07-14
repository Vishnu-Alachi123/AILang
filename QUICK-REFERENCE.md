# KIRU-LANG Quick Reference

A concise reference for KIRU-LANG syntax and constructs.

---

## Function Definition

```kiru
DEF function_name {
  INPUT: (param1:TYPE1, param2:TYPE2)
  OUTPUT: RETURN_TYPE
  SIDE_EFFECTS: [EFFECT1, EFFECT2]
  STEPS: [
    step1,
    step2,
    RETURN result
  ]
}
```

---

## Types

### Primitives
```kiru
INT                    // 64-bit signed integer
INT[0..100]           // Range-constrained integer
FLOAT                 // 64-bit floating point
BOOL                  // TRUE or FALSE
CHAR                  // Unicode code point
STRING                // UTF-8 string
BYTE                  // 8-bit unsigned integer
UUID                  // RFC 4122 UUID
NULL                  // Absence (use sparingly)
```

### Composites
```kiru
LIST[T]               // Ordered collection
MAP[K, V]             // Key-value mapping
SET[T]                // Unique collection
TUPLE[T1, T2, T3]     // Fixed-size heterogeneous
OPTIONAL[T]           // May or may not exist
RESULT[T, E]          // Success or failure
```

### System
```kiru
FUNC[INPUT, OUTPUT]   // Function type
TYPE[T]               // Generic parameter
ERROR                 // Error value
PROMISE[T]            // Async result
STREAM[T]             // Async sequence
```

---

## Variable Binding

```kiru
SET(x = 42)                    // Immutable
SET_MUT(counter = 0)           // Mutable
UPDATE(counter = ADD(counter, 1))  // Update mutable
```

---

## Conditionals

```kiru
IF(condition, THEN: expr1, ELSE: expr2)

IF(GT(x, 0),
  THEN: RETURN "positive",
  ELSE: RETURN "non-positive"
)
```

---

## Pattern Matching

```kiru
MATCH(value, [
  CASE(pattern1): expr1,
  CASE(pattern2): expr2,
  DEFAULT: expr_default
])

// Example
MATCH(result, [
  CASE(RESULT.OK(value)): value,
  CASE(RESULT.ERR(error)): 0
])
```

---

## Loops

```kiru
REPEAT(10, BODY: [
  IO.PRINTLN("Hello")
])

WHILE(LT(i, 10), BODY: [
  UPDATE(i = ADD(i, 1))
])

FOR_EACH(item IN list, BODY: [
  IO.PRINTLN(item)
])
```

---

## Error Handling

```kiru
// Return RESULT
RETURN RESULT.OK(value)
RETURN RESULT.ERR(ERROR(code="error_code", message="description"))

// Unwrap RESULT
TRY(
  expression_returning_result,
  ON_ERROR: (err) -> RETURN RESULT.ERR(err)
)

// Validate
VALIDATE(
  condition,
  ON_FAIL: RETURN RESULT.ERR(ERROR(code="...", message="..."))
)
```

---

## Optional Handling

```kiru
// Create OPTIONAL
OPTIONAL.SOME(value)
OPTIONAL.NONE

// Unwrap OPTIONAL
MATCH(opt, [
  CASE(OPTIONAL.SOME(value)): use_value,
  CASE(OPTIONAL.NONE): default_value
])
```

---

## Operators

### Arithmetic
```kiru
ADD(a, b)      // Addition
SUB(a, b)      // Subtraction
MUL(a, b)      // Multiplication
DIV(a, b)      // Division
MOD(a, b)      // Modulo
POW(a, b)      // Exponentiation
NEG(a)         // Negation
```

### Comparison
```kiru
EQ(a, b)       // Equal
NEQ(a, b)      // Not equal
LT(a, b)       // Less than
LTE(a, b)      // Less than or equal
GT(a, b)       // Greater than
GTE(a, b)      // Greater than or equal
```

### Logical
```kiru
AND(a, b)      // Logical AND
OR(a, b)       // Logical OR
NOT(a)         // Logical NOT
```

---

## String Operations

```kiru
STR.CONCAT(s1, s2)           // Concatenate
STR.LENGTH(s)                // Length
STR.SLICE(s, start, end)     // Substring
STR.SPLIT(s, delimiter)      // Split to list
STR.JOIN(list, separator)    // Join list
```

---

## List Operations

```kiru
LIST.APPEND(list, item)      // Add to end
LIST.GET(list, index)        // Get by index (returns OPTIONAL)
LIST.LENGTH(list)            // Length
LIST.MAP(list, func)         // Transform elements
LIST.FILTER(list, pred)      // Filter elements
LIST.REDUCE(list, init, func) // Fold/reduce
```

---

## Map Operations

```kiru
MAP.GET(map, key)            // Get value (returns OPTIONAL)
MAP.SET(map, key, value)     // Set key-value
MAP.HAS(map, key)            // Check existence
```

---

## Set Operations

```kiru
SET.ADD(set, item)           // Add item
SET.HAS(set, item)           // Check membership
```

---

## Struct Definition

```kiru
STRUCT StructName {
  field1: TYPE1,
  field2: TYPE2,
  field3: TYPE3
}

// Instantiation
StructName{field1: value1, field2: value2, field3: value3}

// Pattern matching
MATCH(struct_value, [
  CASE(StructName{field1: f1, field2: f2, field3: f3}):
    use_fields
])
```

---

## Enum Definition

```kiru
ENUM EnumName {
  VARIANT1,                              // Simple
  VARIANT2(TYPE),                        // Tuple variant
  VARIANT3{field1: TYPE1, field2: TYPE2} // Struct variant
}

// Instantiation
EnumName.VARIANT1
EnumName.VARIANT2(value)
EnumName.VARIANT3{field1: val1, field2: val2}

// Pattern matching
MATCH(enum_value, [
  CASE(EnumName.VARIANT1): expr1,
  CASE(EnumName.VARIANT2(v)): expr2,
  CASE(EnumName.VARIANT3{field1: f1, field2: f2}): expr3
])
```

---

## Generics

```kiru
DEF generic_func[TYPE[T], TYPE[U]] {
  INPUT: (x:T, y:U)
  OUTPUT: TUPLE[T, U]
  SIDE_EFFECTS: []
  STEPS: [
    RETURN TUPLE(x, y)
  ]
}

// Call with explicit types
generic_func[INT, STRING](42, "hello")
```

---

## Modules

```kiru
// Define module
MODULE module_name

// Import
IMPORT other_module
IMPORT other_module AS alias
IMPORT other_module.{symbol1, symbol2}

// Export
EXPORT function_name
EXPORT TypeName
```

---

## Async Operations

```kiru
// PROMISE
DEF async_func {
  INPUT: (url:STRING)
  OUTPUT: PROMISE[RESULT[STRING, ERROR]]
  SIDE_EFFECTS: [NET.READ]
  STEPS: [
    RETURN HTTP.GET(url)
  ]
}

// AWAIT
SET(result = AWAIT(promise))

// STREAM
DEF stream_func {
  INPUT: (path:STRING)
  OUTPUT: STREAM[STRING]
  SIDE_EFFECTS: [FS.READ]
  STEPS: [
    RETURN FS.STREAM_LINES(path)
  ]
}

// Process stream
SET(next_promise = STREAM.NEXT(stream))
SET(next_opt = AWAIT(next_promise))
```

---

## Side Effects

```kiru
SIDE_EFFECTS: []                    // Pure function
SIDE_EFFECTS: [IO.READ]            // Read from stdin/files
SIDE_EFFECTS: [IO.WRITE]           // Write to stdout/files
SIDE_EFFECTS: [DB.READ]            // Database read
SIDE_EFFECTS: [DB.WRITE]           // Database write
SIDE_EFFECTS: [NET.READ]           // Network read
SIDE_EFFECTS: [NET.WRITE]          // Network write
SIDE_EFFECTS: [FS.READ]            // Filesystem read
SIDE_EFFECTS: [FS.WRITE]           // Filesystem write
SIDE_EFFECTS: [RANDOM]             // Random generation
SIDE_EFFECTS: [TIME]               // System time
SIDE_EFFECTS: [ENV.READ]           // Read environment
SIDE_EFFECTS: [ENV.WRITE]          // Write environment
```

---

## Type Conversions

```kiru
// To string
STRING.FROM_INT(42)
STRING.FROM_FLOAT(3.14)

// From string (returns RESULT)
INT.FROM_STRING("42")
FLOAT.FROM_STRING("3.14")
UUID.FROM_STRING("...")

// Float from int
FLOAT.FROM_INT(42)
```

---

## UUID Operations

```kiru
UUID.GENERATE()                     // Generate new UUID
UUID.FROM_STRING(s)                 // Parse from string (returns RESULT)
UUID.TO_STRING(uuid)                // Convert to string
```

---

## VERIFY Block

```kiru
VERIFY {
  STEPS: [
    // AI-uncertain code that needs human review
    // Does not affect execution
  ]
}
```

---

## Literals

```kiru
// Integer
42
-100

// Float
3.14
-2.5
1.0e10

// Boolean
TRUE
FALSE

// Char
'a'
'\n'
'\u0041'

// String
"hello"
"multi\nline"

// NULL
NULL

// List
[1, 2, 3]
[]

// Map
{key1: value1, key2: value2}
{}

// Set
SET{1, 2, 3}
SET{}

// Tuple
TUPLE(1, "hello", TRUE)
```

---

## Comments

```kiru
// Single-line comment

/*
  Multi-line
  comment
*/
```

---

## Common Patterns

### Safe Division
```kiru
IF(EQ(b, 0),
  THEN: RETURN RESULT.ERR(ERROR(code="div_by_zero", message="...")),
  ELSE: RETURN RESULT.OK(DIV(a, b))
)
```

### List Iteration
```kiru
FOR_EACH(item IN list, BODY: [
  process(item)
])
```

### Error Propagation
```kiru
SET(result1 = func1())
SET(value1 = TRY(result1, ON_ERROR: (err) -> RETURN RESULT.ERR(err)))

SET(result2 = func2(value1))
SET(value2 = TRY(result2, ON_ERROR: (err) -> RETURN RESULT.ERR(err)))

RETURN RESULT.OK(value2)
```

### Optional Unwrapping
```kiru
MATCH(optional, [
  CASE(OPTIONAL.SOME(value)): use_value,
  CASE(OPTIONAL.NONE): default_value
])
```

### Validation Chain
```kiru
VALIDATE(condition1, ON_FAIL: RETURN RESULT.ERR(...)),
VALIDATE(condition2, ON_FAIL: RETURN RESULT.ERR(...)),
VALIDATE(condition3, ON_FAIL: RETURN RESULT.ERR(...)),
RETURN RESULT.OK(value)
```

---

## Reserved Keywords

```
DEF, INPUT, OUTPUT, SIDE_EFFECTS, STEPS, RETURN,
SET, SET_MUT, UPDATE,
IF, THEN, ELSE, MATCH, CASE, DEFAULT,
REPEAT, WHILE, FOR_EACH, IN, BODY,
TRY, ON_ERROR, ON_FAIL,
STRUCT, ENUM, TYPE,
IMPORT, EXPORT, AS, MODULE,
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

---

## Naming Conventions

- **Functions**: `snake_case` (e.g., `calculate_total`)
- **Types**: `PascalCase` (e.g., `UserAccount`)
- **Variables**: `snake_case` (e.g., `user_id`)
- **Constants**: `UPPER_SNAKE_CASE` (e.g., `MAX_RETRIES`)
- **Enum variants**: `UPPER_SNAKE_CASE` (e.g., `SUCCESS`)

---

**Version**: 1.0  
**For full details**: See [KIRU-LANG-SPEC.md](KIRU-LANG-SPEC.md)
