//! The options, from an element's attributes and the metadata (SPEC.md,
//! section 2).

use std::collections::BTreeMap;

use panir::{Alignment, Attr, ColWidth, Meta, MetaValue, Options as MetaOptions};

use crate::csv::Delimiter;

/// The filter's name: the class, and the key in the metadata.
pub const NAME: &str = "csv-table";
const KEYS: [&str; 5] = [
    "header-rows",
    "header-cols",
    "aligns",
    "widths",
    "delimiter",
];

#[derive(Debug, PartialEq)]
pub enum Aligns {
    Auto,
    Given(Vec<Alignment>),
}

#[derive(Debug, PartialEq)]
pub struct Options {
    /// (None, and a table that is read already keeps its head)
    pub header_rows: Option<usize>,
    pub header_cols: usize,
    pub aligns: Aligns,
    pub widths: Vec<ColWidth>,
    pub delimiter: Delimiter,
}

/// The defaults in a document's metadata, and what is wrong with them.
pub fn defaults(meta: &Meta) -> (BTreeMap<&'static str, String>, Vec<String>) {
    let mut faults = Vec::new();
    match meta.get(NAME) {
        None => return Default::default(),
        Some(MetaValue::MetaMap(map)) => {
            for key in map.keys().filter(|k| !KEYS.contains(&&***k)) {
                faults.push(format!("the metadata's {NAME} has no option {key}"));
            }
        }
        Some(_) => faults.push(format!("the metadata's {NAME} is not a map of options")),
    }
    let given = MetaOptions::of(meta, NAME, None);
    let mut defaults = BTreeMap::new();
    for key in KEYS.into_iter().filter(|key| given.contains_key(*key)) {
        match given.text(key) {
            Some(text) => _ = defaults.insert(key, text),
            None => faults.push(format!("the metadata's {NAME} has a {key} that is no text")),
        }
    }
    (defaults, faults)
}

impl Options {
    /// An element's options, taken out of its attributes. The data is a
    /// table already if `read`.
    pub fn take(
        attr: &mut Attr,
        defaults: &BTreeMap<&'static str, String>,
        read: bool,
    ) -> Result<Options, String> {
        let mut given = defaults.clone();
        if read {
            given.remove("delimiter");
        }
        for key in KEYS {
            if let Some(value) = attr.remove(key) {
                if read && key == "delimiter" {
                    return Err("delimiter has nothing to do: the data is a table already".into());
                }
                given.insert(key, value.to_string());
            }
        }
        let value = |key: &str| given.get(key).map(|v| v.trim());
        let fault = |key: &str, what: &str| {
            let value = given.get(key).map_or("", |v| v);
            format!("{key}=\"{value}\" is not {what}")
        };
        let count = |key: &str| {
            let parsed = value(key).map(|v| match v.bytes().all(|b| b.is_ascii_digit()) {
                true => v.parse().ok(),
                false => None,
            });
            match parsed {
                Some(None) => Err(fault(key, "a whole number from 0")),
                Some(number) => Ok(number),
                None => Ok(None),
            }
        };
        let list = |key: &str| {
            let text = value(key).unwrap_or_default();
            text.split([',', ' ']).filter(|item| !item.is_empty())
        };

        let aligns = match value("aligns") {
            None | Some("auto") => Aligns::Auto,
            Some(_) => Aligns::Given(
                list("aligns")
                    .map(alignment)
                    .collect::<Option<_>>()
                    .ok_or_else(|| fault("aligns", "auto, or a list of l, r, c and d"))?,
            ),
        };
        let widths = list("widths").map(width).collect::<Option<_>>();
        let delimiter = match value("delimiter") {
            None => Some(Delimiter::Char(',')),
            Some("tab") => Some(Delimiter::Tab),
            // (not trimmed: it may be a space)
            Some(_) => delimiter(&given["delimiter"]),
        };
        Ok(Options {
            header_rows: count("header-rows")?,
            header_cols: count("header-cols")?.unwrap_or(0),
            aligns,
            widths: widths
                .ok_or_else(|| fault("widths", "a list of parts of the text's width, or *"))?,
            delimiter: delimiter.ok_or_else(|| fault("delimiter", "one character, or tab"))?,
        })
    }
}

fn alignment(letter: &str) -> Option<Alignment> {
    Some(match letter {
        "l" => Alignment::AlignLeft,
        "r" => Alignment::AlignRight,
        "c" => Alignment::AlignCenter,
        "d" => Alignment::AlignDefault,
        _ => return None,
    })
}

/// A part of the text's width, more than 0 and at most 1.
fn width(text: &str) -> Option<ColWidth> {
    if text == "*" {
        return Some(ColWidth::ColWidthDefault);
    }
    let number = |text: &str| -> Option<f64> {
        let plain = text.bytes().all(|b| b.is_ascii_digit() || b == b'.');
        plain.then(|| text.parse().ok()).flatten()
    };
    let part = if let Some(percent) = text.strip_suffix('%') {
        number(percent)? / 100.0
    } else if let Some((a, b)) = text.split_once('/') {
        number(a)? / number(b)?
    } else {
        number(text)?
    };
    (part > 0.0 && part <= 1.0).then_some(ColWidth::ColWidth(part))
}

fn delimiter(text: &str) -> Option<Delimiter> {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some('\t'), None) => Some(Delimiter::Tab),
        (Some(c), None) if !matches!(c, '"' | '\n' | '\r') => Some(Delimiter::Char(c)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take(attributes: &[(&str, &str)]) -> Result<Options, String> {
        Options::take(&mut Attr::new("", &[], attributes), &BTreeMap::new(), false)
    }

    #[test]
    fn values() {
        let options = take(&[
            ("header-rows", "2"),
            ("aligns", "l, r c"),
            ("widths", "1/4 25% 0.5 *"),
            ("delimiter", ";"),
        ])
        .unwrap();
        assert_eq!(options.header_rows, Some(2));
        assert_eq!(options.header_cols, 0);
        use Alignment::*;
        let aligns = vec![AlignLeft, AlignRight, AlignCenter];
        assert_eq!(options.aligns, Aligns::Given(aligns));
        let part = ColWidth::ColWidth;
        let widths = [part(0.25), part(0.25), part(0.5), ColWidth::ColWidthDefault];
        assert_eq!(options.widths, widths);
        assert_eq!(options.delimiter, Delimiter::Char(';'));
        let tab = take(&[("delimiter", "tab")]).unwrap();
        assert_eq!((tab.delimiter, tab.aligns), (Delimiter::Tab, Aligns::Auto));
        let space = take(&[("delimiter", " ")]).unwrap();
        assert_eq!(space.delimiter, Delimiter::Char(' '));
    }

    #[test]
    fn faults() {
        for (key, value) in [
            ("header-rows", "-1"),
            ("header-rows", ""),
            ("header-cols", "one"),
            ("header-cols", "99999999999999999999999"),
            ("aligns", "lrr"),
            ("aligns", "auto r"),
            ("widths", "1 3 3"),
            ("widths", "1/0"),
            ("widths", "nan"),
            ("delimiter", ""),
            ("delimiter", "\\t"),
            ("delimiter", "\""),
        ] {
            let fault = take(&[(key, value)]).unwrap_err();
            assert!(
                fault.starts_with(&format!("{key}=\"{value}\" is not ")),
                "{fault}"
            );
        }
    }
}
