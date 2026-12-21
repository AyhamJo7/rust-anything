export const SAMPLE_VERDICT = {
  date: '20 December 2026',
  input:
    'A Python job that takes 8.4 seconds. One function is 62% of the run and a second one is 18%. The goal is a run 1.3x as fast.',
  note: 'The measurements are made up. The Pro column is what the live service answered for them.',
  rows: [
    ['Verdict', 'Worth a closer look', 'Worth it for parts: port the first function'],
    ['Whole run, first function ported', '2.63x at most', '1.35x to 2.28x'],
    ['Whole run, both ported', '5.00x at most', '1.51x to 3.63x'],
    ['Agent tokens, first function', '0.3M to 3.9M, all languages', '0.37M to 4.6M, Python files of this size'],
    ['Recorded ports that matched and ran faster', '21 of 32, all languages', '10 of 12 in Python'],
    ['When to stop', 'You decide', '4.6M tokens, or over 20% mismatches after round two'],
  ],
  limit:
    'Pro gave no token cost for the second function, because its file is smaller than any recorded one. In TypeScript the same numbers gave "not enough evidence yet".',
} as const
