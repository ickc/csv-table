---
title: A caption
---

All of the attributes are on the code block. Columns of numbers are aligned
right, and `header-cols=1` makes the planets row heads:

```{.csv-table header-cols=1 include="data/planets.csv"}
```

To add a caption, put a div of the same class around it:

::: csv-table
```{#tbl:planets .csv-table header-cols=1 include="data/planets.csv"}
```

Radii and *moons*, with $R_\oplus = 6371\,\mathrm{km}$.
:::

Shorter, with pandoc reading the file, as in [the page before](pandoc.md):

::: {#tbl:again .csv-table header-cols=1 include="data/planets.csv"}
The same table.
:::
