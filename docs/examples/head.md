---
title: The head, alignment and widths
---

No head:

```{.csv-table header-rows=0}
Earth,1
Mars,2
```

Two rows of head, and the first column as row heads:

```{.csv-table header-rows=2 header-cols=1}
Planet,Radius,Mass
,km,10²⁴ kg
Earth,6371,5.97
Mars,3390,0.64
```

Alignment that you choose, and widths, `*` for a column that has none:

```{.csv-table aligns="l c" widths="1/2 25% *"}
Name,Code,Count
Earth,E,1
Mars,M,2
```
