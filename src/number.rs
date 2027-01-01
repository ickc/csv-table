//! What counts as a number for `aligns="auto"` (SPEC.md, section 2).

/// Whether a cell's text is one number: a sign, digits in groups or not, a
/// decimal mark, an exponent, `%`.
pub fn is_number(text: &str) -> bool {
    let text = text.trim();
    let text = text.strip_suffix('%').map_or(text, str::trim_end);
    let text = text.strip_prefix(['+', '-', '−']).unwrap_or(text);
    if ["nan", "inf"].iter().any(|n| text.eq_ignore_ascii_case(n)) {
        return true;
    }
    let mantissa = match text.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => {
            let digits = exponent.strip_prefix(['+', '-', '−']).unwrap_or(exponent);
            if !is_digits(digits) {
                return false;
            }
            mantissa
        }
        None => text,
    };
    // the last mark is the decimal one, or each is a group's
    if is_whole(mantissa) {
        return true;
    }
    match mantissa.rsplit_once(['.', ',']) {
        Some((whole, part)) => {
            let mark = &mantissa[whole.len()..=whole.len()];
            (is_digits(part) || part.is_empty() && !whole.is_empty())
                && (whole.is_empty() || is_whole(whole) && !whole.contains(mark))
        }
        None => false,
    }
}

fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

/// Digits, or groups of three with one separator.
fn is_whole(text: &str) -> bool {
    let Some(separator) = text.chars().find(|c| !c.is_ascii_digit()) else {
        return is_digits(text);
    };
    // (the spaces: a plain one, a no-break one, a thin one, a narrow no-break one)
    if !matches!(
        separator,
        ',' | '.' | '\'' | ' ' | '\u{a0}' | '\u{2009}' | '\u{202f}'
    ) {
        return false;
    }
    let mut groups = text.split(separator);
    let first = groups.next().unwrap_or_default();
    is_digits(first) && first.len() <= 3 && groups.all(|g| g.len() == 3 && is_digits(g))
}

#[cfg(test)]
mod tests {
    use super::is_number;

    #[test]
    fn numbers() {
        for text in [
            "1",
            "-1",
            "+1.5",
            "−0.5",
            ".5",
            "5.",
            "1,5",
            "1,234",
            "1.234,56",
            "1,234.56",
            "1 234 567",
            "1\u{202f}234",
            "12'345",
            "1e5",
            "1.5E-10",
            "50%",
            "12.5 %",
            " 3 ",
            "nan",
            "NaN",
            "-inf",
            "00123",
        ] {
            assert!(is_number(text), "{text}");
        }
    }

    #[test]
    fn others() {
        for text in [
            "",
            "-",
            "%",
            ".",
            "a",
            "1a",
            "1.2.3",
            "2026-01-02",
            "12:30",
            "1,23,456",
            "1/2",
            "1 2",
            "e5",
            "1e",
            "1e1.5",
            "$5",
            "5 kg",
            "1,234.5,6",
            "±1",
            "1 - 2",
            "infinity",
        ] {
            assert!(!is_number(text), "{text}");
        }
    }
}
