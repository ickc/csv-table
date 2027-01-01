# csv-table

CSV as tables in [pandoc](https://pandoc.org) documents: a filter that adds
captions, row heads, alignment and widths to what pandoc does by itself.

## What pandoc does by itself

A table that you write by hand needs no filter. Pandoc's
[pipe and grid tables](https://pandoc.org/MANUAL.html#tables) have captions,
alignment, and in grid tables lists, formulas and cells that span others.

Data that is in a CSV file already should stay there, and pandoc reads CSV:

```sh
pandoc data.csv -o data.html
```

To have that table inside a document, [panclude](https://github.com/ickc/panclude),
a Lua filter of one file, lets a div include any file that pandoc reads:

```markdown
::: {include="data.csv"}
:::
```

If a plain table is all you need, stop here.

## What this adds

The same `include`, on a code block with the class `csv-table`:

````markdown
```{#tbl:chi .csv-table header-cols=1 include="data.csv"}
```
````

| | pandoc's reader, included | with `csv-table` |
|---|---|---|
| Caption, with any Markdown | no | yes |
| Identifier, classes and attributes of the table | on a div around it | on the table |
| Columns of numbers aligned right | no | yes |
| Alignment and widths that you choose | no | yes |
| The first columns as row heads | no | yes |
| No head, or one of several rows | no | yes |
| `;` or another delimiter | no | yes |
| Data written in the document | no | yes |
| A row that is too long | the rest is dropped | kept, with a warning |

It is a superset: of a file that pandoc's reader reads, the filter makes the
same rows of the same cells, plain text in both. [SPEC.md](SPEC.md) has the
details, and the rest of what a document can rely on.

## Usage

All of the attributes go on the code block, as above. The data can be in it, in
place of `include`:

````markdown
```csv-table
Item,Price
Tea,1.50
Coffee,2.25
```
````

To add a caption, put a div of the same class around it:

````markdown
::: csv-table
```{#tbl:chi .csv-table header-cols=1 include="data.csv"}
```

The $\chi$ statistics.
:::
````

The attributes can be on the div, on the code block, or some on each. Without
the filter, the document still shows the data and its caption.

A file that is not UTF-8 is panclude's to decode: `include="old.csv"
encoding="GBK"`.

There is a shorter form, the div that needs no filter with the class on it:

```markdown
::: {#tbl:chi .csv-table header-cols=1 include="data.csv"}
The $\chi$ statistics.
:::
```

Here pandoc reads the file, so it has to be a comma-separated or `.tsv` one, and
cells beyond the first row's are dropped. In the code block the filter reads it.

### Run it

```sh
pandoc -L panclude.lua -F csv-table document.md -o document.html
```

panclude comes first. The filter itself reads no file: without `include`, it
needs no panclude. Filters for the finished table come after it, such as
[pandoc-xref](https://github.com/ickc/pandoc-xref), which numbers it and makes
`@tbl:chi` a reference to it.

### Options

| Attribute | Value | Without it |
|---|---|---|
| `header-rows` | how many rows are the head, from 0 | 1 |
| `header-cols` | how many columns are row heads, from 0 | 0 |
| `aligns` | `auto`, or a list of `l`, `r`, `c`, `d` (default): `"l r r"` | `auto`: columns of numbers to the right |
| `widths` | a list of parts of the text's width: `"1/2 1/4 1/4"`, `"50% 25% *"` | as the format has it |
| `delimiter` | one character, or `tab` | `,` |

Defaults for all of a document's tables go in its metadata:

```yaml
csv-table:
  header-cols: 1
  aligns: d
```

An option that is wrong, or data that cannot be read, leaves the element as it
was, with a warning that says why.

### What counts as CSV

[RFC 4180](https://www.rfc-editor.org/rfc/rfc4180): a cell with a comma, a line
break or a `"` in it is in double quotes, and a `"` inside is written twice.
Spaces before an opening quote are fine, as are empty lines and rows of
different lengths. `delimiter="tab"` is
[tab-separated values](https://www.iana.org/assignments/media-types/text/tab-separated-values),
which have no quotes. There are no other dialects.

A cell is text, never Markdown: data should not change as `*` or `$` turns up in
it. For a table with formulas, links or lists in its cells, write a grid table.
[pandadown](https://github.com/ickc/pandadown)'s grid tables can write everything that
a pandoc table can be.

## Install

It is a program on its own, which needs nothing but pandoc. Each
[release](https://github.com/ickc/csv-table/releases) has it for Linux, macOS
and Windows: put `csv-table` from the archive on your `PATH`. Or, with
[Rust](https://rustup.rs):

```sh
cargo install --git https://github.com/ickc/csv-table --tag v0.1.0
```

and panclude, to include files:

```sh
curl -LO https://raw.githubusercontent.com/ickc/panclude/main/panclude.lua
```

### As wasm

The `noarch` archive of a release has the filter as a WASI program, for a host
that runs filters in a sandbox. It asks for nothing but its input.
[para](https://github.com/ickc/parasite) runs it from
`share/pandoc/filters/csv-table.wasm` as `{ wasm = "csv-table" }`.

## Coming from pantable

[pantable](https://github.com/ickc/pantable) is a table language that is
written in CSV. This is only the CSV: a small filter for data.

| pantable | Here |
|---|---|
| `table` (the class) | `csv-table` |
| `include: data.csv` | `include="data.csv"`, by panclude |
| `caption: Text` | text in the div |
| `header: false` | `header-rows=0` |
| `alignment: LRC` | `aligns="l r c"`; columns of numbers need none |
| `table-width`, `width` | `widths` |
| `csv-kwargs: {delimiter: ;}` | `delimiter=";"` |
| `include-encoding: gbk` | `encoding="GBK"`, by panclude |
| `markdown: true`, `fancy_table` | a grid table |

## Development

```sh
pixi run test
```

runs the unit tests, `tests/cases.py`, which compares with the output kept
beside each document in `tests/cases` (after a change, `--update`, and read the
diff), and `tests/native.py`, which compares with pandoc's own readers.

The [site](https://ickc.github.io/csv-table/) is made from `docs/` by
[para](https://github.com/ickc/parasite), with the filter of the same commit:

```sh
pixi run para-install   # once: para, in ~/.local/opt/para
~/.local/opt/para/bin/para trust docs
pixi run docs           # into docs/output
```

The filter is also a Rust library, on
[panir](https://github.com/ickc/panir)'s types: `csv_table::csv_table(&mut doc)`.

BSD-3-Clause.
