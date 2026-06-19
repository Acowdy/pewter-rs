# Compiler Specification: Pewter Language

## Overview

Pewter is a general-purpose procedural programming language with syntax similar to Lua, targeting LLVM as its backend. The language features a minimal type system with three types: `bool`, `int`, and `()` (unit type).

## Language Features

- **Data Types**: `bool`, `int`, `()` (unit type)
- **Control Flow**: `if` and `while` statements
- **Arithmetic Operations**: `+`, `-`, `*`, `/`, `mod`
- **Comparison Operators**: `==`, `<>`, `<`, `<=`, `>`, `>=`
- **Backend**: LLVM IR

## Syntax

```
Module = { Definition };
Declaration = VariableDefinition | FunctionDefinition;
VariableDefinition = VariableSpec "=" Expression;
VariableSpec = Identifier TypeSpec;
FunctionDefinition = "func" Identifier "("  ")" TypeSpec Block "end";
ParameterList = VariableSpec { "," VariableSpec } [ "," ];

TypeSpec = ":" Type;
Type = "bool" | "int" | "(" [ Type ] ")";

Statement = IfStatement | WhileStatement | ReturnStatement | Expression | ";";
Block = { Statement };
IfStatement = "if" Expression Block [ "else" Block ] "end";
WhileStatement = "while" Expression Block "end";
ReturnStatement = "return" Expression;

Expression = Assignment | LogicalOr;
Assignment = Identifier "=" Expression;
LogicalOr = LogicalAnd [ "or" LogicalOr ];
LogicalAnd = LogicalNot [ "and" LocicalAnd ];
LogicalNot = [ "not" ] Comparison;
Comparison = Addition { CompareOperator Addition };
CompareOperator = "==" | "<>" | "<" | "<=" | ">" | ">=";
Addition = Addition "+" Multiplication
         | Addition "-" Multiplication
         | Multiplication;
Multiplication = Multiplication "*" Unary;
               | Multiplication "/" Unary
               | Multiplication "mod" Unary;
Unary = { UnaryOperator } Power;
UnaryOperator = "-";
Power = Postfix [ "^" Unary ];
Postfix = Atom { "(" ExpressionList ")" };
ExpressionList = Expression { "," Expression };
Atom = IntegerLiteral | BooleanLiteral | Identifier | "(" [ Expression ] ")";

// Lexical elements
IntegerLiteral = DecimalLiteral | HexLiteral | OctalLiteral | BinaryLiteral;
DecimalLiteral = IntegerLiteral "." Digit { Digit }
               | IntegerLiteral ("e" | "E") [ "-" ] Digit { Digit }
               | IntegerLiteral "." Digit { Digit } ("e" | "E") [ "-" ] Digit { Digit }
HexLiteral = "0" ("x" | "X") HexDigit { HexDigit };
OctalLiteral = "0" ("o" | "O") OctalDigit { OctalDigit };
BinaryLiteral = "0" ("b" | "B") BinaryDigit { BinaryDigit };
Digit = "0" ... "9";
HexDigit = Digit | "a" ... "f" | "A" ... "F";
OctalDigit = "0" ... "7";
BinaryDigit = "0" | "1";
BooleanLiteral = "true" | "false";
Identifier = [ "$" ] Letter { Letter | Digit };
Letter = "_" | "a" ... "z" | "A" ... "Z";
```

Semicolons are not required to terminate statements.
To keep the grammar unambiguous without explicit semicolons, newlines are not permitted in
the following places:

- Between a unary operator and its operand
- Before the left parenthesis of a function call

## Type System

### Types

```
Type = "bool" | "int" | "()";
```

### Type Rules

- All expressions have a static type
- Literals have their obvious types: `true`/`false` → `bool`, numbers → `int`, `()` → `()`
- As with Ruby or Python, variables assigned to are considered local to the function
- Type checking enforces consistency in binary operations
- Comparison operators return `bool`
- Arithmetic operators return their operand types

## Intermediate Representation

The compiler will generate an intermediate representation (IR) directly from the source code, which is then converted to LLVM IR. This IR serves as a platform-independent representation that makes code generation and optimization easier.

### IR Instruction Format

```rust
enum IRInstruction {
    // Literals
    LoadConstInt(i64),
    LoadConstBool(bool),
    LoadConstUnit,

    // Variables
    LoadVar(Ident),
    StoreVar(Ident, ValueRef),

    // Operations
    Add(ValueRef, ValueRef),
    Sub(ValueRef, ValueRef),
    Mul(ValueRef, ValueRef),
    Div(ValueRef, ValueRef),
    Mod(ValueRef, ValueRef),
    Eq(ValueRef, ValueRef),
    Neq(ValueRef, ValueRef),
    Lt(ValueRef, ValueRef),
    Leq(ValueRef, ValueRef),
    Gt(ValueRef, ValueRef),
    Geq(ValueRef, ValueRef),
    And(ValueRef, ValueRef),
    Or(ValueRef, ValueRef),
    Not(ValueRef),
    Neg(ValueRef),

    // Control flow
    Jump(BlockId),
    Branch(ValueRef, BlockId, BlockId),
    Return(Option<ValueRef>),

    // Function calls
    Call(Ident, Vec<ValueRef>),
}
```

### IR Data Structure

```rust
struct IRFunction {
    name: Ident,
    params: Vec<(Ident, Type)>,
    return_type: Type,
    blocks: Vec<Block>,
}

struct Block {
    id: BlockId,
    instructions: Vec<IRInstruction>,
}
```

### IR Construction Examples

**Arithmetic operation:**

- `Add(Literal(5), Literal(3))` → `[LoadConstInt(5), LoadConstInt(3), Add]`

**Comparison:**

- `Lt(Ident(x), Literal(0))` → `[LoadVar(x), LoadConstInt(0), Lt]`

**If statement:**

- `If(Lt(Ident(x), Literal(0)), Block1, Some(Block2))` → `[LoadVar(x), LoadConstInt(0), Lt, Branch(result, block1_id, block2_id)]`

**While loop:**

- `While(Gt(Ident(i), Literal(0)), Block)` → `[LoadVar(i), LoadConstInt(0), Gt, Branch(result, loop_body_id, exit_id), ...]`

### Value Reference System

```rust
type ValueRef = usize; // Index into instruction array

type BlockId = usize;
```

### Processing Pipeline

1. **IR Construction**: The parser emits IR directly from source code
2. **Basic Block Identification**: Control flow instructions (`Jump`, `Branch`) define basic blocks
3. **Dead Code Elimination**: Remove unreachable instructions
4. **Constant Folding**: Evaluate constant expressions at compile time
5. **LLVM IR Emission**: Convert IR instructions to LLVM IR

### Benefits of This IR

- **Platform Independence**: The IR is independent of the target architecture
- **Simpler Optimization**: Easier to implement optimizations at this level
- **Clear Data Flow**: Explicit value references make data flow analysis straightforward
- **Structured Control Flow**: Basic blocks provide a natural structure for control flow
- **Easy Debugging**: The IR is more human-readable than raw LLVM IR

## Compiler Architecture

### Phases

1. **Lexical Analysis**: Tokenize source code using logos
2. **Parsing**: Emit IR directly using recursive descent or parser generator
3. **Type Checking on IR**: Type checking and name resolution on IR instructions
4. **IR Optimization**: Dead code elimination and constant folding on IR
5. **LLVM Integration**: Convert IR to LLVM IR
6. **LLVM Module Creation**: Create and optimize LLVM module

### LLVM Backend Details

- **Basic Blocks**: Each IR instruction creates appropriate LLVM blocks
- **Values**: LLVM values represent IR values
- **Control Flow**: `if` → `br`/`switch`, `while` → `br` loop
- **Memory**: Stack allocation for IR variables
- **Functions**: LLVM function definitions with proper signatures

## Testing Strategy

### Test Cases

1. **Basic Operations**: Arithmetic, comparisons, logical operations
2. **Control Flow**: `if`, `while`, nested constructs
3. **Variables**: Declaration, assignment, scoping
4. **Functions**: Parameter passing, return values
5. **Edge Cases**: Empty blocks, complex expressions

### Test Framework

- Use Rust's built-in testing framework
- Add integration tests for generated LLVM IR
- Include example programs in test suite

## Dependencies

- Rust compiler (stable)
- LLVM bindings (likely `inkwell` or similar)
- Logos for lexing (already exists)
- Parser generator (maybe `pest` or hand-written recursive descent)

## Output

The compiler will produce:

- LLVM IR assembly files
- Object files
- Optionally: executable binaries

This specification provides a complete roadmap for implementing the Pewter compiler. The existing lexer provides a strong foundation, and the language's simplicity makes it ideal for a proof of concept.
