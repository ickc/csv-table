//! CSV as tables in pandoc documents: a code block or a div with the class
//! `csv-table` becomes a table. `SPEC.md` says how.
//!
//! [`csv_table`] is the filter, on a document already read; the program
//! `csv-table` is a pandoc JSON filter that calls it. It reads no file, runs
//! no program and does not call pandoc. [`csv_table_with`] is the same for a
//! program that shows the warnings itself, and [`read_csv`] reads a CSV file
//! as pandoc's own reader does.

mod csv;
mod number;
mod options;

use std::collections::BTreeMap;

use panir::{
    Alignment, Attr, Block, Caption, Cell, ColSpec, Ctx, Div, Filter, FilterError, Inline, Order,
    Pandoc, Row, Table, TableBody, TableHead,
};

pub use csv::Delimiter;
use options::{Aligns, NAME, Options};

/// How many empty cells uneven rows may be filled with, in all tables of a
/// document: so many for each cell that is written, and a few more. So what
/// a document takes is in proportion to its text, however many tables it has.
const FILLED_FOR_EACH: usize = 4;
const FILLED_ANYWAY: usize = 100;

/// The filter: each `csv-table` of the document made a table. What can't be
/// is left as it was, with a warning on standard error.
pub fn csv_table(doc: &mut Pandoc) -> Result<(), FilterError> {
    csv_table_with(doc, &mut |message| {
        eprintln!("[{NAME}] warning: {message}");
    })
}

/// [`csv_table`], each warning given to `warn`.
pub fn csv_table_with(doc: &mut Pandoc, warn: &mut dyn FnMut(&str)) -> Result<(), FilterError> {
    let (defaults, faults) = options::defaults(&doc.meta);
    for fault in faults {
        warn(&fault);
    }
    let mut filter = CsvTables {
        defaults,
        seen: 0,
        spare: FILLED_ANYWAY,
        warn,
    };
    panir::apply(doc, &mut filter, None)
}

/// A file's text as the table that pandoc's reader makes of it, a CSV file's
/// with the delimiter `Char(',')` and a TSV file's with `Tab`: the first row is
/// the head, and nothing is aligned.
pub fn read_csv(text: &str, delimiter: Delimiter) -> Result<Table, String> {
    from_rows(
        csv::read(text, delimiter)?,
        &mut { FILLED_ANYWAY },
        &mut vec![],
    )
}

struct CsvTables<'a> {
    defaults: BTreeMap<&'static str, String>,
    /// How many `csv-table`s there were.
    seen: usize,
    /// How many empty cells may still be added.
    spare: usize,
    warn: &'a mut dyn FnMut(&str),
}

impl Filter for CsvTables<'_> {
    /// (a div before the code block in it)
    fn order(&self) -> Order {
        Order::Topdown
    }

    fn block(&mut self, block: &mut Block, ctx: &mut Ctx) -> Option<Vec<Block>> {
        let attr = match block {
            Block::CodeBlock(code) => &code.attr,
            Block::Div(div) => &div.attr,
            _ => return None,
        };
        if !attr.has_class(NAME) {
            return None;
        }
        self.seen += 1;
        let which = match &*attr.identifier {
            "" => format!("table {}", self.seen),
            id => format!("table {} (#{id})", self.seen),
        };
        ctx.skip_children();
        let mut warnings = Vec::new();
        let made = self.table(block, &mut warnings);
        for warning in &warnings {
            (self.warn)(&format!("{which}: {warning}"));
        }
        match made {
            Ok(table) => Some(vec![table.into()]),
            Err(fault) => {
                (self.warn)(&format!("{which}: left as it is: {fault}"));
                None
            }
        }
    }
}

impl CsvTables<'_> {
    fn table(&mut self, block: &Block, warnings: &mut Vec<String>) -> Result<Table, String> {
        let (mut attr, data, caption) = match block {
            Block::Div(div) => {
                let at = data_of(div)?;
                let of_data = match &div.content[at] {
                    Block::CodeBlock(code) => &code.attr,
                    Block::Table(table) => &table.attr,
                    _ => unreachable!("data_of finds these two"),
                };
                let mut caption = div.content.clone();
                let data = caption.remove(at);
                (union(&div.attr, of_data, warnings), data, caption)
            }
            Block::CodeBlock(code) => (code.attr.clone(), block.clone(), vec![]),
            _ => unreachable!("the filter calls it for these two"),
        };
        if let Some(path) = attr.get("include") {
            return Err(format!(
                "{path} is not included: a step that does it, as panclude, comes before this filter"
            ));
        }
        attr.classes.retain(|class| &**class != NAME);
        let read = matches!(data, Block::Table(_));
        let options = Options::take(&mut attr, &self.defaults, read)?;
        let mut table = match data {
            Block::CodeBlock(code) => from_rows(
                csv::read(&code.text, options.delimiter)?,
                &mut self.spare,
                warnings,
            )?,
            Block::Table(table) => plain(*table)?,
            _ => unreachable!("the data is one of these two"),
        };
        table.attr = attr;
        table.caption.content = match <[Block; 1]>::try_from(caption) {
            // (as pandoc has a caption of one paragraph)
            Ok([Block::Para(text)]) => vec![Block::Plain(text)],
            Ok([block]) => vec![block],
            Err(blocks) => blocks,
        };
        shape(&mut table, options)?;
        Ok(table)
    }
}

/// Which of a div's blocks is its data.
fn data_of(div: &Div) -> Result<usize, String> {
    let is_data = |block: &Block| matches!(block, Block::CodeBlock(_) | Block::Table(_));
    let mut found = (0..div.content.len()).filter(|i| is_data(&div.content[*i]));
    match (found.next(), found.next()) {
        (Some(at), None) => Ok(at),
        (None, _) => Err(match div.attr.get("include") {
            Some(path) => format!(
                "{path} is not included: a step that does it, as panclude, comes before this filter"
            ),
            None => "the div has no code block and no table".into(),
        }),
        _ => Err("the div has more than one code block or table".into()),
    }
}

/// The attributes of a div and of its data, as one: the data's first.
fn union(div: &Attr, data: &Attr, warnings: &mut Vec<String>) -> Attr {
    let mut both = div.clone();
    let mut differs = |what: &str, outer: &str, inner: &str| {
        if outer != inner {
            warnings.push(format!(
                "the div has {what}=\"{outer}\" and its data \"{inner}\", which counts"
            ));
        }
    };
    if !data.identifier.is_empty() {
        if !div.identifier.is_empty() {
            differs("id", &div.identifier, &data.identifier);
        }
        both.identifier = data.identifier.clone();
    }
    for class in &data.classes {
        if !both.has_class(class) {
            both.classes.push(class.clone());
        }
    }
    for (key, value) in &data.attributes {
        if let Some(outer) = div.get(key) {
            differs(key, outer, value);
        }
        both.set(key, value.clone());
    }
    both
}

/// A table of rows of text, its first row the head. The empty cells it adds
/// are taken from `spare`.
fn from_rows(
    rows: Vec<Vec<String>>,
    spare: &mut usize,
    warnings: &mut Vec<String>,
) -> Result<Table, String> {
    let first = rows.first().ok_or("there is no data")?.len();
    let columns = rows.iter().map(Vec::len).max().unwrap_or(0);
    let cells: usize = rows.iter().map(Vec::len).sum();
    *spare = spare.saturating_add(cells.saturating_mul(FILLED_FOR_EACH));
    let Some(left) = spare.checked_sub(rows.len().saturating_mul(columns) - cells) else {
        return Err(format!(
            "the rows are too uneven: {} rows, and {columns} cells in the longest",
            rows.len()
        ));
    };
    *spare = left;
    let mut longer = (1..).zip(&rows).filter(|(_, row)| row.len() > first);
    if let Some((number, row)) = longer.next() {
        let others = match longer.count() {
            0 => String::new(),
            n => format!(", and {n} more rows are longer"),
        };
        warnings.push(format!(
            "row {number} has {} cells, where the first has {first}{others}: is a delimiter without its quotes?",
            row.len()
        ));
    }
    let mut rows = rows.into_iter().map(|row| {
        let empty = columns - row.len();
        let cells = row.iter().map(|text| cell(text));
        Row {
            cells: cells.chain((0..empty).map(|_| cell(""))).collect(),
            ..Default::default()
        }
    });
    Ok(Table {
        col_specs: vec![ColSpec::default(); columns],
        head: TableHead {
            rows: rows.next().into_iter().collect(),
            ..Default::default()
        },
        bodies: vec![TableBody {
            body: rows.collect(),
            ..Default::default()
        }],
        ..Default::default()
    })
}

/// A cell of plain text, as pandoc's csv reader makes one.
fn cell(text: &str) -> Cell {
    // (a no-break space is meant to be there)
    let blank = [' ', '\t', '\n'];
    let mut inlines = Vec::new();
    for (i, line) in text.trim_matches(blank).split('\n').enumerate() {
        if i > 0 {
            inlines.push(Inline::LineBreak);
        }
        inlines.extend(panir::inlines(line.trim_matches(blank)));
    }
    Cell {
        attr: Attr::default(),
        alignment: Alignment::AlignDefault,
        row_span: 1,
        col_span: 1,
        content: match inlines.is_empty() {
            true => vec![],
            false => vec![Block::Plain(inlines)],
        },
    }
}

/// A table that pandoc's csv reader may have made; else what it has that
/// such a table has not.
fn plain(table: Table) -> Result<Table, String> {
    let Caption { short, content } = &table.caption;
    let mut bodies = table.bodies.iter();
    let body = bodies.next();
    let rows = body.iter().flat_map(|b| &b.body).chain(&table.head.rows);
    let has = if short.is_some() || !content.is_empty() {
        "a caption of its own"
    } else if bodies.next().is_some() || body.is_some_and(|b| !b.head.is_empty()) {
        "more than one body, or a head in its body"
    } else if !table.foot.rows.is_empty() {
        "a foot"
    } else if rows
        .flat_map(|r| &r.cells)
        .any(|c| c.row_span != 1 || c.col_span != 1)
    {
        "cells that span others"
    } else {
        return Ok(table);
    };
    Err(format!("its table is not one of CSV: it has {has}"))
}

/// Gives a plain table its head, row heads, alignment and widths.
fn shape(table: &mut Table, options: Options) -> Result<(), String> {
    let columns = table.col_specs.len();
    let mut body = table.bodies.pop().unwrap_or_default();
    if let Some(count) = options.header_rows {
        let mut rows = std::mem::take(&mut table.head.rows);
        rows.append(&mut body.body);
        body.body = rows.split_off(count.min(rows.len()));
        table.head.rows = rows;
    }
    body.row_head_columns = options.header_cols.min(columns) as i64;

    match options.aligns {
        Aligns::Auto => {
            for (i, spec) in table.col_specs.iter_mut().enumerate() {
                if spec.alignment == Alignment::AlignDefault && is_numeric(&body.body, i) {
                    spec.alignment = Alignment::AlignRight;
                }
            }
        }
        Aligns::Given(aligns) => {
            fits("aligns", aligns.len(), columns)?;
            let rest = std::iter::repeat(Alignment::AlignDefault);
            for (spec, alignment) in table
                .col_specs
                .iter_mut()
                .zip(aligns.into_iter().chain(rest))
            {
                spec.alignment = alignment;
            }
        }
    }
    fits("widths", options.widths.len(), columns)?;
    for (spec, width) in table.col_specs.iter_mut().zip(options.widths) {
        spec.width = width;
    }
    table.bodies.push(body);
    Ok(())
}

fn fits(what: &str, given: usize, columns: usize) -> Result<(), String> {
    match given > columns {
        true => Err(format!("{what} has {given} columns, the table {columns}")),
        false => Ok(()),
    }
}

/// Whether a column has a number, and nothing but numbers and empty cells.
fn is_numeric(rows: &[Row], column: usize) -> bool {
    let mut any = false;
    for cell in rows.iter().filter_map(|row| row.cells.get(column)) {
        if cell.content.is_empty() {
            continue;
        }
        let text = panir::stringify(&cell.content);
        if text.trim().is_empty() {
            continue;
        }
        if !number::is_number(&text) {
            return false;
        }
        any = true;
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_a_library() {
        let table = read_csv("a,b\n1,\"2,3\"\n", Delimiter::Char(',')).unwrap();
        assert_eq!(table.col_specs, vec![ColSpec::default(); 2]);
        assert_eq!(table.head.rows.len(), 1);
        assert_eq!(
            panir::stringify(&table.bodies[0].body[0].cells[1].content),
            "2,3"
        );
        assert!(read_csv("", Delimiter::Tab).is_err());

        let code = panir::CodeBlock {
            attr: Attr::new("t", &[NAME], &[("aligns", "what")]),
            text: "a".into(),
        };
        let mut doc = Pandoc::default();
        doc.blocks = vec![code.into()];
        let mut said = vec![];
        csv_table_with(&mut doc, &mut |m| said.push(m.to_string())).unwrap();
        assert_eq!(said.len(), 1);
        assert!(
            said[0].starts_with("table 1 (#t): left as it is: "),
            "{said:?}"
        );
    }

    /// A document of `n` tables, each a row of `columns` cells and `rows` of
    /// one: how many cells come out, and how many tables are refused.
    fn uneven(n: usize, columns: usize, rows: usize) -> (usize, usize) {
        let text = ",".repeat(columns - 1) + &"\na".repeat(rows);
        let code = panir::CodeBlock {
            attr: Attr::new("", &[NAME], &[]),
            text: text.into(),
        };
        let mut doc = Pandoc::default();
        doc.blocks = vec![code.into(); n];
        let mut refused = 0;
        csv_table_with(&mut doc, &mut |m| {
            refused += usize::from(m.contains("too uneven"));
        })
        .unwrap();
        let of = |rows: &[Row]| rows.iter().map(|r| r.cells.len()).sum::<usize>();
        let cells = doc.blocks.iter().map(|b| match b {
            Block::Table(t) => of(&t.head.rows) + of(&t.bodies[0].body),
            _ => 0,
        });
        (cells.sum(), refused)
    }

    #[test]
    fn many_uneven_tables_are_bounded_together() {
        // ordinary ones, a title over a table among them, are filled
        assert_eq!(uneven(1, 50, 5), (300, 0));
        assert_eq!(uneven(200, 8, 3).1, 0);
        // (each would be a million cells, of 3 KB)
        assert_eq!(uneven(50, 1_000, 999), (0, 50));
        // whatever their shape, in proportion to the cells written
        for (columns, rows) in [(8, 9), (12, 12), (40, 30), (100, 100)] {
            let n = 2_000;
            let written = n * (columns + rows);
            let (cells, _) = uneven(n, columns, rows);
            let most = written * (1 + FILLED_FOR_EACH) + FILLED_ANYWAY;
            assert!(cells <= most, "{columns} by {rows}: {cells} of {most}");
        }
    }
}
