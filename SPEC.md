# csv-table: specification

What a document can rely on. The version is the filter's.

## 1. What becomes a table

- **A code block with the class `csv-table`.** Its text is the data.
- **A div with the class `csv-table`**, which has exactly one code block or
  exactly one table among its own blocks: the data. The code block needs no
  class. The div's other blocks, before the data and after it, are the
  table's caption.

A table as the data is one that pandoc's own `csv` or `tsv` reader makes, as
when [panclude](https://github.com/ickc/panclude) includes a CSV file in a
div. It has no spans, no caption, no foot and one body.

The filter reads no file, runs no program and does not call pandoc. A file's
content is put in the document before it, by panclude.

## 2. Attributes

An option can be on the div, on the code block, or some on each: the filter
takes them together. Where both have one key with two values, the code
block's counts, and a warning says so; the same goes for the identifier.

What is not an option (the identifier, the other classes, the other
attributes) goes to the table.

| Option | Value | Without it |
|---|---|---|
| `header-rows` | how many rows at the start are the table's head, from 0 | 1 |
| `header-cols` | how many columns at the start are row heads, from 0 | 0 |
| `aligns` | `auto`, or one of `l`, `r`, `c`, `d` for each column | `auto` |
| `widths` | one for each column: a part of the text's width as a fraction (`1/3`), a decimal (`0.25`) or a percentage (`25%`), or `*` for none | none |
| `delimiter` | the character between two cells, or `tab` | `,` |

- Lists are separated by spaces, commas, or both: `aligns="l r r"`.
- A list shorter than the table has `d` (the default alignment), or `*`, for
  the rest. So `aligns="d"` turns alignment off. A longer one is a fault.
- `aligns="auto"`: a column is aligned right if it has a number in at least
  one of its cells below the head, and nothing else in any but empty ones. A
  number is digits with an optional sign, decimal mark (`.` or `,`), groups
  of three (by `,`, `.`, `'` or a space), exponent and `%`; `nan` and `inf`
  are numbers.
- `delimiter` is for a code block. A table in the div has been read already,
  so there it is a fault.

The document's metadata gives defaults for all of its tables:

```yaml
csv-table:
  header-cols: 1
  aligns: d
```

## 3. Reading

**With a delimiter that is a character**, the data is
[RFC 4180](https://www.rfc-editor.org/rfc/rfc4180)'s: a cell that starts with
`"` ends at the next `"`, has anything in between, line breaks too, and `""`
in it is one `"`. Beyond the RFC:

- Spaces can be before an opening `"`, and after a closing one.
- An empty line, or one of spaces, is no row. (A row of one empty cell is
  `""`.)
- Any line ending.

Text after a closing `"`, and a `"` that is never closed, are faults.

**With `delimiter="tab"`**, it is IANA's
[`text/tab-separated-values`](https://www.iana.org/assignments/media-types/text/tab-separated-values):
there is no quoting, and `"` is a character as any other. An empty line is
no row here either.

**A row with fewer cells** than others is filled with empty ones. One with
more cells than the first is kept whole, the table made as wide, and a
warning names it: there is often a delimiter without its quotes.

So that a small document can't ask for a large amount of memory, the tables
of a document are filled with four empty cells at most for each cell written
so far, and 100 more. In a table that needs more, a short row gets one empty
cell that spans the rest (two, if the row ends within `header-cols`). It looks
the same, but some formats, pandoc's Markdown for one, write a table with
spans in another way.

**A cell** is its text and nothing else: no Markdown, no TeX. A line break in
it is a line break. Spaces and line breaks around the text, and spaces around
each of its lines, are left out.

## 4. Faults

A fault is an option's value that is none, an option with nothing to do, data
that cannot be read, no data, two candidates for the data in a div, and an
`include` attribute that is still there, as no step has included the file.
Then the element is left exactly as it was, and a warning on standard error
says which table it is and why. The conversion goes on.

## 5. Beside pandoc's own reader

Where pandoc's `csv` reader (3.15) reads some data, the filter makes the same
table of it with `aligns="d"`, but for spaces and line breaks at the two ends of a
cell, and for a row longer than the first, whose further cells
pandoc drops. `tests/native.py` checks it.
