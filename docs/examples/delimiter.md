---
title: Other delimiters
---

Spreadsheets write `;` where the comma is the decimal mark. Those are numbers
too, and aligned right:

```{.csv-table delimiter=";" include="data/prix.csv"}
```

A document whose files are all like that says so once, in its metadata:

```yaml
csv-table:
  delimiter: ;
```

`delimiter="tab"` is for tab-separated values.
