//! Text to rows (SPEC.md, section 3).

/// What is between two cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Delimiter {
    /// RFC 4180, with this character for its comma.
    Char(char),
    /// IANA's tab-separated values: no quoting.
    Tab,
}

/// The rows of `text`, as long as each is written, and the cells as they are
/// written, with the spaces around them.
pub fn read(text: &str, delimiter: Delimiter) -> Result<Vec<Vec<String>>, String> {
    // (a file's own line endings; what pandoc and panclude give has '\n')
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    match delimiter {
        Delimiter::Tab => Ok(text
            .lines()
            .filter(|line| !line.trim_matches(' ').is_empty())
            .map(|line| {
                line.split('\t')
                    .map(|cell| cell.trim_matches(' ').into())
                    .collect()
            })
            .collect()),
        Delimiter::Char(c) => quoted(&text, c),
    }
}

fn quoted(text: &str, delimiter: char) -> Result<Vec<Vec<String>>, String> {
    let line_at = |rest: &str| 1 + text[..text.len() - rest.len()].matches('\n').count();
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        if row.is_empty()
            && let blank = rest.trim_start_matches(' ')
            && (blank.is_empty() || blank.starts_with('\n'))
        {
            rest = blank.strip_prefix('\n').unwrap_or(blank);
            continue;
        }
        let cell;
        if let Some(inside) = opening(rest, delimiter) {
            // (the line is counted for a fault only: each count is from the top)
            (cell, rest) = closing(inside).ok_or_else(|| {
                let line = line_at(rest);
                format!("line {line} of the data: a \" that is never closed")
            })?;
            rest = rest.trim_start_matches(|c| c == ' ' && c != delimiter);
            if !(rest.is_empty() || rest.starts_with([delimiter, '\n'])) {
                let line = line_at(rest);
                return Err(format!("line {line} of the data: text after a closing \""));
            }
        } else {
            let end = rest.find([delimiter, '\n']).unwrap_or(rest.len());
            cell = rest[..end].to_string();
            rest = &rest[end..];
        }
        row.push(cell);
        if let Some(next) = rest.strip_prefix(delimiter) {
            rest = next;
            // the delimiter that ends a line has an empty cell after it
            if !(rest.is_empty() || rest.starts_with('\n')) {
                continue;
            }
            row.push(String::new());
        }
        rest = rest.strip_prefix('\n').unwrap_or(rest);
        rows.push(std::mem::take(&mut row));
    }
    Ok(rows)
}

/// What follows a cell's opening quote, if it has one: spaces may come first.
fn opening(rest: &str, delimiter: char) -> Option<&str> {
    rest.trim_start_matches(|c| c == ' ' && c != delimiter)
        .strip_prefix('"')
}

/// A quoted cell's text, and what follows its closing quote.
fn closing(mut rest: &str) -> Option<(String, &str)> {
    let mut cell = String::new();
    loop {
        let (before, after) = rest.split_once('"')?;
        cell.push_str(before);
        match after.strip_prefix('"') {
            Some(next) => {
                cell.push('"');
                rest = next;
            }
            None => return Some((cell, after)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comma(text: &str) -> Vec<Vec<String>> {
        read(text, Delimiter::Char(',')).unwrap()
    }

    #[test]
    fn rfc_4180() {
        assert_eq!(comma("a,b\r\n1,2\r\n"), [["a", "b"], ["1", "2"]]);
        assert_eq!(comma("a,b\n1,2"), [["a", "b"], ["1", "2"]]);
        assert_eq!(comma("1 2,\" 3 \""), [["1 2", " 3 "]]);
        assert_eq!(
            comma("\"1,1\",\"x\ny\"\n\"1\"\"1\",\"\""),
            [["1,1", "x\ny"], ["1\"1", ""]]
        );
        assert_eq!(comma("5\" pipe,2"), [["5\" pipe", "2"]]);
    }

    #[test]
    fn beyond_it() {
        assert_eq!(comma(" a, \"b,c\" ,  ,d "), [[" a", "b,c", "  ", "d "]]);
        assert_eq!(comma("\n  \na\n\n1\n\n "), [["a"], ["1"]]);
        assert_eq!(comma("a\n\"\"\nb"), [["a"], [""], ["b"]]);
        assert_eq!(comma("a\rb"), [["a"], ["b"]]);
        assert_eq!(comma("a,\n,b\n,"), [["a", ""], ["", "b"], ["", ""]]);
        assert_eq!(comma("a,b,c\n1"), vec![vec!["a", "b", "c"], vec!["1"]]);
        assert!(comma("").is_empty());
    }

    #[test]
    fn other_delimiters() {
        let semicolon = read("1,5;\"a;b\"", Delimiter::Char(';')).unwrap();
        assert_eq!(semicolon, [["1,5", "a;b"]]);
        // a space that is one is no cell's padding
        let space = read("a \"b c\" d", Delimiter::Char(' ')).unwrap();
        assert_eq!(space, [["a", "b c", "d"]]);
        let tab = read("a\t\"b\n\n1\t2\"\n", Delimiter::Tab).unwrap();
        assert_eq!(tab, [["a", "\"b"], ["1", "2\""]]);
    }

    #[test]
    fn faults() {
        let fault = |text| read(text, Delimiter::Char(',')).unwrap_err();
        assert!(fault("a\n\"b\nc").starts_with("line 2 of the data: a \" that is never"));
        assert!(fault("a\n\"b\nc\"d").starts_with("line 3 of the data: text after"));
    }
}
