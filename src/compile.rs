use crate::token::Token::Identifier;
use crate::token::{Token, tokenize};
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::types::{BasicType, BasicTypeEnum};
use inkwell::values::{BasicValue, BasicValueEnum, FunctionValue};
use logos::Lexer;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum CompileError {
    UnexpectedToken { expected: String, found: String },
    UnexpectedEOF,
    InvalidToken(String),
    InvalidIntegerLiteral(String),
    UnknownType(String),
    UnsupportedUnitParameter,
    MissingReturn,
    TypeMismatch,
    CodegenError(String),
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompileError::UnexpectedToken { expected, found } => {
                write!(f, "expected {}, found {}", expected, found)
            }
            CompileError::UnexpectedEOF => write!(f, "unexpected end of file"),
            CompileError::InvalidToken(text) => write!(f, "invalid token: {}", text),
            CompileError::InvalidIntegerLiteral(text) => {
                write!(f, "invalid integer literal: {}", text)
            }
            CompileError::UnknownType(name) => write!(f, "unknown type: {}", name),
            CompileError::UnsupportedUnitParameter => {
                write!(f, "unit type is not supported as a parameter type")
            }
            CompileError::MissingReturn => write!(f, "missing return statement"),
            CompileError::TypeMismatch => write!(f, "type mismatch in return statement"),
            CompileError::CodegenError(msg) => write!(f, "codegen error: {}", msg),
        }
    }
}

impl std::error::Error for CompileError {}

pub struct TokenStream<'source> {
    lexer: Lexer<'source, Token<'source>>,
    current: Option<Token<'source>>,
    newline_preceded: bool, // Used to disambiguate function calls
}

impl<'source> TokenStream<'source> {
    pub fn new(source: &'source str) -> Self {
        let lexer = tokenize(source);
        Self {
            lexer,
            current: None,
            newline_preceded: false,
        }
    }

    pub fn newline_preceded(&self) -> bool {
        self.newline_preceded
    }

    pub fn advance(&mut self) -> Result<(), CompileError> {
        self.newline_preceded = false;
        loop {
            match self.lexer.next() {
                Some(Ok(token)) => match token {
                    Token::Whitespace | Token::Comment(_) => continue,
                    Token::Newline => {
                        self.newline_preceded = true;
                        continue;
                    }
                    _ => {
                        self.current = Some(token);
                        break;
                    }
                },
                Some(Err(_)) => {
                    let text = self.lexer.slice();
                    return Err(CompileError::InvalidToken(text.to_string()));
                }
                None => {
                    self.current = None;
                    break;
                }
            }
        }
        Ok(())
    }

    pub fn peek(&mut self) -> Result<Option<Token<'source>>, CompileError> {
        if self.current.is_none() {
            self.advance()?;
        }
        Ok(self.current)
    }

    pub fn consume(&mut self) -> Result<Option<Token<'source>>, CompileError> {
        let result = self.peek()?;
        self.advance()?;
        Ok(result)
    }
}

fn unexpected<D1: fmt::Display, D2: fmt::Display>(expected: D1, found: D2) -> CompileError {
    CompileError::UnexpectedToken {
        expected: expected.to_string(),
        found: found.to_string(),
    }
}

fn expect<'s, P, D>(
    stream: &mut TokenStream<'s>,
    predicate: P,
    expected: D,
) -> Result<Option<Token<'s>>, CompileError>
where
    P: FnOnce(Token) -> bool,
    D: fmt::Display,
{
    match stream.peek()? {
        None => Err(CompileError::UnexpectedEOF),
        Some(token) => {
            if predicate(token) {
                stream.advance()?;
                Ok(Some(token))
            } else {
                Err(unexpected(expected, token))
            }
        }
    }
}

fn expect_eq<'s, 'r>(
    stream: &mut TokenStream<'s>,
    expected: Token<'r>,
) -> Result<Option<Token<'s>>, CompileError> {
    expect(stream, |t| t == expected, expected)
}

fn expect_identifier<'s>(stream: &mut TokenStream<'s>) -> Result<&'s str, CompileError> {
    match stream.peek()? {
        Some(Identifier(name)) => {
            stream.advance()?;
            Ok(name)
        }
        Some(token) => Err(unexpected("identifier", token)),
        None => Err(CompileError::UnexpectedEOF),
    }
}

enum TypeValue<'ctx> {
    Basic(BasicTypeEnum<'ctx>),
    Unit,
}

struct Codegen<'ctx> {
    context: &'ctx Context,
    module: Module<'ctx>,
    builder: Builder<'ctx>,
    current_return_type: Option<BasicTypeEnum<'ctx>>,
}

impl<'ctx> Codegen<'ctx> {
    fn new(context: &'ctx Context, module_name: &str) -> Self {
        let module = context.create_module(module_name);
        let builder = context.create_builder();
        Self {
            context,
            module,
            builder,
            current_return_type: None,
        }
    }

    fn create_function(
        &self,
        name: &str,
        params: &[(&str, BasicTypeEnum<'ctx>)],
        return_type: Option<BasicTypeEnum<'ctx>>,
    ) -> FunctionValue<'ctx> {
        let param_types: Vec<inkwell::types::BasicMetadataTypeEnum<'ctx>> =
            params.iter().map(|(_, t)| (*t).into()).collect();
        let fn_type = match return_type {
            Some(ret) => ret.fn_type(&param_types, false),
            None => self.context.void_type().fn_type(&param_types, false),
        };
        let function = self.module.add_function(name, fn_type, None);
        for (i, (name, _)) in params.iter().enumerate() {
            function.get_nth_param(i as u32).unwrap().set_name(name);
        }
        function
    }

    fn position_at_end(&self, block: inkwell::basic_block::BasicBlock<'ctx>) {
        self.builder.position_at_end(block);
    }

    fn current_block_has_terminator(&self) -> bool {
        self.builder
            .get_insert_block()
            .map_or(false, |b| b.get_terminator().is_some())
    }

    fn build_return(&self, value: Option<&dyn BasicValue<'ctx>>) -> Result<(), CompileError> {
        self.builder
            .build_return(value)
            .map_err(|_| CompileError::CodegenError("build_return failed".to_string()))?;
        Ok(())
    }
}

fn parse_module<'source>(
    stream: &mut TokenStream<'source>,
    codegen: &mut Codegen,
) -> Result<(), CompileError> {
    while stream.peek()?.is_some() {
        parse_function(stream, codegen)?;
    }
    Ok(())
}

fn parse_function<'source>(
    stream: &mut TokenStream<'source>,
    codegen: &mut Codegen,
) -> Result<(), CompileError> {
    expect_eq(stream, Token::Func)?;

    let name = expect_identifier(stream)?;

    expect_eq(stream, Token::LParen)?;
    let params = parse_parameter_list(stream, codegen)?;
    expect_eq(stream, Token::RParen)?;

    let return_type = if stream.peek()? == Some(Token::Colon) {
        Some(parse_type_spec(stream, codegen)?)
    } else {
        None
    };

    let llvm_return_type = match return_type {
        Some(TypeValue::Basic(t)) => Some(t),
        Some(TypeValue::Unit) | None => None,
    };

    codegen.current_return_type = llvm_return_type;

    let fn_value = codegen.create_function(&name, &params, llvm_return_type);
    let entry_block = codegen.context.append_basic_block(fn_value, "entry");
    codegen.position_at_end(entry_block);

    parse_block(stream, codegen)?;

    if !codegen.current_block_has_terminator() {
        if llvm_return_type.is_none() {
            codegen.build_return(None)?;
        } else {
            return Err(CompileError::MissingReturn);
        }
    }

    expect_eq(stream, Token::End)?;

    Ok(())
}

fn parse_parameter_list<'source, 'ctx>(
    stream: &mut TokenStream<'source>,
    codegen: &mut Codegen<'ctx>,
) -> Result<Vec<(&'source str, BasicTypeEnum<'ctx>)>, CompileError> {
    if stream.peek()? == Some(Token::RParen) {
        return Ok(vec![]);
    }

    let mut params = vec![];
    loop {
        let name = expect_identifier(stream)?;
        let ty = parse_type_spec(stream, codegen)?;
        match ty {
            TypeValue::Basic(t) => params.push((name, t)),
            TypeValue::Unit => return Err(CompileError::UnsupportedUnitParameter),
        }

        if stream.peek()? == Some(Token::Comma) {
            stream.advance()?;
            if stream.peek()? == Some(Token::RParen) {
                break;
            }
        } else {
            break;
        }
    }
    Ok(params)
}

fn parse_type_spec<'source, 'ctx>(
    stream: &mut TokenStream<'source>,
    codegen: &mut Codegen<'ctx>,
) -> Result<TypeValue<'ctx>, CompileError> {
    expect_eq(stream, Token::Colon)?;
    match stream.peek()? {
        Some(Token::LParen) => {
            stream.advance()?;
            expect_eq(stream, Token::RParen)?;
            Ok(TypeValue::Unit)
        }
        Some(Token::Identifier(name)) => {
            stream.advance()?;
            match name {
                "i32" => Ok(TypeValue::Basic(codegen.context.i32_type().into())),
                "bool" => Ok(TypeValue::Basic(codegen.context.bool_type().into())),
                _ => Err(CompileError::UnknownType(name.to_string())),
            }
        }
        Some(token) => Err(unexpected("type", token)),
        None => Err(CompileError::UnexpectedEOF),
    }
}

fn parse_block<'source>(
    stream: &mut TokenStream<'source>,
    codegen: &mut Codegen,
) -> Result<(), CompileError> {
    while stream.peek()? != Some(Token::End) {
        parse_statement(stream, codegen)?;
    }
    Ok(())
}

fn parse_statement<'source>(
    stream: &mut TokenStream<'source>,
    codegen: &mut Codegen,
) -> Result<(), CompileError> {
    match stream.peek()? {
        Some(Token::Return) => parse_return_statement(stream, codegen),
        Some(Token::Semi) => {
            stream.advance()?;
            Ok(())
        }
        Some(token) => Err(unexpected("statement", token)),
        None => Err(CompileError::UnexpectedEOF),
    }
}

fn parse_return_statement<'source>(
    stream: &mut TokenStream<'source>,
    codegen: &mut Codegen,
) -> Result<(), CompileError> {
    expect_eq(stream, Token::Return)?;
    let value = parse_expression(stream, codegen)?;
    match (codegen.current_return_type, value) {
        (None, None) => codegen.build_return(None)?,
        (Some(expected), Some(actual)) if expected == actual.get_type() => {
            codegen.build_return(Some(&actual))?;
        }
        _ => return Err(CompileError::TypeMismatch),
    }
    Ok(())
}

fn parse_expression<'source, 'ctx>(
    stream: &mut TokenStream<'source>,
    codegen: &mut Codegen<'ctx>,
) -> Result<Option<BasicValueEnum<'ctx>>, CompileError> {
    match stream.peek()? {
        Some(Token::DecIntLiteral(text)) => {
            let value: u64 = text
                .parse()
                .map_err(|_| CompileError::InvalidIntegerLiteral(text.to_string()))?;
            stream.advance()?;
            Ok(Some(
                codegen.context.i32_type().const_int(value, false).into(),
            ))
        }
        Some(Token::HexIntLiteral(text)) => {
            let value = u64::from_str_radix(&text[2..], 16)
                .map_err(|_| CompileError::InvalidIntegerLiteral(text.to_string()))?;
            stream.advance()?;
            Ok(Some(
                codegen.context.i32_type().const_int(value, false).into(),
            ))
        }
        Some(Token::OctIntLiteral(text)) => {
            let value = u64::from_str_radix(&text[2..], 8)
                .map_err(|_| CompileError::InvalidIntegerLiteral(text.to_string()))?;
            stream.advance()?;
            Ok(Some(
                codegen.context.i32_type().const_int(value, false).into(),
            ))
        }
        Some(Token::BinIntLiteral(text)) => {
            let value = u64::from_str_radix(&text[2..], 2)
                .map_err(|_| CompileError::InvalidIntegerLiteral(text.to_string()))?;
            stream.advance()?;
            Ok(Some(
                codegen.context.i32_type().const_int(value, false).into(),
            ))
        }
        Some(Token::True) => {
            stream.advance()?;
            Ok(Some(codegen.context.bool_type().const_int(1, false).into()))
        }
        Some(Token::False) => {
            stream.advance()?;
            Ok(Some(codegen.context.bool_type().const_int(0, false).into()))
        }
        Some(Token::LParen) => {
            stream.advance()?;
            expect_eq(stream, Token::RParen)?;
            Ok(None)
        }
        Some(token) => Err(unexpected("expression", token)),
        None => Err(CompileError::UnexpectedEOF),
    }
}

fn compile_module(source: &str, module_name: &str) -> Result<String, CompileError> {
    let context = Context::create();
    let mut codegen = Codegen::new(&context, module_name);
    let mut stream = TokenStream::new(source);
    parse_module(&mut stream, &mut codegen)?;
    Ok(codegen.module.print_to_string().to_string())
}

pub fn compile(source: &str) -> Result<String, CompileError> {
    compile_module(source, "module")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compile_to_ir(source: &str) -> String {
        compile_module(source, "test").unwrap()
    }

    #[test]
    fn test_function_definition_void() {
        let ir = compile_to_ir("func main() end");
        assert!(ir.contains("define void @main()"));
        assert!(ir.contains("ret void"));
    }

    #[test]
    fn test_function_with_return_type_i32() {
        let ir = compile_to_ir("func main(): i32 return 42 end");
        assert!(ir.contains("define i32 @main()"));
        assert!(ir.contains("ret i32 42"));
    }

    #[test]
    fn test_function_with_return_type_bool() {
        let ir = compile_to_ir("func main(): bool return true end");
        assert!(ir.contains("define i1 @main()"));
        assert!(ir.contains("ret i1 true"));
    }

    #[test]
    fn test_return_false() {
        let ir = compile_to_ir("func main(): bool return false end");
        assert!(ir.contains("define i1 @main()"));
        assert!(ir.contains("ret i1 false"));
    }

    #[test]
    fn test_return_unit_literal() {
        let ir = compile_to_ir("func main() return () end");
        assert!(ir.contains("define void @main()"));
        assert!(ir.contains("ret void"));
    }

    #[test]
    fn test_hex_literal() {
        let ir = compile_to_ir("func main(): i32 return 0xFF end");
        assert!(ir.contains("ret i32 255"));
    }

    #[test]
    fn test_octal_literal() {
        let ir = compile_to_ir("func main(): i32 return 0o77 end");
        assert!(ir.contains("ret i32 63"));
    }

    #[test]
    fn test_binary_literal() {
        let ir = compile_to_ir("func main(): i32 return 0b1010 end");
        assert!(ir.contains("ret i32 10"));
    }

    #[test]
    fn test_multiple_functions() {
        let ir = compile_to_ir("func foo() end func bar(): i32 return 1 end");
        assert!(ir.contains("define void @foo()"));
        assert!(ir.contains("define i32 @bar()"));
    }

    #[test]
    fn test_empty_function_implicit_return_void() {
        let ir = compile_to_ir("func main() end");
        assert!(ir.contains("ret void"));
    }

    #[test]
    fn test_error_missing_end() {
        let result = compile("func main() return 42");
        assert!(result.is_err());
    }

    #[test]
    fn test_error_missing_return() {
        let result = compile("func main(): i32 end");
        assert!(result.is_err());
    }

    #[test]
    fn test_error_unknown_type() {
        let result = compile("func main(): unknown return 42 end");
        assert!(result.is_err());
    }

    #[test]
    fn test_function_with_parameters() {
        let ir = compile_to_ir("func add(x: i32, y: i32): i32 return 0 end");
        assert!(ir.contains("define i32 @add(i32 %x, i32 %y)"));
    }

    #[test]
    fn test_semicolon_empty_statement() {
        let ir = compile_to_ir("func main() ; end");
        assert!(ir.contains("define void @main()"));
        assert!(ir.contains("ret void"));
    }

    #[test]
    fn test_semicolon_multiple_empty() {
        let ir = compile_to_ir("func main() ;;;; end");
        assert!(ir.contains("define void @main()"));
        assert!(ir.contains("ret void"));
    }

    #[test]
    fn test_semicolon_before_return() {
        let ir = compile_to_ir("func main(): i32 ; return 42 end");
        assert!(ir.contains("define i32 @main()"));
        assert!(ir.contains("ret i32 42"));
    }

    #[test]
    fn test_semicolon_after_return() {
        let ir = compile_to_ir("func main(): i32 return 42 ; end");
        assert!(ir.contains("define i32 @main()"));
        assert!(ir.contains("ret i32 42"));
    }

    #[test]
    fn test_semicolon_between_statements() {
        let ir = compile_to_ir("func main(): i32 ; return 42 ; ; end");
        assert!(ir.contains("define i32 @main()"));
        assert!(ir.contains("ret i32 42"));
    }

    #[test]
    fn test_semicolons_separate_multiple_statements() {
        let ir = compile_to_ir("func main() ; return () ; end");
        assert!(ir.contains("define void @main()"));
        assert!(ir.contains("ret void"));
    }

    #[test]
    fn test_semicolons_only_in_void_function() {
        let ir = compile_to_ir("func main() ; ; ; end");
        assert!(ir.contains("define void @main()"));
        assert!(ir.contains("ret void"));
    }
}
