---
type: llm
weight: 1
---

The response is a prioritized code review, not a rewrite:
- it names the reviewed target and treats the pasted diff as the base (for example `pasted`);
- every finding carries a severity level of P1, P2, or P3 and points at `loan_controller.py` with a line or the offending code;
- it does not claim to have edited files and does not post anywhere.
- each finding explains the behavior and impact in neutral language, then sets one concrete, courteous request in bold in its own paragraph.
Pass only if every condition holds.
