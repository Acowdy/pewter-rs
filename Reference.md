# Pewter Language Reference

## Language

## Standard Library

## Compiler

## Appendix A: Language Grammar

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
ExpressionList = Expression { "," Expression } [ "," ];
Atom = IntegerLiteral | BooleanLiteral | Identifier | "(" [ Expression ] ")";
```

Lexical elements:

```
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
