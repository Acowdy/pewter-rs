# Pewter Reference Manual

## Introduction

Pewter is a general-purpose programming language with a highly readable syntax for writing programs that run
efficiently on real hardware.

Pewter has a strong, static type system and compiles to machine code. It is suitable for systems programming,
applications programming and scientific computing. Furthermore, its lack of overbearing abstractions
and its clear syntax---designed to read like 'executable pseudocode'---make it fantastic as a teaching language
for introducing fundamental programming concepts.

In future, Pewter will have a region-based memory management system with lifetime analysis to ensure
memory safety without a garbage collector or ownership system. The implementation will also experiment
with region inference to attempt to alleviate the tedium of writing explicit lifetime annotations.

## Language

### Functions

A function is declared with the `func` keyword, followed by its name, parameter list, an optional return type annotation, a block of statements, and the `end` keyword.

```
func name(parameters) [ : return_type ]
    statements
end
```

The return type may be omitted only when the function returns the unit type `()`.

Parameter declarations consist of a name and a type annotation. The type annotation is mandatory for parameters.

```
func greet(name : i32)
    return ()
end
```

### Primitive Types

The following primitive types are supported:

| Type   | Description           | LLVM Representation |
| ------ | --------------------- | ------------------- |
| `i32`  | 32-bit signed integer | `i32`               |
| `bool` | Boolean               | `i1`                |
| `()`   | Unit (the empty type) | `void`              |

The unit type `()` may be used as a return type (by omitting the type annotation), but it is not supported as a parameter type.

### Literal Values

#### Integer Literals

Integer literals are of type `i32`. They may be written in decimal, hexadecimal, octal, or binary:

| Form        | Prefix       | Example   |
| ----------- | ------------ | --------- |
| Decimal     | (none)       | `42`, `0` |
| Hexadecimal | `0x` or `0X` | `0xFF`    |
| Octal       | `0o` or `0O` | `0o77`    |
| Binary      | `0b` or `0B` | `0b1010`  |

#### Boolean Literals

Boolean literals are `true` and `false`, both of type `bool`.

#### Unit Literal

The unit literal is written as `()` and represents the single value of the unit type.

### Statements

#### Return Statement

The `return` statement evaluates an expression and returns its value from the current function. The returned value must match the function's declared return type; otherwise a compile-time type mismatch error is raised.

```
return expression
```

In a function with unit return type, `return ()` is equivalent to a bare `return` (not yet implemented), and a function body with no explicit return statement implicitly returns `()` at the end.

#### Empty Statement

A semicolon `;` is an empty statement that does nothing. It may appear anywhere a statement is expected and may be used as a statement separator.

```
func main()
    ;
    return ()
    ;
end
```

## Standard Library

## Compiler

## Appendix A: Language Grammar

```
Module = { FunctionDefinition };
FunctionDefinition = "func" Identifier "(" ParameterList ")" [ TypeSpec ] Block "end";
ParameterList = VariableSpec { "," VariableSpec } [ "," ];

VariableSpec = Identifier [ TypeSpec ];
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
Power = Postfix [ "**" Unary ];
Postfix = Atom { "(" ExpressionList ")" };
ExpressionList = Expression { "," Expression } [ "," ];
Atom = DecimalLiteral | HexLiteral | OctalLiteral
     | BinaryLiteral | BooleanLiteral | Identifier | "(" [ Expression ] ")";
```

TODO: add real number literals to Atom.

### Lexical elements

```
DecimalLiteral = "0" | "1" ... "9" { Digit };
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

TODO: add real number literals:

```
RealLiteral = DecimalLiteral "." Digit { Digit }
            | DecimalLiteral ("e" | "E") [ "-" ] Digit { Digit }
            | DecimalLiteral "." Digit { Digit } ("e" | "E") [ "-" ] Digit { Digit };
```
