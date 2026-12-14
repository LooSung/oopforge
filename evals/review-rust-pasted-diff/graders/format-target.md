---
type: regex
weight: 1
pattern: '^## Review[ \t]*[—–:-][ \t]*[^@\n]*\S[^@\n]*@[ \t]*`?pasted`?(?![\w-])'
flags: m
match: contains
target: last_message
---

The report heading names the target and the pasted base: `## Review — <target> @ pasted`.
