Each is left as it is, with a warning.

```csv-table
```

```{.csv-table header-rows=x}
a
```

```{.csv-table aligns="l l"}
a
```

```{.csv-table widths="1/2 1/2"}
a
```

```csv-table
a
"b"c
```

```{#tbl:q .csv-table}
a
"b
```

```{.csv-table include="missing.csv"}
```

::: {.csv-table include="missing.csv"}
Caption.
:::

::: csv-table
No data.
:::

::: csv-table
```
a
```

```
b
```
:::

::: {.csv-table delimiter=";"}
| a | b |
|---|---|
| 1 | 2 |
:::

::: csv-table
| a | b |
|---|---|
| 1 | 2 |

: A caption of its own
:::
