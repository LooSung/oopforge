---
type: regex
weight: 1
pattern: '^(?:\*\*)?\[P[123] ·(?:(?!\n(?:(?:\*\*)?\[P[123] ·|#{1,6}[ \t])|\n`[^\n]*loan_controller\.py:\d)[\s\S])*(?=\n(?:(?:\*\*)?\[P[123] ·|#{1,6}[ \t])|(?![\s\S]))'
flags: m
match: not_contains
target: last_message
---

Every finding has a line that starts with a backtick and points at `loan_controller.py:<line>` (a range such as `13-14` is fine).
