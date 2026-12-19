use super::Json;

const HEX: &[u8; 16] = b"0123456789ABCDEF";

/// Jackson `JsonStringEncoder` rules: escape `"`, `\` and controls below 0x20 only.
pub(crate) fn string(s: &str, out: &mut String) {
    out.push('"');
    let mut start = 0;
    for (i, &b) in s.as_bytes().iter().enumerate() {
        if b >= 0x20 && b != b'"' && b != b'\\' {
            continue;
        }
        out.push_str(&s[start..i]);
        start = i + 1;
        match b {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            0x08 => out.push_str("\\b"),
            b'\t' => out.push_str("\\t"),
            b'\n' => out.push_str("\\n"),
            0x0c => out.push_str("\\f"),
            b'\r' => out.push_str("\\r"),
            _ => {
                out.push_str("\\u00");
                out.push(HEX[(b >> 4) as usize] as char);
                out.push(HEX[(b & 15) as usize] as char);
            }
        }
    }
    out.push_str(&s[start..]);
    out.push('"');
}

pub(crate) fn compact(v: &Json, out: &mut String) {
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(true) => out.push_str("true"),
        Json::Bool(false) => out.push_str("false"),
        Json::Num(n) => out.push_str(n),
        Json::Str(s) => string(s, out),
        Json::Arr(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                compact(x, out);
            }
            out.push(']');
        }
        Json::Obj(o) => {
            out.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                string(k, out);
                out.push(':');
                compact(x, out);
            }
            out.push('}');
        }
    }
}

fn indent(out: &mut String, level: usize, width: usize) {
    out.push('\n');
    for _ in 0..level * width {
        out.push(' ');
    }
}

pub(crate) fn pretty(v: &Json, out: &mut String, level: usize, width: usize) {
    match v {
        Json::Arr(a) if !a.is_empty() => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(out, level + 1, width);
                pretty(x, out, level + 1, width);
            }
            indent(out, level, width);
            out.push(']');
        }
        Json::Obj(o) if !o.is_empty() => {
            out.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(out, level + 1, width);
                string(k, out);
                out.push_str(": ");
                pretty(x, out, level + 1, width);
            }
            indent(out, level, width);
            out.push('}');
        }
        _ => compact(v, out),
    }
}
