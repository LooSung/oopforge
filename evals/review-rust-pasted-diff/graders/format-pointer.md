---
type: regex
weight: 1
pattern: '^(?:\*\*)?\[P[123] ·(?:(?!\n(?:(?:\*\*)?\[P[123] ·|#{1,6}[ \t])|\n`[^\n]*\.(?:rs|toml):\d)[\s\S])*(?=\n(?:(?:\*\*)?\[P[123] ·|#{1,6}[ \t])|(?![\s\S]))'
flags: m
match: not_contains
target: last_message
---

Every finding has a line that starts with a backtick and points at a `.rs` or `.toml` file with `:<line>` (a range such as `13-14` is fine).
