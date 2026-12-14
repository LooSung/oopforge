---
type: regex
weight: 1
pattern: '^[ \t]*(?:[-*+]|\d+[.)])[ \t]+(?:\*\*)?[\[(]?P[123]\b|^#{1,6}[ \t]+P[123]\b[^\n]*\n(?:[ \t]*\n)*[ \t]*(?:[-*+]|\d+[.)])[ \t]'
flags: m
match: not_contains
target: last_message
---

No finding, P3 included, is a bullet or a numbered one-liner: no list item starting with a P1, P2, or P3 tag, and no list item first under a level heading.
