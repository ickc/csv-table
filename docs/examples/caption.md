---
title: A caption
---

With the class `csv-table`, the text in the div is the caption. Columns of
numbers are aligned right, and `header-cols=1` makes the planets row heads:

::: {#tbl:planets .csv-table header-cols=1 include="data/planets.csv"}
Radii and *moons*, with $R_\oplus = 6371\,\mathrm{km}$.
:::

The usual form has a code block in the div. It makes the same table, and the
code block is enough by itself if there is no caption:

::: csv-table
```{#tbl:again .csv-table header-cols=1 include="data/planets.csv"}
```

The same table.
:::
