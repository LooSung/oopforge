---
type: regex
weight: 1
pattern: '^(?:\*\*)?\[P[123] ·(?:(?!\n(?:(?:\*\*)?\[P[123] ·|#{1,6}[ \t])|\n[ \t]*\n\*\*(?!\[P[123])(?:`[^`\n]*`|[^*`\n]|\*(?!\*)|`(?![^`\n]*`)|\n(?![ \t]*\n))+?[.?!]\*\*[ \t]*(?=\n[ \t]*\n|\n?(?![\s\S])))[\s\S])*(?=\n(?:(?:\*\*)?\[P[123] ·|#{1,6}[ \t])|(?![\s\S]))'
flags: m
match: not_contains
target: last_message
---

Every finding, from its title line to the next title, heading, or the end, holds a paragraph that is only one bold span ending in `.`, `?`, or `!`.
