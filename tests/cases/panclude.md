<!-- pandoc: -L PANCLUDE -M include-roots=. -->
```{#tbl:one .csv-table header-cols=1 include="data/kinds.csv"}
```

::: csv-table
```{#tbl:two .csv-table header-cols=1 include="data/kinds.csv"}
```

The *second*.
:::

::: {#tbl:three .csv-table header-cols=1 include="data/kinds.csv"}
The *third*.
:::

::: {include="data/kinds.csv"}
:::

::: csv-table
```{.csv-table delimiter=";" include="data/gbk.csv" encoding="GBK"}
```

Not UTF-8.
:::
