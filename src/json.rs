//! Minimal JSON field extraction for filter payloads (stdlib only).

pub fn get_string(body: &str, key: &str) -> String {
    let pat = format!("\"{}\"", key);
    if let Some(pos) = body.find(&pat) {
        if let Some(colon) = body[pos..].find(':') {
            let rest = body[pos + colon + 1..].trim_start();
            if let Some(stripped) = rest.strip_prefix('"') {
                let mut out = String::new();
                let mut chars = stripped.chars();
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => { if let Some(n) = chars.next() { out.push(n); } }
                        '"' => break,
                        _ => out.push(c),
                    }
                }
                return out;
            }
        }
    }
    String::new()
}

pub fn get_number(body: &str, key: &str) -> f64 {
    let pat = format!("\"{}\"", key);
    if let Some(pos) = body.find(&pat) {
        if let Some(colon) = body[pos..].find(':') {
            let rest = body[pos + colon + 1..].trim_start();
            let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
            return num.parse().unwrap_or(0.0);
        }
    }
    0.0
}
