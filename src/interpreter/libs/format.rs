use crate::{CoreType, LibScope, Value};


pub fn register_float<C:CoreType>(lib_scope : &mut LibScope<C>) {
    lib_scope.method("fmt_exp", |context| {
        let a = context.param(0).as_float();
        let s = if context.params_num() == 2 {
            let prec: usize = context.param(1).as_int().try_into()?;
            format!("{a:.prec$e}")
        } else {
            format!("{a:e}")
        };
        Ok(Value::string(s))
    }).float().optional().int().end();

    lib_scope.method("fmt_upper_exp", |context| {
        let a = context.param(0).as_float();
        let s = if context.params_num() == 2 {
            let prec: usize = context.param(1).as_int().try_into()?;
            format!("{a:.prec$E}")
        } else {
            format!("{a:E}")
        };
        Ok(Value::string(s))
    }).float().optional().int().end();

    lib_scope.method("fmt_prec", |context| {
        let a = context.param(0).as_float();
        let prec: usize = context.param(1).as_int().try_into()?;
        Ok(Value::string(format!("{a:.prec$}")))
    }).float().int().end();

    lib_scope.method("fmt_sign_plus", |context| {
        let a = context.param(0).as_float();
        Ok(Value::string(format!("{a:+}")))
    }).float().end();

}
pub fn register_int<C:CoreType>(lib_scope : &mut LibScope<C>) {
    lib_scope.method("fmt_oct", |context| {
        let a = context.param(0).as_int();
        Ok(Value::string(format!("{a:o}")))
    }).int().end();

    lib_scope.method("fmt_hex", |context| {
        let a = context.param(0).as_int();
        Ok(Value::string(format!("{a:x}")))
    }).int().end();

    lib_scope.method("fmt_upper_hex", |context| {
        let a = context.param(0).as_int();
        Ok(Value::string(format!("{a:X}")))
    }).int().end();

    lib_scope.method("fmt_bin", |context| {
        let a = context.param(0).as_int();
        Ok(Value::string(format!("{a:b}")))
    }).int().end();

    lib_scope.method("fmt_sign_plus", |context| {
        let a = context.param(0).as_int();
        Ok(Value::string(format!("{a:+}")))
    }).int().end();
    lib_scope.method("fmt_prec", |context| {
        let a = context.param(0).as_int();
        let _prec: usize = context.param(1).as_int().try_into()?;
        Ok(Value::string(a.to_string()))
    }).int().int().end();

}

pub fn register_str<C:CoreType>(lib_scope : &mut LibScope<C>) {
    lib_scope.method("fmt_prec", |context| {
        let s = context.param(0).as_string();
        let prec: usize = context.param(1).as_int().try_into()?;
        let out: String = s.chars().take(prec).collect();
        Ok(Value::string(out))
    })
    .str().int().end();

    lib_scope.method("fmt_sign_plus", |context| {
        let s = context.param(0).as_string();
        if s.starts_with('-') || s.starts_with('+') {
            Ok(Value::string(s.to_string()))
        } else {
            Ok(Value::string(format!("+{s}")))
        }
    })
    .str().end();

}

pub fn register_rest<C:CoreType>(lib_scope : &mut LibScope<C>) {
    lib_scope.method("fmt_pad", |context| {
        let val = context.param(0);
        let s = val.as_string();
        let width: usize = context.param(1).as_int().max(0).try_into()?;
        let fill_str = context.param(2).as_string();
        let fill = fill_str.chars().next().unwrap_or(' ');
        let align = context.param(3).as_int();
        let zero_pad = context.param(4).as_bool();
        let default_right = context.param(5).as_bool();

        let char_len = s.chars().count();
        if char_len >= width {
            return Ok(Value::string(s.to_string()));
        }
        let pad_len = width - char_len;

        let is_non_finite = matches!(s.trim_start_matches(['+', '-']), "NaN" | "inf");
        if zero_pad && align == -1 && !is_non_finite {
            let mut chars = s.chars();
            let first = chars.next();
            let out = if matches!(first, Some('+') | Some('-')) {
                let sign = first.unwrap();
                let rest: String = chars.collect();
                let zeros = "0".repeat(pad_len);
                format!("{sign}{zeros}{rest}")
            } else {
                let zeros = "0".repeat(pad_len);
                format!("{zeros}{s}")
            };
            return Ok(Value::string(out));
        }

        let resolved_align = if align == -1 {
            if default_right || val.is_int() || val.is_float() { 2 } else { 0 }
        } else {
            align
        };

        let fill_str_single = fill.to_string();
        let out = match resolved_align {
            0 => format!("{s}{}", fill_str_single.repeat(pad_len)),
            1 => {
                let left = pad_len / 2;
                let right = pad_len - left;
                format!(
                    "{}{s}{}",
                    fill_str_single.repeat(left),
                    fill_str_single.repeat(right)
                )
            }
            _ => format!("{}{s}", fill_str_single.repeat(pad_len)),
        };

        Ok(Value::string(out))
    })
    .any().int().str().int().bool().bool().end();

}

pub fn register<C:CoreType>(lib_scope : &mut LibScope<C>) {
    register_float(lib_scope);
    register_int(lib_scope);
    register_str(lib_scope);
    register_rest(lib_scope);
}