---
type: regex
weight: 1
pattern: '^(?:#{1,6}[ \t]+(?:\*\*)?\[P[123]|(?:\*\*)?\[P[123](?! · [^\]\n]*[^\]\s]\] \S))|^#{1,6}[ \t]+P[123]\b[^\n]*\n(?:[ \t]*\n)*(?!(?:\*\*)?\[P[123] ·|[ \t]*(?:[-*+]|\d+[.)])[ \t])[ \t]*\S|(?<![\s\S])(?![\s\S]*^(?:\*\*)?\[P[123] ·)[\s\S]*?(?:Before merge|Optional):[ \t]*[1-9]'
flags: m
match: not_contains
target: last_message
---

Every finding opens with a title line `[P1 · <area>] <description>` (P2, P3 likewise): no tagged line in another shape, no level heading whose first line is not a title, and no counted findings without a title.
