---
title: Pandoc by itself
---

A table written by hand is best as Markdown:

| Planet | Moons |
| ------ | ----: |
| Earth  |     1 |
| Mars   |     2 |

: Written by hand

One whose data is in a file is included, and pandoc reads the CSV:

::: {include="data/planets.csv"}
:::

The cells are right, and it is a plain table: numbers to the left, no caption.
[A caption](caption.md) is where this filter begins.
