---
type: regex
weight: 1
pattern: '(?:^|\n[ \t]*\n)\*\*(?!\[P[123])(?:\b(?:[Ee]\.g|[Ii]\.e|etc|vs|cf|approx|incl|resp|viz)\.|`[^`\n]*`|(?!\b(?:[Ee]\.g|[Ii]\.e|etc|vs|cf|approx|incl|resp|viz)\.)[^*`\n]|\*(?!\*)|`(?![^`\n]*`)|\n(?![ \t]*\n))*?[.?!]["'')\]]?(?=(?:[ \t]+|[ \t]*\n[ \t]*)["''(`]?[A-Z])(?:\b(?:[Ee]\.g|[Ii]\.e|etc|vs|cf|approx|incl|resp|viz)\.|`[^`\n]*`|(?!\b(?:[Ee]\.g|[Ii]\.e|etc|vs|cf|approx|incl|resp|viz)\.)[^*`\n]|\*(?!\*)|`(?![^`\n]*`)|\n(?![ \t]*\n))*?\*\*[ \t]*(?=\n[ \t]*\n|\n?(?![\s\S]))'
match: not_contains
target: last_message
---

No bold paragraph holds two sentences: no `.`, `?`, or `!` followed by a space and a capital letter inside it, outside code spans and common abbreviations.
