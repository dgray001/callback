use std::fmt::Display;

const RADIX: u32 = 36;

pub(crate) fn header(format_version: u32, unix_ms: u64) -> String {
    format!("@ {format_version} {unix_ms}\n")
}

pub(crate) fn encode(delta_ms: u64, code: &str, fields: &[&dyn Display]) -> String {
    let mut line: String = base36(delta_ms);
    line.push(' ');
    line.push_str(code);
    for field in fields {
        line.push(' ');
        escape_into(&mut line, &field.to_string());
    }
    line.push('\n');
    line
}

fn base36(mut value: u64) -> String {
    let mut digits: Vec<char> = Vec::new();
    loop {
        let digit: Option<char> = u32::try_from(value % u64::from(RADIX))
            .ok()
            .and_then(|digit: u32| char::from_digit(digit, RADIX));
        digits.extend(digit);
        value /= u64::from(RADIX);
        if value == 0 {
            return digits.iter().rev().collect();
        }
    }
}

fn escape_into(line: &mut String, field: &str) {
    for character in field.chars() {
        match character {
            '\\' => line.push_str("\\\\"),
            ' ' => line.push_str("\\s"),
            '\n' => line.push_str("\\n"),
            '\r' => line.push_str("\\r"),
            '\t' => line.push_str("\\t"),
            other => line.push(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_hold_base36_deltas_and_escaped_fields() {
        let fields: [&dyn Display; 2] = [&"no route\\to host", &42];
        assert_eq!(
            encode(1295, "e", &fields),
            "zz e no\\sroute\\\\to\\shost 42\n"
        );
        assert_eq!(encode(0, "o", &[]), "0 o\n");
    }
}
