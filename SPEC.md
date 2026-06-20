# Compiler Specification: Pewter Language

## Overview

Pewter is a general-purpose procedural programming language with syntax similar to Lua, targeting LLVM as its backend. The language features a minimal type system with three types: `bool`, `int`, and `()` (unit type).

### Design Goals

- **Simplicity**: Minimal syntax and type system to reduce implementation complexity
- **LLVM Integration**: Direct generation of LLVM IR for maximum portability
- **Static Typing**: All expressions have static types for better error detection
- **Performance**: Efficient IR optimizations before LLVM code generation
- **Debuggability**: Human-readable IR for easier debugging and optimization

### Language Characteristics

- **Procedural**: No object-oriented features, focuses on functions and control flow
- **First-class Functions**: Functions can be defined and called
- **Static Scope**: Variables are local to their enclosing function (lexical scoping)
- **No Mutability Constraints**: Variables can be reassigned
- **No Aliasing**: No pointers or references, simplifying memory management

### Target Audience

This specification is intended for developers familiar with:

- Rust programming language
- LLVM IR and compilation pipelines
- Parsing techniques (recursive descent preferred)
- Type systems and type checking
- Compiler optimization concepts

## Syntax

### Grammar Definition

```
Module = { FunctionDefinition };
FunctionDefinition = "func" Identifier "(" ParameterList ")" TypeSpec Block "end";
ParameterList = VariableSpec { "," VariableSpec } [ "," ];

VariableSpec = Identifier TypeSpec;
TypeSpec = ":" Type;
Type = Identifier | "(" [ Type ] ")";

Statement = IfStatement | WhileStatement | ReturnStatement | Assignment | Postfix | ";";
Block = { Statement };
IfStatement = "if" Expression Block [ "else" Block ] "end";
WhileStatement = "while" Expression Block "end";
ReturnStatement = "return" Expression;

Expression = LogicalOr;
LogicalOr = LogicalAnd [ "or" LogicalOr ];
LogicalAnd = LogicalNot [ "and" LogicalAnd ];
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

### Syntax Examples

**Valid Pewter Programs:**

```pewter
-- Basic arithmetic
func main()
    x : int = 42
    y : int = 3.14
    z : int = x + y
    return z
end
```

```pewter
-- Boolean operations
func main()
    flag : bool = true;
    result : bool = flag and (x > 10);
    return result
end
```

```pewter
-- Control flow
func main() : () {
    if x > 0 {
        print("positive");
    } else {
        print("negative");
    }
}
```

```pewter
-- Functions with parameters
func add(x : int, y : int) : int {
    return x + y;
}

func main() : () {
    result : int = add(10, 20);
}
```

```pewter
-- While loops
func main() : () {
    x : int = 10;
    sum : int = 0;
    while x > 0 {
        sum = sum + x;
        x = x - 1;
    }
    return sum;
}
```

```pewter
-- Nested control flow
func main() : () {
    total : int = 0;
    for i : int = 1; i <= 10; i = i + 1 {
        if i % 2 == 0 {
            even_sum : int = even_sum + i;
        } else {
            odd_sum : int = odd_sum + i;
        }
    }
    return total;
}
```

**Invalid Pewter Programs:**

```pewter
-- ERROR: Statements outside of functions
x : int = 42;
y : int = 10;
z : int = x + y;
```

```pewter
-- ERROR: Expressions outside of functions
result : int = (x + y) * 2 ^ 3;
value : bool = not (a == b);
```

```pewter
-- ERROR: Variable declaration outside of functions
func main() : () {
    // This is valid inside functions
    x : int = 42;
}

// This is invalid - outside of any function
z : int = 10;
```

### Operator Precedence

1. **Highest**: Power (`^`), Unary (`-`), Multiplication (`*`, `/`, `mod`), Addition (`+`, `-`)
2. **Comparison**: Equality (`==`, `<>`), Relational (`<`, `<=`, `>`, `>=`)
3. **Logical**: Logical AND (`and`), Logical OR (`or`)
4. **Lowest**: Assignment (`=`)

### Whitespace and Newline Rules

Semicolons are not required to terminate statements.
To keep the grammar unambiguous without explicit semicolons, newlines are not permitted in
the following places:

- Between a unary operator and its operand
- Before the left parenthesis of a function call

### Lexical Details

- **Comments**: Not specified in grammar, but typically `//` for line comments
- **Strings**: Not part of the current specification
- **Whitespace**: Spaces, tabs, and newlines separate tokens
- **Identifiers**: Can start with `$` for special variables
- **Numbers**: Support decimal, hex, octal, and binary literals with scientific notation

## Type System

### Types

- **`bool`** - the boolean type (`true` or `false`)
- **`int`** - the platform dependently sized integer (at least 32 bits)
- **`()`** - the unit type (used for functions that return nothing)

### Type Rules

- **All expressions have a static type**: Every expression in Pewter must have a well-defined type known at compile time
- **Literals have their obvious types**:
  - `true`/`false` → `bool`
  - Numbers → `int` (including all literal formats: decimal, hex, octal, binary)
  - `()` → `()` (unit type)
- **Variable scoping**: Variables assigned to are considered local to the function (lexical scoping)
- **Type checking enforces consistency in binary operations**: Both operands of a binary operation must have compatible types
- **Comparison operators return `bool`**: All comparison operations (`==`, `<>`, `<`, `<=`, `>`, `>=`) return the `bool` type
- **Arithmetic operators return their operand types**: Operations (`+`, `-`, `*`, `/`, `mod`) return the type of their operands (typically `int`)
- Functions that return the unit type do not need to a return type annotation written.

### Type Checking Examples

**Valid Type Usage:**

```pewter
func main() : () {
    x : int = 42;           // int literal assigned to int variable
    flag : bool = true;      // bool literal assigned to bool variable
    result : bool = x > 10;  // comparison returns bool
}
```

**Type Errors (should be caught by type checker):**

```pewter
func main() : () {
    x : int = true;          // ERROR: bool cannot be assigned to int
    result : int = x and y;  // ERROR: logical operations return bool, not int
}
```

**Scope Errors (should be caught by type checker):**

```pewter
func main() : () {
    x : int = 42;
    // ERROR: z is not defined in this scope
    result : int = x + z;
}
```

### Type Inference

- **Explicit typing required**: All variables must have explicit type annotations
- **No type inference**: The language does not infer types from assignments
- **Type consistency**: Once a variable is declared with a type, all assignments must match that type

### Type System Limitations

- **No polymorphism**: No generics or type parameters
- **No subtyping**: No type hierarchy beyond the three basic types
- **No function types**: Functions cannot be passed as values or stored in variables
- **No struct/union types**: Only primitive types are supported

### Type Checking Strategy

1. **Name Resolution**: Resolve all identifiers to their declared types
2. **Literal Typing**: Assign types to all literal values
3. **Expression Typing**: Compute types of all expressions recursively
4. **Assignment Validation**: Ensure all assignments are type-safe
5. **Control Flow Typing**: Verify type consistency across branches and loops

## Intermediate Representation

The compiler will generate an intermediate representation (IR) directly from the source code, which is then converted to LLVM IR. This IR serves as a platform-independent representation that makes code generation and optimization easier.

### IR Instruction Format

```rust
enum IRInstruction {
    // Literals
    LoadConst(ConstRef),          // Load constant value from constants array

    // Variables
    LoadVar(VarRef),              // Load variable value from stack
    StoreVar(VarRef),             // Store value into variable

    // Operations
    Add,                         // Integer addition
    Sub,                         // Integer subtraction
    Mul,                         // Integer multiplication
    Div,                         // Integer division
    Mod,                         // Integer modulus
    Eq,                          // Equality comparison
    Neq,                         // Inequality comparison
    Lt,                          // Less than
    Leq,                         // Less than or equal
    Gt,                          // Greater than
    Geq,                         // Greater than or equal
    And,                         // Logical AND
    Or,                          // Logical OR
    Not,                         // Logical NOT
    Neg,                         // Negation (unary minus)

    // Control flow
    Jump(BlockId),                // Unconditional jump to block
    Branch(BlockId, BlockId),     // Conditional branch (true/false)
    Return,                       // Return from function

    // Function calls
    Call(FunctionId),             // Call function
}
```

### IR Data Structure

```rust
struct Code {
    instructions: Vec<IRInstruction>,  // Sequence of IR instructions
    constants: Vec<i32>,              // Constant values used by LoadConst
    blocks: Vec<Block>,               // Control flow basic blocks
}

struct Block {
    id: BlockId,
    instructions: Vec<IRInstruction>,
}

type BlockId = usize;
type FunctionId = usize;
type ConstRef = usize;  // Index into constants array
type VarRef = usize;    // Index into variables array
```

### IR Construction Examples

**Example 1: Simple Arithmetic**

```pewter
func main() : () {
    x : int = 42;
    y : int = 10;
    z : int = x + y;
    return z;
}
```

**Generated IR:**

```rust
Code {
    instructions: [
        LoadConst(0),    // Load 42
        StoreVar(0),     // Store in x
        LoadConst(1),    // Load 10
        StoreVar(1),     // Store in y
        LoadVar(0),      // Load x
        LoadVar(1),      // Load y
        Add,            // x + y
        StoreVar(2),     // Store in z
        Return,          // Return z
    ],
    constants: [42, 10],
    blocks: [...],
}
```

**Example 2: Control Flow**

```pewter
func main() : () {
    x : int = 10;
    if x > 0 {
        y : int = x * 2;
    } else {
        y : int = x / 2;
    }
    return y;
}
```

**Generated IR:**

```rust
Code {
    instructions: [
        LoadConst(0),    // Load 10
        StoreVar(0),     // Store in x
        LoadVar(0),      // Load x
        LoadConst(1),    // Load 0
        Gt,             // x > 0
        Branch(1, 2),    // Branch to block 1 (true) or 2 (false)
    ],
    blocks: [
        Block { id: 1, instructions: [
            LoadVar(0),    // Load x
            LoadConst(2),  // Load 2
            Mul,           // x * 2
            StoreVar(1),   // Store in y
            Jump(3),       // Jump to block 3 (exit)
        ]},
        Block { id: 2, instructions: [
            LoadVar(0),    // Load x
            LoadConst(3),  // Load 2
            Div,           // x / 2
            StoreVar(1),   // Store in y
            Jump(3),       // Jump to block 3 (exit)
        ]},
        Block { id: 3, instructions: [
            LoadVar(1),    // Load y
            Return,        // Return y
        ]},
    ],
    constants: [10, 0, 2, 3],
}
```

### Value Reference System

- **`ConstRef`**: Index into the constants array (`usize`)
- **`VarRef`**: Index into the variable stack (`usize`)
- **`BlockId`**: Identifier for basic blocks (`usize`)
- **`FunctionId`**: Identifier for functions (`usize`)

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

### IR Optimization Details

**Constant Folding**: Evaluate expressions containing only constants at compile time:

```pewter
func main() : () {
    x : int = 10;
    y : int = 5;
    z : int = x + y;  // Becomes: z : int = 15;
    return z;
}
```

**Dead Code Elimination**: Remove instructions that are never reached:

```pewter
func main() : () {
    x : int = 42;
    return x;
    // Any code after return is dead and can be eliminated
}
```

## Compiler Architecture

### Phases

1. **Lexical Analysis**: Tokenize source code using logos
2. **Parsing**: Emit IR directly using recursive descent
3. **Type Checking on IR**: Type checking and name resolution on IR instructions
4. **IR Optimization**: Dead code elimination and constant folding on IR
5. **LLVM Integration**: Convert IR to LLVM IR
6. **LLVM Module Creation**: Create and optimize LLVM module

### Phase 1: Lexical Analysis

**Implementation Details:**

- **Lexer**: Uses `logos` crate for efficient token generation
- **Token Types**: Comprehensive set including:
  - Literals: integers (decimal, hex, octal, binary), booleans
  - Operators: arithmetic (`+`, `-`, `*`, `/`, `mod`), comparison (`==`, `<>`, `<`, `<=`, `>`, `>=`), logical (`and`, `or`, `not`)
  - Keywords: `func`, `if`, `else`, `while`, `return`
  - Identifiers: `$`-prefixed special variables allowed
  - Punctuation: `(`, `)`, `{`, `}`, `,`, `:`, `=`
- **Error Handling**: Lexer errors for invalid tokens and malformed literals
- **Position Tracking**: Source position information for error reporting

### Phase 2: Parsing (Recursive Descent)

**Implementation Details:**

- **Parser Structure**: Hand-written recursive descent parser
- **Error Recovery**: Limited error recovery for graceful failure
- **AST/IR Emission**: Parser directly emits IR instructions during traversal
- **Symbol Table**: Maintain variable and function declarations during parsing
- **Scope Management**: Track lexical scopes for variable resolution
- **Type Validation**: Basic type checking during parsing

**Parser Methods:**

- `parse_module()`: Parse entire module
- `parse_declaration()`: Parse variable assignments or function definitions
- `parse_statement()`: Parse individual statements
- `parse_expression()`: Parse expressions with precedence handling
- `parse_atom()`: Parse atomic expressions (literals, identifiers, parenthesized expressions)

### Phase 3: Type Checking on IR

**Implementation Details:**

- **Type Environment**: Maintain type information for all variables and functions
- **Type Inference**: Infer types of expressions based on literals and operations
- **Type Validation**: Validate all assignments and operations are type-safe
- **Error Reporting**: Generate clear error messages for type mismatches
- **Symbol Resolution**: Resolve all identifiers to their declared types

**Type Checking Rules:**

- Binary operations require compatible operand types
- Comparison operations always return `bool`
- Arithmetic operations preserve operand types
- Function calls must match parameter types

### Phase 4: IR Optimization

**Implementation Details:**

- **Dead Code Elimination**: Remove unreachable instructions after `return`
- **Constant Folding**: Evaluate constant expressions at compile time
- **Strength Reduction**: Replace expensive operations with cheaper ones where possible
- **Common Subexpression Elimination**: Identify and eliminate redundant computations
- **Instruction Combining**: Combine related instructions into more efficient forms

**Optimization Pipeline:**

1. **Dead Code Elimination**: Remove unreachable code
2. **Constant Folding**: Evaluate constant expressions
3. **Strength Reduction**: Optimize operations
4. **CSE**: Eliminate redundant computations
5. **Instruction Combining**: Merge related instructions

### Phase 5: LLVM Integration

**Implementation Details:**

- **LLVM Context**: Create LLVM context and module
- **Value Mapping**: Map IR values to LLVM values
- **Basic Block Mapping**: Map IR blocks to LLVM basic blocks
- **Function Mapping**: Map IR functions to LLVM functions
- **Type Mapping**: Map IR types to LLVM types
- **Memory Management**: Handle stack allocation and variable storage

**LLVM Backend Details:**

- **Basic Blocks**: Each IR instruction creates appropriate LLVM blocks
  - `Jump` → `br` (unconditional branch)
  - `Branch` → `br` (conditional branch)
  - `Return` → `ret` (return instruction)

- **Values**: LLVM values represent IR values
  - Constants → `llvm::Constant`
  - Variables → `llvm::LoadInst`/`llvm::StoreInst`
  - Operations → `llvm::BinaryOperator` or `llvm::CmpInst`

- **Control Flow**: `if` → `br`/`switch`, `while` → `br` loop
  - `if` statements generate conditional branches
  - `while` loops generate back-edges and loop headers

- **Memory**: Stack allocation for IR variables
  - Variables allocated on function stack
  - Proper lifetime management

- **Functions**: LLVM function definitions with proper signatures
  - Function parameters mapped to LLVM function arguments
  - Return types properly declared

### Phase 6: LLVM Module Creation

**Implementation Details:**

- **Module Creation**: Create LLVM module with proper metadata
- **Function Definitions**: Add all functions to module
- **Global Variables**: Handle global variables if needed
- **Optimization Passes**: Apply LLVM optimization passes
- **Output Generation**: Generate LLVM IR assembly or object files
- **Debug Information**: Optionally generate debug information

### Error Handling Strategy

- **Lexical Errors**: Report invalid tokens with position information
- **Syntax Errors**: Report parsing errors with context
- **Type Errors**: Report type mismatches with helpful messages
- **Semantic Errors**: Report undefined variables or functions
- **LLVM Errors**: Report code generation failures

### Performance Considerations

- **IR Size**: Keep IR compact for easier optimization
- **Optimization Order**: Apply optimizations in logical order
- **Memory Usage**: Efficient memory management for large programs
- **Compilation Speed**: Balance optimization level with compilation time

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

### Detailed Test Cases

#### 1. Basic Operations

**Arithmetic Operations:**

```rust
#[test]
fn test_arithmetic() {
    let source = """
        func main() : () {
            x : int = 10;
            y : int = 5;
            z : int = x + y;
            result : int = z - y;
            product : int = x * y;
            quotient : int = x / y;
            remainder : int = x mod y;
            return result;
        }
    """;
    // Test compilation and execution
}
```

**Comparison Operations:**

```rust
#[test]
fn test_comparisons() {
    let source = """
        func main() : () {
            x : int = 10;
            y : int = 20;
            eq : bool = x == y;
            neq : bool = x <> y;
            lt : bool = x < y;
            leq : bool = x <= y;
            gt : bool = x > y;
            geq : bool = x >= y;
            return eq;
        }
    """;
    // Test compilation and execution
}
```

**Logical Operations:**

```rust
#[test]
fn test_logical() {
    let source = """
        func main() : () {
            a : bool = true;
            b : bool = false;
            and_result : bool = a and b;
            or_result : bool = a or b;
            not_result : bool = not a;
            return and_result;
        }
    """;
    // Test compilation and execution
}
```

#### 2. Control Flow

**If Statements:**

```rust
#[test]
fn test_if_statement() {
    let source = """
        func main() : () {
            x : int = 5;
            if x > 0 {
                result : int = x * 2;
            } else {
                result : int = x / 2;
            }
            return result;
        }
    """;
    // Test compilation and execution
}
```

**While Loops:**

```rust
#[test]
fn test_while_loop() {
    let source = """
        func main() : () {
            x : int = 10;
            sum : int = 0;
            while x > 0 {
                sum = sum + x;
                x = x - 1;
            }
            return sum;
        }
    """;
    // Test compilation and execution
}
```

**Nested Control Flow:**

```rust
#[test]
fn test_nested_control_flow() {
    let source = """
        func main() : () {
            total : int = 0;
            for i : int = 1; i <= 10; i = i + 1 {
                if i % 2 == 0 {
                    even_sum : int = even_sum + i;
                } else {
                    odd_sum : int = odd_sum + i;
                }
            }
            return total;
        }
    """;
    // Test compilation and execution
}
```

#### 3. Variables

**Variable Declaration and Assignment:**

```rust
#[test]
fn test_variable_declaration() {
    let source = """
        func main() : () {
            x : int = 42;
            y : bool = true;
            z : () = ();
            return ();
        }
    """;
    // Test compilation and execution
}
```

**Variable Reassignment:**

```rust
#[test]
fn test_variable_reassignment() {
    let source = """
        func main() : () {
            x : int = 10;
            x = x + 5;
            x = x * 2;
            return x;
        }
    """;
    // Test compilation and execution
}
```

**Variable Scoping:**

```rust
#[test]
fn test_variable_scoping() {
    let source = """
        func main() : () {
            outer : int = 10;
            {
                inner : int = 5;
                result : int = outer + inner;
            }
            // inner is not accessible here
            return outer;
        }
    """;
    // Test compilation and execution
}
```

#### 4. Functions

**Function Definition:**

```rust
#[test]
fn test_function_definition() {
    let source = """
        func add(x : int, y : int) : int {
            return x + y;
        }

        func main() : () {
            result : int = add(10, 20);
            return result;
        }
    """;
    // Test compilation and execution
}
```

**Function with Local Variables:**

```rust
#[test]
fn test_function_with_locals() {
    let source = """
        func factorial(n : int) : int {
            result : int = 1;
            i : int = 1;
            while i <= n {
                result = result * i;
                i = i + 1;
            }
            return result;
        }

        func main() : () {
            fact : int = factorial(5);
            return fact;
        }
    """;
    // Test compilation and execution
}
```

**Recursive Functions:**

```rust
#[test]
fn test_recursive_function() {
    let source = """
        func fib(n : int) : int {
            if n <= 1 {
                return n;
            } else {
                return fib(n - 1) + fib(n - 2);
            }
        }

        func main() : () {
            result : int = fib(5);
            return result;
        }
    """;
    // Test compilation and execution
}
```

#### 5. Edge Cases

**Empty Blocks:**

```rust
#[test]
fn test_empty_blocks() {
    let source = """
        func main() : () {
            if true {
                // empty block
            }
            while false {
                // empty block
            }
            return ();
        }
    """;
    // Test compilation and execution
}
```

**Complex Expressions:**

```rust
#[test]
fn test_complex_expressions() {
    let source = """
        func main() : () {
            x : int = 10;
            y : int = 5;
            z : int = (x + y) * 2 ^ 3;
            result : bool = not (x == y and y < x);
            return ();
        }
    """;
    // Test compilation and execution
}
```

**Literal Types:**

```rust
#[test]
fn test_literal_types() {
    let source = """
        func main() : () {
            a : int = 42;
            b : int = 0x2A;
            c : int = 0o52;
            d : int = 0b00101010;
            e : bool = true;
            f : () = ();
            return ();
        }
    """;
    // Test compilation and execution
}
```

**Special Identifiers:**

```rust
#[test]
fn test_special_identifiers() {
    let source = """
        func main() : () {
            $input : int = 10;
            $output : int;
            $temp : bool = true;
            return ();
        }
    """;
    // Test compilation and execution
}
```

### Test Framework Implementation

**Unit Tests:**

- Use `#[test]` attribute for individual test cases
- Test lexer tokenization
- Test parser IR generation
- Test type checking
- Test IR optimizations

**Integration Tests:**

- Test end-to-end compilation
- Test LLVM IR generation
- Test code execution (if interpreter is available)
- Test error cases and error messages

**Test Data:**

- Store test programs in `tests/data/` directory
- Use structured test data (JSON, TOML) for complex test cases
- Include expected IR output for validation

**Test Utilities:**

- Helper functions for compiling and executing Pewter code
- Assertions for IR structure and content
- Comparison of generated LLVM IR
- Performance benchmarks for optimization tests

### Testing Quirks

- **Lexer Tests**: Unit tests in `src/lex.rs` (not in examples)
- **Lexer Example**: `src/main.rs` reads from stdin and tokenizes each line
- **Testing Strategy**: Defined in SPEC.md: basic operations, control flow, variables, functions, edge cases
  - All test cases must be wrapped in `func main() : () { ... }` blocks
  - Invalid programs (statements/expressions outside functions) should be tested as error cases
- **Phase 2+**: According to SPEC.md, implement parser that emits IR directly from source

## Dependencies

- Rust compiler (stable)
- LLVM bindings (likely `inkwell` or similar)
- Logos for lexing (already exists)
- Parser generator (maybe `pest` or hand-written recursive descent)

### Rust Compiler

**Version Requirements:**

- **Minimum**: Rust 1.70 (latest stable as of 2026)
- **Recommended**: Rust 1.75 or later for better error messages and tooling
- **Toolchain**: Use `rustup` for version management

**Installation:**

```bash
# Install rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# Or on Windows:
wsl curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# Or on macOS with Homebrew:
brew install rust
```

**Verification:**

```bash
rustc --version
rustup --version
```

### LLVM Bindings

**Recommended Library**: `inkwell`

**Version Requirements:**

- **Minimum**: `inkwell = "0.23.0"
- **Recommended**: `inkwell = "0.24.0"` (latest as of 2026)

**Features Required:**

- Core LLVM IR construction
- Basic block manipulation
- Instruction creation
- Type system support
- Optimization passes

**Cargo.toml Configuration:**

```toml
[dependencies]
inkwell = { version = "0.24.0", features = ["llvm-core"] }
```

**Alternative**: `llvm-sys` with bindings

### Logos for Lexing

**Version Requirements:**

- **Minimum**: `logos = "0.14.0"
- **Recommended**: `logos = "0.15.0"` (latest as of 2026)

**Already Implemented:**

- Lexer is already implemented in `src/lex.rs`
- Token types are fully defined
- Error handling is implemented

**Cargo.toml Configuration:**

```toml
[dependencies]
logos = "0.15.0"
```

### Parser Generator Options

**Option 1: Hand-written Recursive Descent**

**Pros:**

- Full control over parsing
- Easier debugging
- No additional dependencies
- Better error messages

**Cons:**

- More code to write
- Manual implementation of precedence handling
- Need to implement error recovery

**Recommended for Proof of Concept:**

```rust
// Parser implementation in src/parser.rs
pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}
```

**Option 2: `pest` Parser Generator**

**Pros:**

- Automatic parser generation
- Built-in error recovery
- Easy grammar definition
- Good error messages

**Cons:**

- Additional dependency
- Need to learn pest DSL
- Generated code can be verbose

**Cargo.toml Configuration:**

```toml
[dependencies]
pest = "2.7.0"
pest_derive = "2.7.0"
```

**Option 3: `chumsky` Parser Generator**

**Pros:**

- Functional style
- Good error messages
- Easy to compose parsers
- Type-safe

**Cons:**

- Additional dependency
- Smaller ecosystem than pest

**Cargo.toml Configuration:**

```toml
[dependencies]
chumsky = "0.21.0"
```

### Development Tools

**Required Tools:**

- `rustfmt`: Code formatting
- `clippy`: Linting
- `miri`: For some tests (if needed)
- `cargo-watch`: For development

**Installation:**

```bash
# Install rustfmt and clippy
cargo install rustfmt clippy
# Or use rustup
cargo component add rustfmt clippy
```

**Configuration:**

```toml
[workspace.metadata.dev]
rustfmt = { version = "1.7.0", features = ["nightly"] }
clippy = { version = "0.1.85", features = ["nightly"] }
```

### Build Configuration

**Cargo.toml Structure:**

```toml
[package]
name = "pewter"
version = "0.1.0"
edition = "2021"

[lib]
name = "pewter"
path = "src/lib.rs"

[[bin]]
name = "pewter"
path = "src/main.rs"

[dependencies]
inkwell = { version = "0.24.0", features = ["llvm-core"] }
logos = "0.15.0"
# Choose one parser option:
# pest = "2.7.0"
# pest_derive = "2.7.0"
# chumsky = "0.21.0"

[dev-dependencies]
assert_cmd = "2.0.0"
diff = "0.1.12"
```

### Environment Setup

**Development Environment:**

```bash
# Create development workspace
cargo new --bin pewter-compiler
# Or use existing workspace
cd /Users/adamcowdy/Projects/pewter

# Install all dependencies
cargo install cargo-watch
cargo install cargo-edit

# Set up git hooks (optional)
git init
git add .
git commit -m "Initial commit with lexer implementation"
```

**Testing Environment:**

```bash
# Run all tests
cargo test

# Run specific test suites
cargo test lexer
cargo test parser
cargo test integration

# Run tests with verbose output
cargo test -- --nocapture

# Run tests with specific filter
cargo test test_arithmetic
```

### Dependency Management

**Version Pinning:**

- Pin all dependency versions in `Cargo.toml`
- Use `=` for exact versions in development
- Use `^` for compatible versions in release

**Updating Dependencies:**

```bash
# Update dependencies
cargo update

# Check for outdated dependencies
cargo outdated

# Update specific dependency
cargo update -p inkwell
```

**License Considerations:**

- `inkwell`: Apache 2.0
- `logos`: MIT
- `pest`: MIT
- All dependencies are permissive licenses

### Build Targets

**Target Platforms:**

- **x86_64-unknown-linux-gnu**: Linux
- **x86_64-apple-darwin**: macOS
- **x86_64-pc-windows-msvc**: Windows

**Cross-compilation:**

```bash
# Install cross-compilation targets
cargo install cargo-xwin  # Windows
cargo install gcc-arm-none-eabi  # ARM
```

**Output Formats:**

- LLVM IR assembly (`.ll` files)
- Object files (`.o` files)
- Executable binaries (`.exe` on Windows)
- Static libraries (`.a` files)

## Output

The compiler will produce:

- LLVM IR assembly files
- Object files
- Optionally: executable binaries

### Output Formats

#### 1. LLVM IR Assembly Files

**File Format:** `.ll` (LLVM Assembly)

**Content:**

- Function definitions
- Global variables
- Metadata
- Debug information (if enabled)

**Example:**

```llvm
define i32 @main() {
entry:
    %0 = add i32 42, 10
    ret i32 %0
}
```

**File Generation:**

```rust
fn write_llvm_ir(module: &Module, path: &str) -> Result<(), LLVMError> {
    let ir = module.to_string();
    std::fs::write(path, ir)?;
    Ok(())
}
```

#### 2. Object Files

**File Format:** `.o` (ELF on Unix, COFF on Windows)

**Content:**

- Compiled machine code
- Symbol table
- Relocation information
- Debug symbols

**File Generation:**

```rust
fn write_object_file(module: &Module, path: &str) -> Result<(), LLVMError> {
    let object = module.write_to_memory_buffer()?;
    std::fs::write(path, object.as_slice())?;
    Ok(())
}
```

#### 3. Executable Binaries

**File Format:** Platform-specific (ELF, Mach-O, PE)

**Content:**

- Entry point
- Program headers
- Section headers
- Dynamic linking information (if needed)

**File Generation:**

```rust
fn write_executable(module: &Module, path: &str) -> Result<(), LLVMError> {
    let executable = module.write_to_memory_buffer()?;
    std::fs::write(path, executable.as_slice())?;
    Ok(())
}
```

### Output File Structure

**Default Output Directory:**

```
output/
├── ir/
│   ├── main.ll
│   ├── helper.ll
│   └── ...
├── obj/
│   ├── main.o
│   ├── helper.o
│   └── ...
├── bin/
│   ├── pewter
│   └── ...
└── logs/
    ├── compilation.log
    ├── optimization.log
    └── ...
```

**File Naming Convention:**

- LLVM IR: `{module_name}.ll`
- Object files: `{module_name}.o`
- Executables: `{module_name}` (platform-specific extension)

### Output Options

**Command Line Options:**

```bash
pewter-compiler [OPTIONS] <INPUT> [OUTPUT]

Options:
  -h, --help              Print help information
  -V, --version           Print version information
  -O, --optimize          Enable optimizations
  -g, --debug             Generate debug information
  -f, --format <FORMAT>   Output format: ll, obj, bin
  -o, --output <PATH>     Output directory
  -v, --verbose           Verbose output
```

**Output Format Options:**

1. **LLVM IR (`--format ll`)**
   - Generates LLVM IR assembly files
   - Useful for debugging and inspection
   - No further compilation

2. **Object Files (`--format obj`)**
   - Generates object files
   - Can be linked with other object files
   - Requires linking step for executables

3. **Executables (`--format bin`)**
   - Generates standalone executables
   - Includes linking and finalization
   - Ready to run

### Output Processing

#### Post-Processing Steps

1. **IR Validation**
   - Check for well-formed IR
   - Validate instruction semantics
   - Ensure type consistency

2. **Optimization**
   - Apply LLVM optimization passes
   - Constant folding
   - Dead code elimination
   - Inlining

3. **Linking**
   - Link object files
   - Resolve external symbols
   - Create executable

4. **Verification**
   - Check for errors in generated code
   - Validate output format
   - Ensure correctness

#### Output Verification

**LLVM IR Verification:**

```rust
fn verify_ir(module: &Module) -> Result<(), LLVMError> {
    module.verify()?;
    Ok(())
}
```

**Object File Verification:**

```rust
fn verify_object_file(path: &str) -> Result<(), ObjectError> {
    let file = std::fs::File::open(path)?;
    let mut reader = std::io::BufReader::new(file);
    // Check ELF header, section table, etc.
    Ok(())
}
```

**Executable Verification:**

```rust
fn verify_executable(path: &str) -> Result<(), ExecutableError> {
    let metadata = std::fs::metadata(path)?;
    // Check file size, permissions, etc.
    Ok(())
}
```

### Output Error Handling

**Error Types:**

- `OutputError`: General output errors
- `IRWriteError`: LLVM IR writing errors
- `ObjectWriteError`: Object file writing errors
- `ExecutableWriteError`: Executable writing errors

**Error Recovery:**

```rust
fn handle_output_error(error: OutputError) -> String {
    match error {
        OutputError::IRWriteError(e) => format!("Failed to write IR: {}", e),
        OutputError::ObjectWriteError(e) => format!("Failed to write object file: {}", e),
        OutputError::ExecutableWriteError(e) => format!("Failed to write executable: {}", e),
        _ => format!("Unknown output error: {}", error),
    }
}
```

### Output Configuration

**Configuration Options:**

```toml
[output]
# Output directory
path = "output"

# Output format
format = "bin"  # ll, obj, or bin

# Enable optimizations
optimize = true

# Generate debug information
debug = false

# Verification level
verify = true

# Compression (for large outputs)
compress = false
```

**Runtime Configuration:**

```rust
struct OutputConfig {
    path: String,
    format: OutputFormat,
    optimize: bool,
    debug: bool,
    verify: bool,
    compress: bool,
}

enum OutputFormat {
    LLVMIR,
    ObjectFile,
    Executable,
}
```

### Output Examples

**Example 1: Simple Program**

```pewter
func main() : () {
    x : int = 42;
    y : int = 10;
    z : int = x + y;
    return z;
}
```

**Generated Outputs:**

1. **LLVM IR (`main.ll`):**

```llvm
define i32 @main() {
entry:
    %0 = add i32 42, 10
    ret i32 %0
}
```

2. **Object File (`main.o`):**

```bash
$ file main.o
main.o: ELF 64-bit LSB executable, x86-64, version 1 (SYSV), statically linked, not stripped
```

3. **Executable (`pewter`):**

```bash
$ ./pewter
52
```

**Example 2: Control Flow Program**

```pewter
func main() : () {
    x : int = 10;
    if x > 0 {
        y : int = x * 2;
    } else {
        y : int = x / 2;
    }
    return y;
}
```

**Generated Outputs:**

1. **LLVM IR (`main.ll`):**

```llvm
define i32 @main() {
entry:
    %0 = add i32 0, 10
    %1 = icmp sgt i32 %0, 0
    br i1 %1, label %if_true, label %if_false

if_true:
    %2 = mul i32 %0, 2
    br label %if_end

if_false:
    %3 = sdiv i32 %0, 2
    br label %if_end

if_end:
    %4 = phi i32 [ %2, %if_true ], [ %3, %if_false ]
    ret i32 %4
}
```

### Output Validation

**Validation Rules:**

- LLVM IR must be syntactically correct
- Object files must be valid ELF/PE files
- Executables must be valid binaries
- All outputs must be consistent with input source

**Validation Tools:**

- `llvm-dis`: Disassemble LLVM IR
- `file`: Check file type
- `objdump`: Disassemble object files
- `readelf`: Inspect ELF files
- `strings`: Extract strings from binaries

**Automated Testing:**

```rust
#[test]
fn test_output_generation() {
    let source = "...";
    let output = compile_and_run(source);

    // Verify outputs exist
    assert!(Path::new("output/ir/main.ll").exists());
    assert!(Path::new("output/obj/main.o").exists());
    assert!(Path::new("output/bin/pewter").exists());

    // Verify output content
    let ir = read_file("output/ir/main.ll");
    assert!(ir.contains("define i32 @main"));

    let executable = read_file("output/bin/pewter");
    assert!(executable.len() > 0);
}
```

### Output Performance Considerations

**Large File Handling:**

- Stream output for large IR files
- Buffer object files for efficient writing
- Compress executables if space is limited

**Memory Management:**

- Use memory-mapped files for large outputs
- Implement streaming for continuous output
- Clean up temporary files after processing

**Output Caching:**

- Cache compiled outputs for incremental builds
- Invalidate cache when source changes
- Use content hashing for cache keys

This specification provides a complete roadmap for implementing the Pewter compiler. The existing lexer provides a strong foundation, and the language's simplicity makes it ideal for a proof of concept.
