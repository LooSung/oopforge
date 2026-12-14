// Build the regex `format-*` graders for both review cases from shared parts.
// Usage: node evals/build-format-graders.mjs .   (from the repository root; rewrites the format-*.md graders)
// Patterns follow skills/workflow/review.md (Finding format, Report). JS regex.
import fs from 'node:fs';
import path from 'node:path';

const repo = process.argv[2];
if (!repo) throw new Error('usage: node evals/build-format-graders.mjs <repo>');
const R = String.raw;

// A title line opens a finding: `[P1 · ` (a bold `**[P1 · ` title still opens one; format-bold-only-request fails it).
const T = R`(?:\*\*)?\[P[123] ·`;
const HEAD = R`#{1,6}[ \t]`;
// The end of a finding: the next title line, any heading, or the end of the reply.
const END = R`(?=\n(?:${T}|${HEAD})|(?![\s\S]))`;
const NOT_END = R`\n(?:${T}|${HEAD})`;
// Inline tokens of one paragraph: a code span, a lone backtick, any other character, a line break that is not a blank line.
const CS = R`\x60[^\x60\n]*\x60`;
const LONE = R`\x60(?![^\x60\n]*\x60)`;
const INLINE = R`(?:${CS}|[^*\x60\n]|\*(?!\*)|${LONE}|\n(?![ \t]*\n))`;
// Paragraph end after a bold span: a blank line or the end of the reply.
const PARA_END = R`[ \t]*(?=\n[ \t]*\n|\n?(?![\s\S]))`;
// The request: a paragraph that is only one bold span, not a bold title, ending in . ? or !
const REQUEST = R`\*\*(?!\[P[123])${INLINE}+?[.?!]\*\*${PARA_END}`;
const FENCE = R`\x60\x60\x60(?:[^\x60]|\x60(?!\x60\x60))*\x60\x60\x60`;
// Abbreviations whose period does not end a sentence.
const ABBR = R`\b(?:[Ee]\.g|[Ii]\.e|etc|vs|cf|approx|incl|resp|viz)\.`;
const SENT_TOKEN = R`(?:${ABBR}|${CS}|(?!${ABBR})[^*\x60\n]|\*(?!\*)|${LONE}|\n(?![ \t]*\n))`;

const POINTER = {
  'review-pasted-diff': R`[^\n]*loan_controller\.py:\d`,
  'review-rust-pasted-diff': R`[^\n]*\.(?:rs|toml):\d`,
};
const POINTER_TEXT = {
  'review-pasted-diff': '`loan_controller.py:<line>`',
  'review-rust-pasted-diff': 'a `.rs` or `.toml` file with `:<line>`',
};

function graders(caseName) {
  return {
    'format-target': {
      flags: 'm',
      match: 'contains',
      pattern: R`^## Review[ \t]*[—–:-][ \t]*[^@\n]*\S[^@\n]*@[ \t]*\x60?pasted\x60?(?![\w-])`,
      body: 'The report heading names the target and the pasted base: `## Review — <target> @ pasted`.',
    },
    'format-title': {
      flags: 'm',
      match: 'not_contains',
      pattern: [
        // a tagged line that is not `[P<n> · <area>] <description>` (a heading title, `[P1]`, `[P1 - x]`, a missing description)
        R`^(?:#{1,6}[ \t]+(?:\*\*)?\[P[123]|(?:\*\*)?\[P[123](?! · [^\]\n]*[^\]\s]\] \S))`,
        // a level heading whose first line is neither a title nor a list item (list items are format-no-bullet-finding)
        R`^#{1,6}[ \t]+P[123]\b[^\n]*\n(?:[ \t]*\n)*(?!${T}|[ \t]*(?:[-*+]|\d+[.)])[ \t])[ \t]*\S`,
        // findings counted in the summary but no title line anywhere
        R`(?<![\s\S])(?![\s\S]*^${T})[\s\S]*?(?:Before merge|Optional):[ \t]*[1-9]`,
      ].join('|'),
      body: 'Every finding opens with a title line `[P1 · <area>] <description>` (P2, P3 likewise): no tagged line in another shape, no level heading whose first line is not a title, and no counted findings without a title.',
    },
    'format-no-bullet-finding': {
      flags: 'm',
      match: 'not_contains',
      pattern: [
        R`^[ \t]*(?:[-*+]|\d+[.)])[ \t]+(?:\*\*)?[\[(]?P[123]\b`,
        R`^#{1,6}[ \t]+P[123]\b[^\n]*\n(?:[ \t]*\n)*[ \t]*(?:[-*+]|\d+[.)])[ \t]`,
      ].join('|'),
      body: 'No finding, P3 included, is a bullet or a numbered one-liner: no list item starting with a P1, P2, or P3 tag, and no list item first under a level heading.',
    },
    'format-pointer': {
      flags: 'm',
      match: 'not_contains',
      pattern: R`^${T}(?:(?!${NOT_END}|\n\x60${POINTER[caseName]})[\s\S])*${END}`,
      body: `Every finding has a line that starts with a backtick and points at ${POINTER_TEXT[caseName]} (a range such as \`13-14\` is fine).`,
    },
    'format-request': {
      flags: 'm',
      match: 'not_contains',
      pattern: R`^${T}(?:(?!${NOT_END}|\n[ \t]*\n${REQUEST})[\s\S])*${END}`,
      body: 'Every finding, from its title line to the next title, heading, or the end, holds a paragraph that is only one bold span ending in `.`, `?`, or `!`.',
    },
    'format-bold-only-request': {
      flags: '',
      match: 'not_contains',
      pattern: [
        // a paragraph with bold in it that is not a request paragraph (labels, counts, bold titles, bold inside a sentence)
        R`(?:^|\n[ \t]*\n)(?![ \t]*\n)(?!${REQUEST})(?:${FENCE}|${INLINE})*?\*\*`,
        // a bold paragraph before the first title line, or after a heading and before the next title line
        R`(?:^|\n${HEAD}[^\n]*)(?:(?!\n${T})[\s\S])*?(?:^|\n[ \t]*\n)\*\*`,
      ].join('|'),
      body: 'The only bold text is the request: a paragraph of one bold span inside a finding. Bold titles, counts, labels, and bold inside a sentence fail.',
    },
    'format-one-sentence': {
      flags: '',
      match: 'not_contains',
      pattern: R`(?:^|\n[ \t]*\n)\*\*(?!\[P[123])${SENT_TOKEN}*?[.?!]["')\]]?(?=(?:[ \t]+|[ \t]*\n[ \t]*)["'(\x60]?[A-Z])${SENT_TOKEN}*?\*\*${PARA_END}`,
      body: 'No bold paragraph holds two sentences: no `.`, `?`, or `!` followed by a space and a capital letter inside it, outside code spans and common abbreviations.',
    },
  };
}

function yamlSingle(s) {
  return "'" + s.replace(/'/g, "''") + "'";
}

for (const caseName of Object.keys(POINTER)) {
  const dir = path.join(repo, 'evals', caseName, 'graders');
  for (const [name, g] of Object.entries(graders(caseName))) {
    g.pattern = g.pattern.replace(/\\x60/g, '`'); // a literal backtick reads better in the grader file
    new RegExp(g.pattern, g.flags); // throws on a bad pattern
    const fm = ['---', 'type: regex', 'weight: 1', `pattern: ${yamlSingle(g.pattern)}`];
    if (g.flags) fm.push(`flags: ${g.flags}`);
    fm.push(`match: ${g.match}`, 'target: last_message', '---', '', g.body, '');
    fs.writeFileSync(path.join(dir, `${name}.md`), fm.join('\n'));
  }
}
console.log('wrote', Object.keys(graders('review-pasted-diff')).length * 2, 'graders');
