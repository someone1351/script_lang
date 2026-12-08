use core::panic;
use std::{fmt::Debug, num::{ParseFloatError, ParseIntError}, path::Path};

use crate::{clike1::{char_input::Input2, compiler::{error::CompileError, CompileErrorType}}, Loc};

#[derive(Debug,Clone)]
pub enum  TokenizerErrorType2 {
    Unexpected,
    ClosingQuoteExpected,
    ClosingCommentExpected,
    Int(ParseIntError),
    Float(ParseFloatError),
}

#[derive(Copy,Clone,PartialEq,Eq,Debug)]
pub enum MySymbol {
    Variadic, // ...
    ForInclusiveRange, // ..=
    SetAnd, // &&=
    SetOr, // ||=

    ForExclusiveRange, // ..
    EqualTo, // ==
    NotEqualTo, // !=
    LessThanEqual, // <=
    GreaterThanEqual, // >=
    And, // &&
    Or, // ||

    SetAdd, // +=
    SetSub, // -=
    SetMul, // *=
    SetDiv, // /=
    SetMod, // %=
    // SetNot, // !=

    SetBitXor, // ^=
    SetBitAnd, // &=
    SetBitOr, // |=
    // SetBitNot, // ~=


    BitAnd, // &
    BitOr, // |
    BitXor, // ^
    BitNot, // ~

    Not, // !
    Set, // =
    Comma, // ,
    Mod, // %
    SemiColon, // ;

    Dot, // .
    Colon, // :
    // PathSep, // ::

    GreaterThan, // >
    LessThan, // <

    Add, // +
    Sub, // -
    Mul, // *
    Div, // /

    LParen, // (
    RParen, // )
    LBracket, // [
    RBracket, // ]
    LBrace, // {
    RBrace, // }
}

impl MySymbol {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            // 3-character
            "..." => Some(Self::Variadic),
            "..=" => Some(Self::ForInclusiveRange),
            "&&=" => Some(Self::SetAnd),
            "||=" => Some(Self::SetOr),

            // 2-character
            ".." => Some(Self::ForExclusiveRange),
            "==" => Some(Self::EqualTo),
            "!=" => Some(Self::NotEqualTo),
            "<=" => Some(Self::LessThanEqual),
            ">=" => Some(Self::GreaterThanEqual),
            "&&" => Some(Self::And),
            "||" => Some(Self::Or),
            "+=" => Some(Self::SetAdd),
            "-=" => Some(Self::SetSub),
            "*=" => Some(Self::SetMul),
            "/=" => Some(Self::SetDiv),
            "%=" => Some(Self::SetMod),
            "^=" => Some(Self::SetBitXor),
            "&=" => Some(Self::SetBitAnd),
            "|=" => Some(Self::SetBitOr),
            // "::" => Some(Self::PathSep),

            // 1-character
            "&" => Some(Self::BitAnd),
            "|" => Some(Self::BitOr),
            "^" => Some(Self::BitXor),
            "~" => Some(Self::BitNot),
            "!" => Some(Self::Not),
            "=" => Some(Self::Set),
            "," => Some(Self::Comma),
            "%" => Some(Self::Mod),
            ";" => Some(Self::SemiColon),
            "." => Some(Self::Dot),
            ":" => Some(Self::Colon),
            ">" => Some(Self::GreaterThan),
            "<" => Some(Self::LessThan),
            "+" => Some(Self::Add),
            "-" => Some(Self::Sub),
            "*" => Some(Self::Mul),
            "/" => Some(Self::Div),
            "(" => Some(Self::LParen),
            ")" => Some(Self::RParen),
            "[" => Some(Self::LBracket),
            "]" => Some(Self::RBracket),
            "{" => Some(Self::LBrace),
            "}" => Some(Self::RBrace),

            _ => None,
        }
    }
}


#[derive(Copy,Clone,PartialEq,Eq,Debug)]
pub enum MyKeyword {
    Break,
    Continue,
    Elif,
    Else,
    False,
    Fn,
    For,
    Format,
    Goto,
    If,
    In,
    Include,
    Label,
    Nil,
    Print,
    Println,
    Return,
    True,
    Var,
    Void,
    While,
}

impl MyKeyword {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "break" => Some(Self::Break),
            "continue" => Some(Self::Continue),
            "elif" => Some(Self::Elif),
            "else" => Some(Self::Else),
            "false" => Some(Self::False),
            "fn" => Some(Self::Fn),
            "for" => Some(Self::For),
            "format" => Some(Self::Format),
            "goto" => Some(Self::Goto),
            "if" => Some(Self::If),
            "in" => Some(Self::In),
            "include" => Some(Self::Include),
            "label" => Some(Self::Label),
            "nil" => Some(Self::Nil),
            "print" => Some(Self::Print),
            "println" => Some(Self::Println),
            "return" => Some(Self::Return),
            "true" => Some(Self::True),
            "var" => Some(Self::Var),
            "void" => Some(Self::Void),
            "while" => Some(Self::While),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub enum TokenType<'t> {
    Identifier(&'t str),
    Keyword(MyKeyword),
    Symbol(MySymbol),
    String(String,&'t str),
    Int(i64),
    Float(f64),
    Eol,
}
pub struct Token<'t> {
    pub start_loc:Loc,
    pub end_loc:Loc,
    pub token_type:TokenType<'t>,
}

impl<'t> Debug for Token<'t> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.token_type.fmt(f)
    }
}

fn tokenise_num<'t>(input:&mut Input2<'t>) -> Result<Option<Token<'t>>,(CompileErrorType,Loc)> {
    //[0] | [0-9][1-9]*

    //
    if input.eat_range('1'..='9') {
        while input.eat_range('0'..='9') {}
    } else if input.eat_char('0') {
    } else {
        input.undo();
        return Ok(None);
    }

    //
    let int_input=input.clone();

    //
    if !input.eat_char('.') || !input.eat_range('0'..='9') {
        *input=int_input;

        //int
        let val = input.slice().parse::<i64>().map_err(|e|(
            CompileErrorType::Tokeniser2(TokenizerErrorType2::Int(e)),
            input.start_loc(),
        ))?;

        let start_loc=input.start_loc();
        let end_loc=input.cur_loc();
        let token_type=TokenType::Int(val);

        input.next();
        return Ok(Some(Token { start_loc, end_loc, token_type, }));
    }

    //
    while input.eat_range('0'..='9') {}

    //float
    let val = input.slice().parse::<f64>().map_err(|e|(
        CompileErrorType::Tokeniser2(TokenizerErrorType2::Float(e)),
        input.start_loc(),
    ))?;

    let start_loc=input.start_loc();
    let end_loc=input.cur_loc();
    let token_type=TokenType::Float(val);

    input.next();
    return Ok(Some(Token { start_loc, end_loc, token_type, }));
}

fn tokenise_symbol<'t>(input: &mut Input2<'t>) -> Option<Token<'t>> {
    for len in (1..=3).rev() {
        if let Some(s) = input.peek(len) {
            if let Some(sym) = MySymbol::from_str(s) {
                input.eat_str(s);

                let start_loc=input.start_loc();
                let end_loc=input.cur_loc();
                let token_type=TokenType::Symbol(sym);

                input.next();
                return Some(Token { start_loc, end_loc, token_type, });
            }
        }
    }
    None
}

fn tokenise_word<'t>(input: &mut Input2<'t>) -> Option<Token<'t>> {
    //[_]*[a-zA-Z][_a-zA-Z90-9]*

    while input.eat_char('_') {}

    if !input.eat_range('a'..='z') && !input.eat_range('A'..='Z') {
        input.undo();
        return None;
    }

    while input.eat_range('a'..='z')
        || input.eat_range('A'..='Z')
        || input.eat_range('0'..='9')
        || input.eat_char('_')
    {}

    let slice = input.slice();
    let token_type = match MyKeyword::from_str(slice) {
        Some(kw) => TokenType::Keyword(kw),
        None => TokenType::Identifier(slice),
    };

    let start_loc=input.start_loc();
    let end_loc=input.cur_loc();

    input.next();
    Some(Token { start_loc, end_loc, token_type, })
}

fn tokenise_string<'t>(input:&mut Input2<'t>) -> Result<Option<Token<'t>>,(CompileErrorType,Loc)> {
    //["]([\\]([strn"\\\n][\r][\n])|[^"])*["]
    //
    if !input.eat_char('"') {
        input.undo();
        return Ok(None);
    }

    //
    let mut s=String::new();
    let mut chunk_start = input.slice().len(); // starts at 1 (right after opening '"')

    //
    loop {
        //
        if let Some('"')=input.peek_char() {
            //flush non escaped
            let slice = input.slice();
            s.push_str(&slice[chunk_start..]);

            let ss = slice.strip_prefix('"').unwrap();

            //
            input.eat_any();

            let start_loc=input.start_loc();
            let end_loc=input.cur_loc();
            let token_type=TokenType::String(s,ss);

            input.next();
            return Ok(Some(Token { start_loc, end_loc, token_type, }));
        }

        //
        if let Some('\\')=input.peek_char() {
            let slice = input.slice();
            let slash_offset = slice.len();

            // Flush non-escaped chunk up to '\'
            s.push_str(&slice[chunk_start..slash_offset]);

            //
            input.eat_any();

            //
            if let Some(escaped_char)=input.take_one_of("strn\n\"\\") {
                //
                chunk_start = input.slice().len();

                //
                match escaped_char {
                    's' => {s.push(' ');}
                    't' => {s.push('\t');}
                    'r' => {s.push('\r');}
                    'n' => {s.push('\n');}
                    '\\' => {s.push('\\');}
                    '\n' => {s.push(' ');}
                    '"' => {s.push('"');}
                    _ => {panic!("");}
                }

            } else if input.eat_str("\r\n") {
                //
                chunk_start = input.slice().len();

                //
                s.push(' ');
            } else {
                chunk_start = slash_offset;
            }
        } else if input.eat_any() {
        } else {
            break;
        }
    }

    Err((CompileErrorType::Tokeniser2(TokenizerErrorType2::ClosingQuoteExpected),input.start_loc()))
}

fn tokenise_ws<'t>(input:&mut Input2<'t>) -> Result<Option<Token<'t>>,(CompileErrorType,Loc)> {
    // smlcmnt => [/][/][^\r\n]*([\n]|[\r][\n]|eof)
    // mlcmnt => [/][*] (mlcmnt|[^*]|[*][^/])* [*][/]
    // space => [ \t]
    // eol => [\r][\n]|[\n]

    let mut eol_start: Option<Loc>=None;
    let mut eol_end= Loc::zero();

    loop {
        //space
        if input.eat_one_of(" \t") {
            continue;
        }

        //eol
        {
            let new_start=eol_start.unwrap_or(input.cur_loc());

            if input.eat_char('\n') || input.eat_str("\r\n") {
                eol_start=Some(new_start);
                eol_end=input.cur_loc();
                continue;
            }
        }

        //single line comment
        if input.eat_str("//") {
            while let Some(x)=input.peek_char() {
                if x=='\r' || x=='\n' {break;}
                input.eat_any();
            }

            continue;
        }

        //multi line comment
        let comment_start_loc = input.cur_loc();

        if input.eat_str("/*") {
            let mut depth=1;

            while depth>0 {
                if input.eat_str("/*") {
                    depth+=1;
                } else if input.eat_str("*/") {
                    depth-=1;
                } else if !input.eat_any() {
                    return Err((CompileErrorType::Tokeniser2(TokenizerErrorType2::ClosingCommentExpected),comment_start_loc));
                }
            }

            //
            continue;
        }

        //
        break;
    }

    //
    if let Some(eol_start)=eol_start {
        let start_loc=eol_start;
        let end_loc=eol_end;
        let token_type=TokenType::Eol;

        input.next();
        return Ok(Some(Token { start_loc, end_loc, token_type, }));
    }

    //
    input.next();
    Ok(None)
}

pub fn tokenise2<'p,'t,>(
    src:&'t str,
    path:Option<&'p Path>,
) -> Result<Vec<Token<'t>>, CompileError<'p,'t>> {

    let mut input=Input2::new(src,Loc::one());
    let mut tokens = Vec::with_capacity(src.len() / 5);

    loop {
        if let Some(token)=tokenise_ws(&mut input)
            .map_err(|(error_type,loc)|{
                CompileError{src:Some(src),path,error_type,loc,}
            })?
        {
            tokens.push(token);
        }

        //
        if input.is_eof() {
            break;
        }

        //
        if let Some(token)=tokenise_num(&mut input)
            .map_err(|(error_type,loc)|{
                CompileError{src:Some(src),path,error_type,loc,}
            })?
        {
            tokens.push(token);
            continue;
        }

        //
        if let Some(token)=tokenise_string(&mut input)
            .map_err(|(error_type,loc)|{
                CompileError{src:Some(src),path,error_type,loc,}
            })?
        {
            tokens.push(token);
            continue;
        }

        //
        if let Some(token)=tokenise_word(&mut input) {
            tokens.push(token);
            continue;
        }

        //
        if let Some(token)=tokenise_symbol(&mut input) {
            tokens.push(token);
            continue;
        }

        //
        return Err(CompileError {
            src: Some(src),
            path,
            error_type: CompileErrorType::Tokeniser2(TokenizerErrorType2::Unexpected),
            loc:input.start_loc(),
        });
    }

    Ok(tokens)
}