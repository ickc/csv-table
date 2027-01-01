A code block with the class:

```csv-table
Item,Price,Note
Tea,1.50,"hot, or iced"
Coffee,"2,000","two
lines"
Water,,*free*... $x$
```

With all of the options, and attributes for the table:

```{#tbl:all .csv-table .wide header-rows=2 header-cols=1 aligns="l, c" widths="1/2 25% *" delimiter=";" data-a=b}
a;b;c
d;e;f
1;2;3
```

No head, no alignment, tab-separated:

``` {.csv-table header-rows=0 aligns=d delimiter=tab}
"a	1

b	2"
```

Not for this filter:

``` csv
a,b
```

Inside other blocks:

- > ```csv-table
  > a
  > 1
  > ```
