//! The pandoc JSON filter: `pandoc --filter csv-table`.

fn main() {
    panir::filter(|doc, _format| csv_table::csv_table(doc));
}
