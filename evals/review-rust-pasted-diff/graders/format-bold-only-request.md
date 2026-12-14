---
type: regex
weight: 1
pattern: '(?:^|\n[ \t]*\n)(?![ \t]*\n)(?!\*\*(?!\[P[123])(?:`[^`\n]*`|[^*`\n]|\*(?!\*)|`(?![^`\n]*`)|\n(?![ \t]*\n))+?[.?!]\*\*[ \t]*(?=\n[ \t]*\n|\n?(?![\s\S])))(?:```(?:[^`]|`(?!``))*```|(?:`[^`\n]*`|[^*`\n]|\*(?!\*)|`(?![^`\n]*`)|\n(?![ \t]*\n)))*?\*\*|(?:^|\n#{1,6}[ \t][^\n]*)(?:(?!\n(?:\*\*)?\[P[123] ·)[\s\S])*?(?:^|\n[ \t]*\n)\*\*'
match: not_contains
target: last_message
---

The only bold text is the request: a paragraph of one bold span inside a finding. Bold titles, counts, labels, and bold inside a sentence fail.
