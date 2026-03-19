use chrono::NaiveDateTime;

pub fn clean_text(s: &str) -> String {
    let s = s
        .replace('\u{00A0}', " ")
        .replace('\u{3000}', " ")
        .replace('\r', "\n");
    collapse_whitespace(&s).trim().to_string()
}

pub fn clean_multiline_text(s: &str) -> String {
    let s = s.replace('\u{00A0}', " ").replace('\u{3000}', " ");
    let lines: Vec<String> = s
        .replace('\r', "\n")
        .split('\n')
        .map(|line| clean_text(line))
        .filter(|line| !line.is_empty())
        .collect();
    lines.join("\n")
}

pub fn parse_datetime_opt(s: &str) -> Option<NaiveDateTime> {
    let s = clean_text(s);
    if s.is_empty() {
        return None;
    }
    NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M:%S").ok()
}

fn collapse_whitespace(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last_was_ws = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !last_was_ws {
                out.push(' ');
                last_was_ws = true;
            }
        } else {
            out.push(ch);
            last_was_ws = false;
        }
    }
    out
}

