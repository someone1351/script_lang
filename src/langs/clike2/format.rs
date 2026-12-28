//google says so (all)

use crate::langs::clike2::char_input::Input2;
use crate::Loc;

use crate::compiler::ast::*;
use super::format_error::*;

fn parse_field<'t>(input:&mut Input2<'t>) -> Result<Option<(FormatFieldType<'t>,Loc)>,FormatError> {
    // [.] (ident | uint)

    let start_loc=input.start_loc();

    if !input.eat_char('.') {
        return Ok(None);
    }

    input.next(); //so undo from parse_identifier doesn't reset input.start_loc

    if let Some((x,_))=parse_identifier(input) {
        return Ok(Some((FormatFieldType::Name(x),start_loc)));
    }

    if let Some((x,_))=parse_uint(input)? {
        return Ok(Some((FormatFieldType::Index(x),start_loc)));
    }

    //  Err((CompileErrorType::Format(FormatErrorType::NoField), input.start_loc(),)) //should error be at start of '.' instead of after?

    //  Err(BuilderError{ loc: input.start_loc(), error_type: BuilderErrorType::Format(FormatErrorType::NoField) })
    Err(FormatError::new(input.start_loc(), FormatErrorType::NoField))


}

fn parse_index<'t>(input:&mut Input2<'t>) -> Result<Option<(i64,Loc)>,FormatError> {
    // [\[] int [\]]

    let start_loc=input.start_loc();

    if !input.eat_char('[') {
        return Ok(None);
    }

    input.next(); //so on parse_int fail, input.start_loc is after '['

    let Some((x,_))=parse_int(input)? else {
        // return Err((CompileErrorType::Format(FormatErrorType::NoIndex), input.start_loc(),));

        // return Err(BuilderError{ loc: input.start_loc(), error_type: BuilderErrorType::Format(FormatErrorType::NoIndex) });
        return Err(FormatError::new(input.start_loc(), FormatErrorType::NoIndex));

    };

    if !input.eat_char(']') {
        // return Err((CompileErrorType::Format(FormatErrorType::ClosingBracket), input.cur_loc(),));
        // return Err(BuilderError{ loc: input.cur_loc(), error_type: BuilderErrorType::Format(FormatErrorType::ClosingBracket) });
        return Err(FormatError::new(input.cur_loc(), FormatErrorType::ClosingBracket));
    }

    input.next();

    Ok(Some((x,start_loc)))
}


fn parse_int<'t>(input:&mut Input2<'t>) -> Result<Option<(i64,Loc)>,FormatError> {
    //[-]? int

    let start_loc=input.start_loc();
    // let neg=
    input.eat_char('-');

    // //so parse_uint doesn't use it
    // input.next();

    //

    if let Some((x,_))=parse_uint(input)? {
        Ok(Some((x,start_loc))) //if neg {-x} else {x}
    } else {
        input.undo();
        Ok(None)
    }
}

fn parse_uint<'t>(input:&mut Input2<'t>) -> Result<Option<(i64,Loc)>,FormatError> {
    //[-]? ([0] | [0-9][1-9]*)

    //

    //
    if input.eat_range('1'..='9') {
        while input.eat_range('0'..='9') {}
    } else if input.eat_char('0') {
    } else {
        return Ok(None);
    }

    let val = input.slice().parse::<i64>()
        // .map_err(|e|(
        //     CompileErrorType::Format(FormatErrorType::Int(e)),
        //     input.start_loc(),
        // ))
        // .map_err(|e|BuilderError{
        //     loc: input.start_loc(), error_type: BuilderErrorType::Format(FormatErrorType::Int(e))
        // })
        .map_err(|e|FormatError::new(input.start_loc(), FormatErrorType::Int(e)))

        ?;

    let start_loc=input.start_loc();
    // let end_loc=input.cur_loc();

    input.next();
    return Ok(Some((val,start_loc)));


}


fn parse_identifier<'t>(input: &mut Input2<'t>) -> Option<(&'t str,Loc)> {
    //[_]*[a-zA-Z][_a-zA-Z90-9]*

    while input.eat_char('_') {}

    if !input.eat_range('a'..='z') && !input.eat_range('A'..='Z') {
        // input.rewind();
        input.undo();
        return None;
    }

    while input.eat_range('a'..='z')
        || input.eat_range('A'..='Z')
        || input.eat_range('0'..='9')
        || input.eat_char('_')
    {}

    let slice = input.slice();

    let start_loc=input.start_loc();
    // let end_loc=input.cur_loc();

    input.next();
    Some((slice,start_loc))



}
fn parse_placeholder<'t>(
    input: &mut Input2<'t>,
) -> Result<Option<FormatPlaceholder<'t>>, FormatError> {
    // placeholder    => [{] (var_chain)? [}]
    // var_chain      => ident (field_access | index_access)*
    let start_loc = input.start_loc();
    if !input.eat_char('{') {
        return Ok(None);
    }
    input.next();

    // Optional argument := identifier (with optional field/index chain)
    let mut var_part = None;
    if let Some((name, var_loc)) = parse_identifier(input) {
        let mut chain = Vec::new();
        loop {
            if let Some((x, loc)) = parse_field(input)? {
                chain.push(FormatAccess::Field(x, loc));
                continue;
            }
            if let Some((x, loc)) = parse_index(input)? {
                chain.push(FormatAccess::Index(x, loc));
                continue;
            }
            break;
        }
        var_part = Some((name, var_loc, chain));
    }

    // Optional ':' format_spec
    let spec = if input.eat_char(':') {
        input.next();
        parse_format_spec(input)?
    } else {
        FormatSpec::default()
    };

    // Trailing [ ws ] * before '}'
    skip_ws(input);

    if !input.eat_char('}') {
        return Err(FormatError::new(
            input.cur_loc(),
            FormatErrorType::ClosingBrace,
        ));
    }
    input.next();

    let placeholder = match var_part {
        Some((name, var_loc, chain)) => FormatPlaceholder::Var {
            name,
            loc: var_loc,
            chain,
            spec,
        },
        None => FormatPlaceholder::Positional {
            loc: start_loc,
            spec,
        },
    };
    Ok(Some(placeholder))
}

pub fn format_parse<'p,'t>(
    decoded_src: &'t str,
    raw_src:&'t str,
    raw_loc:Loc,

    // path:Option<&'p Path>,
) ->  Result<Vec<FormatItem<'t>>, FormatError>

{
    let mut input=Input2::new(raw_src,raw_loc);
    let mut decoded_pos = 0;
    let mut items = Vec::new();

    while !input.is_eof() {

        //escaped lbrace/
        if input.eat_str("{{"){
            items.push(FormatItem::Text("{"));
            input.next();
            decoded_pos += "{{".len();
            continue;
        }

        //escaped rbrace
        if input.eat_str("}}") {
            items.push(FormatItem::Text("}"));
            input.next();
            decoded_pos += "}}".len();
            continue;
        }

        //placeholder => [{] (var_chain)? [}]
        {
            let raw_before = input.pos_range().start;
            if let Some(p)=parse_placeholder(&mut input)?
            {
                let consumed_len = input.pos_range().start - raw_before;
                decoded_pos += consumed_len;

                items.push(FormatItem::Placeholder(p));
                continue;
            }
        }

        //text => [^{}]+
        if input.peek_char().is_some_and(|c| c != '{' && c != '}') //input.eat_not_of("{}")
        {
            let text_decoded_start = decoded_pos;

            // while input.eat_not_of("{}") {}

            while let Some(c) = input.peek_char() {
                if c == '{' || c == '}' {break;}

                if input.eat_char('\\') {
                    if input.take_one_of("strn\n\"\\").is_some() || input.eat_str("\r\n") {
                        // decoded_pos+=decoded_src[decoded_pos..].chars().next().unwrap().len_utf8();
                        decoded_pos += 1;
                    } else if let Some(cc) = input.take_any() { //other "non escaped" escaped
                        // decoded_pos += '\\'.len_utf8() + cc.len_utf8();
                        decoded_pos += 1 + cc.len_utf8();
                    }
                } else if let Some(cc) = input.take_any() {
                    decoded_pos += cc.len_utf8();
                }
            }

            // items.push(FormatItem::Text(input.slice()));
            items.push(FormatItem::Text(&decoded_src[text_decoded_start..decoded_pos]));
            input.next();
            continue;
        }

        //
        return Err(FormatError::new(input.start_loc(), FormatErrorType::Unexpected));
        // return Err(BuilderError {
        //     // src: Some(raw_src),
        //     // path,
        //     error_type: BuilderErrorType::Format(FormatErrorType::Unexpected),
        //     loc:input.start_loc(),
        // });
    }

    Ok(items)
}

//

fn skip_ws(input: &mut Input2<'_>) {
    while input.eat_one_of(" \t\r\n") {}
    input.next();
}

fn parse_usize(input: &mut Input2<'_>) -> Result<Option<usize>, FormatError> {
    if !input.eat_range('0'..='9') {
        return Ok(None);
    }
    while input.eat_range('0'..='9') {}
    let val = input
        .slice()
        .parse::<usize>()
        .map_err(|e| FormatError::new(input.start_loc(), FormatErrorType::Int(e)))?;
    input.next();
    Ok(Some(val))
}

fn is_align_char(c: char) -> bool {
    matches!(c, '<' | '^' | '>')
}

fn parse_align_char(c: char) -> Option<FormatAlign> {
    match c {
        '<' => Some(FormatAlign::Left),
        '^' => Some(FormatAlign::Center),
        '>' => Some(FormatAlign::Right),
        _ => None,
    }
}

fn parse_format_spec(input: &mut Input2<'_>) -> Result<FormatSpec, FormatError> {
    let mut spec = FormatSpec::default();

    // 1. [[fill]align]
    // Look ahead 2 chars: if the 2nd char is '<' | '^' | '>', the 1st is `fill` (must not be '{' or '}').
    if let Some(two) = input.peek(2) {
        let mut chars = two.chars();
        let c1 = chars.next().unwrap();
        let c2 = chars.next().unwrap();
        if is_align_char(c2) {
            if c1 == '{' || c1 == '}' {
                return Err(FormatError::new(input.cur_loc(), FormatErrorType::InvalidSpec));
            }
            input.take_any();
            input.take_any();
            input.next();
            spec.fill = Some(c1);
            spec.align = parse_align_char(c2);
        }
    }
    if spec.align.is_none() {
        if let Some(c) = input.peek_char().and_then(parse_align_char) {
            input.take_any();
            input.next();
            spec.align = Some(c);
        }
    }

    // 2. [sign]
    if input.eat_char('+') {
        input.next();
        spec.sign = Some(FormatSign::Plus);
    } else if input.eat_char('-') {
        input.next();
        spec.sign = Some(FormatSign::Minus);
    }

    // 3. ['0']
    if input.eat_char('0') {
        input.next();
        spec.zero_pad = true;
    }

    // 4. [width]
    if let Some(w) = parse_usize(input)? {
        spec.width = Some(w);
    }

    // 5. ['.' precision]
    if input.eat_char('.') {
        input.next();
        if input.eat_char('*') {
            input.next();
            spec.precision = Some(FormatPrecision::Star);
        } else if let Some(p) = parse_usize(input)? {
            spec.precision = Some(FormatPrecision::Integer(p));
        } else {
            return Err(FormatError::new(input.cur_loc(), FormatErrorType::InvalidSpec));
        }
    }

    // 6. [type]
    // if input.eat_str("x?") {
    //     input.next();
    //     spec.ty = FormatType::LowerHexDbg;
    // } else if input.eat_str("X?") {
    //     input.next();
    //     spec.ty = FormatType::UpperHexDbg;
    // } else
    if let Some(c) = input.take_one_of("?oxXbeE") {
        input.next();
        spec.ty = match c {
            '?' => FormatType::Debug,
            'o' => FormatType::Octal,
            'x' => FormatType::LowerHex,
            'X' => FormatType::UpperHex,
            // 'p' => FormatType::Pointer,
            'b' => FormatType::Binary,
            'e' => FormatType::LowerExp,
            'E' => FormatType::UpperExp,
            _ => unreachable!(),
        };
    }

    if spec.sign.is_some()
        && matches!(
            spec.ty,
            FormatType::Debug
                | FormatType::Octal
                | FormatType::LowerHex
                | FormatType::UpperHex
                | FormatType::Binary
        )
    {
        return Err(FormatError::new(
            input.cur_loc(),
            FormatErrorType::InvalidSpec,
        ));
    }

    Ok(spec)

}
