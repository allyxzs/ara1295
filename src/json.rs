//! Minimal JSON helpers (no external crates): parse process objects, escape strings.
use crate::nucleo::Process;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

/// Parse {"processes":[{...}, ...]} (also accepts a bare array).
pub fn parse_processes(input: &str) -> Result<Vec<Process>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "process") {
                            out.push(Process {
                                name,
                                revenue: field_num(obj, "revenue").ok_or("missing revenue")?,
                                cost: field_num(obj, "cost").ok_or("missing cost")?,
                                conversion: field_num(obj, "conversion").ok_or("missing conversion")?,
                                stock_days: field_num(obj, "stock_days").ok_or("missing stock_days")?,
                                satisfaction: field_num(obj, "satisfaction").ok_or("missing satisfaction")?,
                                tasks_done: field_num(obj, "tasks_done").ok_or("missing tasks_done")?,
                                tasks_total: field_num(obj, "tasks_total").ok_or("missing tasks_total")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no processes found".into());
    }
    Ok(out)
}
