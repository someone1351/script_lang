use crate::{CoreType, LibScope, Value};
use super::super::value::*;

#[derive(Clone, Debug)]
pub struct FmtNum(pub String);

// impl GcTraversable for FmtNum {}

fn extract_fmt_str(val: &Value) -> (String, bool) {
    if val.is_custom::<FmtNum>() {
        let s = val
            .as_custom()
            .with_data_ref_ret(|n: &FmtNum| n.0.clone())
            .unwrap_or_default();
        (s, true)
    } else {
        let is_num = val.is_int() || val.is_float();
        (val.as_string().to_string(), is_num)
    }
}

pub fn register_float<C: CoreType>(lib_scope: &mut LibScope<C>) {
    lib_scope
        .method("fmt_exp", |context| {
            let a = context.param(0).as_float();
            let s = if context.params_num() == 2 {
                let prec: usize = context.param(1).as_int().try_into()?;
                format!("{a:.prec$e}")
            } else {
                format!("{a:e}")
            };
            Ok(Value::custom_unmanaged(FmtNum(s)))
        })
        .float()
        .optional()
        .int()
        .end();

    lib_scope
        .method("fmt_upper_exp", |context| {
            let a = context.param(0).as_float();
            let s = if context.params_num() == 2 {
                let prec: usize = context.param(1).as_int().try_into()?;
                format!("{a:.prec$E}")
            } else {
                format!("{a:E}")
            };
            Ok(Value::custom_unmanaged(FmtNum(s)))
        })
        .float()
        .optional()
        .int()
        .end();

    lib_scope
        .method("fmt_prec", |context| {
            let a = context.param(0).as_float();
            let prec: usize = context.param(1).as_int().try_into()?;
            Ok(Value::custom_unmanaged(FmtNum(format!("{a:.prec$}"))))
        })
        .float()
        .int()
        .end();

    lib_scope
        .method("fmt_sign_plus", |context| {
            let a = context.param(0).as_float();
            Ok(Value::custom_unmanaged(FmtNum(format!("{a:+}"))))
        })
        .float()
        .end();
}

pub fn register_int<C: CoreType>(lib_scope: &mut LibScope<C>) {
    lib_scope
        .method("fmt_oct", |context| {
            let a = context.param(0).as_int();
            Ok(Value::custom_unmanaged(FmtNum(format!("{a:o}"))))
        })
        .int()
        .end();

    lib_scope
        .method("fmt_hex", |context| {
            let a = context.param(0).as_int();
            Ok(Value::custom_unmanaged(FmtNum(format!("{a:x}"))))
        })
        .int()
        .end();

    lib_scope
        .method("fmt_upper_hex", |context| {
            let a = context.param(0).as_int();
            Ok(Value::custom_unmanaged(FmtNum(format!("{a:X}"))))
        })
        .int()
        .end();

    lib_scope
        .method("fmt_bin", |context| {
            let a = context.param(0).as_int();
            Ok(Value::custom_unmanaged(FmtNum(format!("{a:b}"))))
        })
        .int()
        .end();

    lib_scope
        .method("fmt_sign_plus", |context| {
            let a = context.param(0).as_int();
            Ok(Value::custom_unmanaged(FmtNum(format!("{a:+}"))))
        })
        .int()
        .end();

    lib_scope
        .method("fmt_prec", |context| {
            let a = context.param(0).as_int();
            let _prec: usize = context.param(1).as_int().try_into()?;
            Ok(Value::custom_unmanaged(FmtNum(a.to_string())))
        })
        .int()
        .int()
        .end();
}

pub fn register_str<C: CoreType>(lib_scope: &mut LibScope<C>) {
    lib_scope
        .method("fmt_prec", |context| {
            let s = context.param(0).as_string();
            let prec: usize = context.param(1).as_int().try_into()?;
            let out: String = s.chars().take(prec).collect();
            Ok(Value::string(out))
        })
        .str()
        .int()
        .end();
}

pub fn register_rest<C: CoreType>(lib_scope: &mut LibScope<C>) {
    // Handles `{:+.2}` or `{:+e}` where `fmt_prec` / `fmt_exp` returned `FmtNum`
    lib_scope
        .method("fmt_sign_plus", |context| {
            context
                .param(0)
                .as_custom()
                .with_data_ref_ext(|n: &FmtNum| {
                    let s = if n.0.starts_with('-') || n.0.starts_with('+') {
                        n.0.clone()
                    } else {
                        format!("+{}", n.0)
                    };
                    Ok(Value::custom_unmanaged(FmtNum(s)))
                })
        })
        .custom_ref::<FmtNum>()
        .end();

    // Used when `FmtNum` isn't followed by `fmt_pad` (e.g., `format("{:.2}", 3.14159)`)
    lib_scope
        .method("string", |context| {
            context
                .param(0)
                .as_custom()
                .with_data_ref_ext(|n: &FmtNum| Ok(Value::string(n.0.clone())))
        })
        .custom_ref::<FmtNum>()
        .end();

    lib_scope
        .method("fmt_pad", |context| {
            let val = context.param(0);
            let (s, is_numeric) = extract_fmt_str(&val);
            let width: usize = context.param(1).as_int().max(0).try_into()?;
            let fill_str = context.param(2).as_string();
            let fill = fill_str.chars().next().unwrap_or(' ');
            let align = context.param(3).as_int();
            let zero_pad = context.param(4).as_bool();

            let char_len = s.chars().count();
            if char_len >= width {
                return Ok(Value::string(s));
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
                if is_numeric { 2 } else { 0 }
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
        .any()
        .int()
        .str()
        .int()
        .bool()
        .end();

    lib_scope
        .method("add", |context| {
            let s0 = context.param(0).as_string();
            context
                .param(1)
                .as_custom()
                .with_data_ref_ext(|n: &FmtNum| Ok(Value::string(format!("{s0}{}", n.0))))
        })
        .str()
        .custom_ref::<FmtNum>()
        .end();

    lib_scope
        .method("add", |context| {
            let s1 = context.param(1).as_string();
            context
                .param(0)
                .as_custom()
                .with_data_ref_ext(|n: &FmtNum| Ok(Value::string(format!("{}{s1}", n.0))))
        })
        .custom_ref::<FmtNum>()
        .str()
        .end();

}

pub fn register<C: CoreType>(lib_scope: &mut LibScope<C>) {
    register_float(lib_scope);
    register_int(lib_scope);
    register_str(lib_scope);
    register_rest(lib_scope);
}
