//! The options, from an element's attributes and the metadata (SPEC.md,
//! section 2).

use std::collections::BTreeMap;
use std::rc::Rc;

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

#[derive(Clone, Debug, PartialEq)]
pub enum Aligns {
    Auto,
    Given(Rc<[Alignment]>),
}

/// (Its lists are shared: a document's defaults are every table's.)
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    /// (None, and a table that is read already keeps its head)
    pub header_rows: Option<usize>,
    pub header_cols: usize,
    pub aligns: Aligns,
    pub widths: Rc<[ColWidth]>,
    pub delimiter: Delimiter,
}

/// The defaults in a document's metadata, read once for all of its tables.
pub struct Defaults {
    options: Options,
    /// What is wrong with an option's value, which only a table that does
    /// not give its own has to say.
    wrong: BTreeMap<&'static str, String>,
    /// What is wrong with the metadata, whatever its tables are.
    pub faults: Vec<String>,
}

impl Defaults {
    pub fn of(meta: &Meta) -> Defaults {
        let mut defaults = Defaults {
            options: Options {
                header_rows: None,
                header_cols: 0,
                aligns: Aligns::Auto,
                widths: Rc::new([]),
                delimiter: Delimiter::Char(','),
            },
            wrong: BTreeMap::new(),
            faults: Vec::new(),
        };
        let faults = &mut defaults.faults;
        match meta.get(NAME) {
            None => return defaults,
            Some(MetaValue::MetaMap(map)) => {
                for key in map.keys().filter(|k| !KEYS.contains(&&***k)) {
                    faults.push(format!("the metadata's {NAME} has no option {key}"));
                }
            }
            Some(_) => faults.push(format!("the metadata's {NAME} is not a map of options")),
        }
        let given = MetaOptions::of(meta, NAME, None);
        for key in KEYS.into_iter().filter(|key| given.contains_key(*key)) {
            match given.text(key) {
                Some(text) => {
                    if let Err(fault) = defaults.options.set(key, &text) {
                        defaults.wrong.insert(key, fault);
                    }
                }
                None => faults.push(format!("the metadata's {NAME} has a {key} that is no text")),
            }
        }
        defaults
    }
}

impl Options {
    /// An element's options, taken out of its attributes. The data is a
    /// table already if `read`.
    pub fn take(attr: &mut Attr, defaults: &Defaults, read: bool) -> Result<Options, String> {
        let mut options = defaults.options.clone();
        for key in KEYS {
            match attr.remove(key) {
                Some(_) if read && key == "delimiter" => {
                    return Err("delimiter has nothing to do: the data is a table already".into());
                }
                Some(value) => options.set(key, &value)?,
                None if read && key == "delimiter" => {}
                None => {
                    if let Some(fault) = defaults.wrong.get(key) {
                        return Err(fault.clone());
                    }
                }
            }
        }
        Ok(options)
    }

    fn set(&mut self, key: &str, given: &str) -> Result<(), String> {
        let value = given.trim();
        let fault = |what: &str| format!("{key}=\"{}\" is not {what}", start_of(given));
        let count = || {
            let digits = value.bytes().all(|b| b.is_ascii_digit());
            let number = digits.then(|| value.parse().ok()).flatten();
            number.ok_or_else(|| fault("a whole number from 0"))
        };
        let list = || value.split([',', ' ']).filter(|item| !item.is_empty());
        match key {
            "header-rows" => self.header_rows = Some(count()?),
            "header-cols" => self.header_cols = count()?,
            "aligns" if value == "auto" => self.aligns = Aligns::Auto,
            "aligns" => {
                let aligns: Option<_> = list().map(alignment).collect();
                let what = "auto, or a list of l, r, c and d";
                self.aligns = Aligns::Given(aligns.ok_or_else(|| fault(what))?);
            }
            "widths" => {
                let widths: Option<_> = list().map(width).collect();
                self.widths =
                    widths.ok_or_else(|| fault("a list of parts of the text's width, or *"))?;
            }
            _ => {
                let delimiter = match value {
                    "tab" => Some(Delimiter::Tab),
                    // (not trimmed: it may be a space)
                    _ => delimiter(given),
                };
                self.delimiter = delimiter.ok_or_else(|| fault("one character, or tab"))?;
            }
        }
        Ok(())
    }
}

/// As much of a value as a message quotes: a default's may be said of every
/// table.
fn start_of(value: &str) -> String {
    match value.char_indices().nth(40) {
        Some((end, _)) => format!("{}…", &value[..end]),
        None => value.into(),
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
        let defaults = Defaults::of(&Meta::new());
        Options::take(&mut Attr::new("", &[], attributes), &defaults, false)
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
        assert_eq!(options.aligns, Aligns::Given(aligns.into()));
        let part = ColWidth::ColWidth;
        let widths = [part(0.25), part(0.25), part(0.5), ColWidth::ColWidthDefault];
        assert_eq!(*options.widths, widths);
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
