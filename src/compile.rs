use crate::token::Token::Identifier;
use crate::token::{Token, tokenize};
use inkwell::IntPredicate;
use inkwell::OptimizationLevel;
use inkwell::builder::Builder;
use inkwell::context::Context;
use inkwell::module::Module;
use inkwell::targets::{
    CodeModel, FileType, InitializationConfig, RelocMode, Target, TargetMachine,
};
use inkwell::types::{BasicType, BasicTypeEnum};
use inkwell::values::{BasicValue, BasicValueEnum, FunctionValue};
use logos::Lexer;
use std::fmt;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub enum CompileError {
    UnexpectedToken { expected: String, found: String },
    UnexpectedEOF,
    InvalidToken(String),
    InvalidIntegerLiteral(String),
    UnknownType(String),
    UnsupportedUnitParameter,
    MissingReturn,
    TypeMismatch { expected: String, found: String },
    UnsupportedOperation(String),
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
            CompileError::TypeMismatch { expected, found } => {
                write!(f, "type mismatch; expected {}, found {}", expected, found)
            }
            CompileError::UnsupportedOperation(msg) => {
                write!(f, "unsupported operation: {}", msg)
            }
            CompileError::CodegenError(msg) => write!(f, "codegen error: {}", msg),
        }
    }
}

impl std::error::Error for CompileError {}

impl From<inkwell::builder::BuilderError> for CompileError {
    fn from(e: inkwell::builder::BuilderError) -> Self {
        CompileError::CodegenError(format!("builder error: {}", e))
    }
}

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

    fn build_binary_op(
        &self,
        op: Token<'_>,
        lhs: BasicValueEnum<'ctx>,
        rhs: BasicValueEnum<'ctx>,
    ) -> Result<BasicValueEnum<'ctx>, CompileError> {
        let lhs_type = lhs.get_type();
        let rhs_type = rhs.get_type();
        if lhs_type != rhs_type {
            return Err(CompileError::TypeMismatch {
                expected: lhs_type.to_string(),
                found: rhs_type.to_string(),
            });
        }

        match op {
            Token::Plus | Token::Minus | Token::Star | Token::Slash => {
                let lhs = lhs.into_int_value();
                let rhs = rhs.into_int_value();
                let result = match op {
                    Token::Plus => self.builder.build_int_add(lhs, rhs, "")?,
                    Token::Minus => self.builder.build_int_sub(lhs, rhs, "")?,
                    Token::Star => self.builder.build_int_mul(lhs, rhs, "")?,
                    Token::Slash => self.builder.build_int_signed_div(lhs, rhs, "")?,
                    _ => unreachable!(),
                };
                Ok(result.as_basic_value_enum())
            }
            Token::EqEq | Token::LtGt | Token::Lt | Token::LtEq | Token::Gt | Token::GtEq => {
                let lhs = lhs.into_int_value();
                let rhs = rhs.into_int_value();
                let predicate = match op {
                    Token::EqEq => IntPredicate::EQ,
                    Token::LtGt => IntPredicate::NE,
                    Token::Lt => IntPredicate::SLT,
                    Token::LtEq => IntPredicate::SLE,
                    Token::Gt => IntPredicate::SGT,
                    Token::GtEq => IntPredicate::SGE,
                    _ => unreachable!(),
                };
                let result = self.builder.build_int_compare(predicate, lhs, rhs, "")?;
                Ok(result.as_basic_value_enum())
            }
            Token::And | Token::Or => {
                let lhs = lhs.into_int_value();
                let rhs = rhs.into_int_value();
                let result = match op {
                    Token::And => self.builder.build_and(lhs, rhs, "")?,
                    Token::Or => self.builder.build_or(lhs, rhs, "")?,
                    _ => unreachable!(),
                };
                Ok(result.as_basic_value_enum())
            }
            Token::Bar | Token::Amp | Token::Caret => {
                let lhs = lhs.into_int_value();
                let rhs = rhs.into_int_value();
                let result = match op {
                    Token::Bar => self.builder.build_or(lhs, rhs, "")?,
                    Token::Amp => self.builder.build_and(lhs, rhs, "")?,
                    Token::Caret => self.builder.build_xor(lhs, rhs, "")?,
                    _ => unreachable!(),
                };
                Ok(result.as_basic_value_enum())
            }
            _ => Err(CompileError::UnsupportedOperation(format!("{}", op))),
        }
    }

    fn add_entry_point(&self) -> Result<(), CompileError> {
        let main_fn = self.module.get_function("main").ok_or_else(|| {
            CompileError::CodegenError("executable requires a 'main' function".to_string())
        })?;

        let i32_type = self.context.i32_type();
        let void_type = self.context.void_type();

        let exit_type = void_type.fn_type(&[i32_type.into()], false);
        let exit_fn = self.module.add_function("exit", exit_type, None);

        let start_type = void_type.fn_type(&[], false);
        let start_fn = self.module.add_function("start", start_type, None);

        let block = self.context.append_basic_block(start_fn, "entry");
        self.builder.position_at_end(block);

        let exit_arg = match self
            .builder
            .build_call(main_fn, &[], "result")
            .map_err(|_| CompileError::CodegenError("build_call failed".to_string()))?
            .try_as_basic_value()
        {
            inkwell::values::ValueKind::Basic(value) => value.into(),
            inkwell::values::ValueKind::Instruction(_) => i32_type.const_int(0, false).into(),
        };

        self.builder
            .build_call(exit_fn, &[exit_arg], "")
            .map_err(|_| CompileError::CodegenError("build_call exit failed".to_string()))?;

        self.builder
            .build_unreachable()
            .map_err(|_| CompileError::CodegenError("build_unreachable failed".to_string()))?;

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
    let value_type = value.map(|v| v.get_type());
    if codegen.current_return_type == value_type {
        if let Some(return_value) = value {
            codegen.build_return(Some(&return_value))?;
        } else {
            codegen.build_return(None)?;
        }
    } else {
        return Err(CompileError::TypeMismatch {
            expected: codegen
                .current_return_type
                .map_or("()".to_string(), |t| t.to_string()),
            found: value_type.map_or("()".to_string(), |t| t.to_string()),
        });
    }
    Ok(())
}

fn operator_precedence(token: &Token<'_>) -> Option<u8> {
    match token {
        Token::Or => Some(1),
        Token::And => Some(2),
        Token::EqEq | Token::LtGt | Token::Lt | Token::LtEq | Token::Gt | Token::GtEq => Some(3),
        Token::Bar | Token::Caret => Some(4),
        Token::Amp => Some(5),
        Token::Plus | Token::Minus => Some(6),
        Token::Star | Token::Slash => Some(7),
        _ => None,
    }
}

fn parse_prefix<'source, 'ctx>(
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
        Some(Token::Minus) => {
            stream.advance()?;
            let expr = parse_prefix(stream, codegen)?;
            match expr {
                Some(val) => {
                    let int_val = val.into_int_value();
                    let result = codegen.builder.build_int_neg(int_val, "")?;
                    Ok(Some(result.as_basic_value_enum()))
                }
                None => Err(CompileError::UnsupportedOperation(
                    "negate unit value".to_string(),
                )),
            }
        }
        Some(Token::Not) => {
            stream.advance()?;
            let expr = parse_prefix(stream, codegen)?;
            match expr {
                Some(val) => {
                    let int_val = val.into_int_value();
                    let result = codegen.builder.build_not(int_val, "")?;
                    Ok(Some(result.as_basic_value_enum()))
                }
                None => Err(CompileError::UnsupportedOperation(
                    "not unit value".to_string(),
                )),
            }
        }
        Some(Token::Tilde) => {
            stream.advance()?;
            let expr = parse_prefix(stream, codegen)?;
            match expr {
                Some(val) => {
                    let int_val = val.into_int_value();
                    let result = codegen.builder.build_not(int_val, "")?;
                    Ok(Some(result.as_basic_value_enum()))
                }
                None => Err(CompileError::UnsupportedOperation(
                    "bitwise not unit value".to_string(),
                )),
            }
        }
        Some(Token::LParen) => {
            stream.advance()?;
            if stream.peek()? == Some(Token::RParen) {
                stream.advance()?;
                Ok(None)
            } else {
                let expr = parse_binary_expression(stream, codegen, 0)?;
                expect_eq(stream, Token::RParen)?;
                Ok(expr)
            }
        }
        Some(token) => Err(unexpected("expression", token)),
        None => Err(CompileError::UnexpectedEOF),
    }
}

fn parse_binary_expression<'source, 'ctx>(
    stream: &mut TokenStream<'source>,
    codegen: &mut Codegen<'ctx>,
    min_precedence: u8,
) -> Result<Option<BasicValueEnum<'ctx>>, CompileError> {
    let mut lhs = parse_prefix(stream, codegen)?;

    loop {
        match stream.peek()? {
            Some(ref token) => match operator_precedence(token) {
                Some(precedence) if precedence >= min_precedence => {
                    stream.advance()?;
                    let rhs = parse_binary_expression(stream, codegen, precedence + 1)?;
                    match (lhs, rhs) {
                        (Some(l), Some(r)) => {
                            lhs = Some(codegen.build_binary_op(*token, l, r)?);
                        }
                        _ => {
                            return Err(CompileError::UnsupportedOperation(
                                "binary operation on unit value".to_string(),
                            ));
                        }
                    }
                }
                _ => break,
            },
            _ => break,
        }
    }

    Ok(lhs)
}

fn parse_expression<'source, 'ctx>(
    stream: &mut TokenStream<'source>,
    codegen: &mut Codegen<'ctx>,
) -> Result<Option<BasicValueEnum<'ctx>>, CompileError> {
    parse_binary_expression(stream, codegen, 0)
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

pub(crate) fn compile_source_to_object(
    source: &str,
    path: &str,
    add_entry_point: bool,
) -> Result<(), CompileError> {
    Target::initialize_all(&InitializationConfig::default());

    let target_triple = TargetMachine::get_default_triple();
    let target = Target::from_triple(&target_triple)
        .map_err(|e| CompileError::CodegenError(format!("failed to get target: {}", e)))?;

    let target_machine = target
        .create_target_machine(
            &target_triple,
            "generic",
            "",
            OptimizationLevel::Default,
            RelocMode::Default,
            CodeModel::Default,
        )
        .ok_or_else(|| CompileError::CodegenError("failed to create target machine".to_string()))?;

    let context = Context::create();
    let mut codegen = Codegen::new(&context, "module");
    let mut stream = TokenStream::new(source);
    parse_module(&mut stream, &mut codegen)?;

    if add_entry_point {
        codegen.add_entry_point()?;
    }

    codegen.module.set_triple(&target_triple);
    target_machine
        .write_to_file(&codegen.module, FileType::Object, Path::new(path))
        .map_err(|e| CompileError::CodegenError(format!("write_to_file failed: {}", e)))
}

pub fn compile_to_object(source: &str, output_path: &str) -> Result<(), CompileError> {
    compile_source_to_object(source, output_path, false)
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
        let ir = compile_to_ir("func main() : i32 return 42 end");
        assert!(ir.contains("define i32 @main()"));
        assert!(ir.contains("ret i32 42"));
    }

    #[test]
    fn test_function_with_return_type_bool() {
        let ir = compile_to_ir("func main() : bool return true end");
        assert!(ir.contains("define i1 @main()"));
        assert!(ir.contains("ret i1 true"));
    }

    #[test]
    fn test_return_false() {
        let ir = compile_to_ir("func main() : bool return false end");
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
        let ir = compile_to_ir("func main() : i32 return 0xFF end");
        assert!(ir.contains("ret i32 255"));
    }

    #[test]
    fn test_octal_literal() {
        let ir = compile_to_ir("func main() : i32 return 0o77 end");
        assert!(ir.contains("ret i32 63"));
    }

    #[test]
    fn test_binary_literal() {
        let ir = compile_to_ir("func main() : i32 return 0b1010 end");
        assert!(ir.contains("ret i32 10"));
    }

    #[test]
    fn test_multiple_functions() {
        let ir = compile_to_ir("func foo() end func bar() : i32 return 1 end");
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
        let result = compile("func main() : i32 end");
        assert!(result.is_err());
    }

    #[test]
    fn test_error_unknown_type() {
        let result = compile("func main() : unknown return 42 end");
        assert!(result.is_err());
    }

    #[test]
    fn test_function_with_parameters() {
        let ir = compile_to_ir("func add(x : i32, y : i32) : i32 return 0 end");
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
        let ir = compile_to_ir("func main() : i32 ; return 42 end");
        assert!(ir.contains("define i32 @main()"));
        assert!(ir.contains("ret i32 42"));
    }

    #[test]
    fn test_semicolon_after_return() {
        let ir = compile_to_ir("func main() : i32 return 42 ; end");
        assert!(ir.contains("define i32 @main()"));
        assert!(ir.contains("ret i32 42"));
    }

    #[test]
    fn test_semicolon_between_statements() {
        let ir = compile_to_ir("func main() : i32 ; return 42 ; ; end");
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

    #[test]
    fn test_object_file_created() {
        let path = "test_object.o";
        compile_to_object("func main() : i32 return 42 end", path).unwrap();
        let metadata = std::fs::metadata(path).unwrap();
        assert!(metadata.len() > 0);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn test_object_file_has_symbols() {
        let path = "test_symbols.o";
        compile_to_object("func main() : i32 return 42 end", path).unwrap();
        let output = std::process::Command::new("nm").arg(path).output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("_main") || stdout.contains("main"));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn test_binary_add() {
        let ir = compile_to_ir("func main() : i32 return 1 + 2 end");
        assert!(ir.contains("ret i32 3"));
    }

    #[test]
    fn test_binary_sub() {
        let ir = compile_to_ir("func main() : i32 return 10 - 3 end");
        assert!(ir.contains("ret i32 7"));
    }

    #[test]
    fn test_binary_mul() {
        let ir = compile_to_ir("func main() : i32 return 2 * 3 end");
        assert!(ir.contains("ret i32 6"));
    }

    #[test]
    fn test_binary_div() {
        let ir = compile_to_ir("func main() : i32 return 10 / 3 end");
        assert!(ir.contains("ret i32 3"));
    }

    #[test]
    fn test_binary_plus_eq_compare() {
        let ir = compile_to_ir("func main() : bool return 1 + 2 == 3 end");
        assert!(ir.contains("ret i1 true"));
    }

    #[test]
    fn test_binary_less_than() {
        let ir = compile_to_ir("func main() : bool return 1 < 2 end");
        assert!(ir.contains("ret i1 true"));
    }

    #[test]
    fn test_binary_greater_than() {
        let ir = compile_to_ir("func main() : bool return 3 > 2 end");
        assert!(ir.contains("ret i1 true"));
    }

    #[test]
    fn test_binary_not_equal() {
        let ir = compile_to_ir("func main() : bool return 1 <> 2 end");
        assert!(ir.contains("ret i1 true"));
    }

    #[test]
    fn test_logical_and() {
        let ir = compile_to_ir("func main() : bool return true and true end");
        assert!(ir.contains("ret i1 true"));
    }

    #[test]
    fn test_logical_or() {
        let ir = compile_to_ir("func main() : bool return false or true end");
        assert!(ir.contains("ret i1 true"));
    }

    #[test]
    fn test_logical_and_false() {
        let ir = compile_to_ir("func main() : bool return true and false end");
        assert!(ir.contains("ret i1 false"));
    }

    #[test]
    fn test_unary_minus() {
        let ir = compile_to_ir("func main() : i32 return -5 end");
        assert!(ir.contains("ret i32 -5"));
    }

    #[test]
    fn test_unary_not() {
        let ir = compile_to_ir("func main() : bool return not true end");
        assert!(ir.contains("ret i1 false"));
    }

    #[test]
    fn test_unary_tilde() {
        let ir = compile_to_ir("func main() : i32 return ~0 end");
        assert!(ir.contains("ret i32 -1"));
    }

    #[test]
    fn test_precedence_mul_over_add() {
        let ir = compile_to_ir("func main() : i32 return 1 + 2 * 3 end");
        assert!(ir.contains("ret i32 7"));
    }

    #[test]
    fn test_precedence_and_over_or() {
        let ir = compile_to_ir("func main() : bool return true or false and false end");
        assert!(ir.contains("ret i1 true"));
    }

    #[test]
    fn test_parenthesized_expression() {
        let ir = compile_to_ir("func main() : i32 return (1 + 2) * 3 end");
        assert!(ir.contains("ret i32 9"));
    }

    #[test]
    fn test_comparison_chain() {
        let ir = compile_to_ir("func main() : bool return 1 < 2 and 3 > 1 end");
        assert!(ir.contains("ret i1 true"));
    }

    #[test]
    fn test_bitwise_or() {
        let ir = compile_to_ir("func main() : i32 return 1 | 2 end");
        assert!(ir.contains("ret i32 3"));
    }

    #[test]
    fn test_bitwise_and() {
        let ir = compile_to_ir("func main() : i32 return 3 & 1 end");
        assert!(ir.contains("ret i32 1"));
    }

    #[test]
    fn test_bitwise_xor() {
        let ir = compile_to_ir("func main() : i32 return 3 ^ 1 end");
        assert!(ir.contains("ret i32 2"));
    }
}
