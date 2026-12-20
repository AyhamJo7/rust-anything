# Inputs and values

How `record`, `fuzz` and `gate`'s held-out step choose the inputs they run, what
`record --messages` costs, and how values are written in a recording. The same sections print with
`rust-anything explain inputs`, `explain messages` and `explain values`, so an agent does not have
to read `src/harness.rs` or `src/fuzz.rs` to learn them.

## How inputs are generated

`record` runs every exported function on:

1. **Generated calls**: `--count` per function (200 by default), drawn from each parameter's
   declared type. The seed comes from the function's name, so recording again draws the same calls.
2. **Traps**: each trap value of a parameter's type, one parameter at a time, the other arguments
   as in the first generated call. String parameters of a function in a file that uses regexes
   also get the regex traps (Turkish i, the Kelvin sign, joiners, non-ASCII digits and spaces).
3. **Constants** (TS/JS and Python): up to `--count` inputs per function, at most 200, around the
   constants written in the original: each number and its neighbours, and texts and lists of those
   lengths. A Python number compared with `ord(c)`, or with a name the function assigns from
   `ord(...)`, gives the characters with those code points instead (`ucs < 32` gives `"\x1f"`,
   `" "` and `"!"`). When the declared types allow at most 200 calls (or `--count`, if higher), all of them
   are recorded instead. `--count 0` adds none.
4. **Your inputs**: `--inputs` lines and `--from-tests` calls. A string argument of an `--inputs`
   line that holds JSON (or base64 JSON) also gets calls with its inner values changed.
5. **Classes**: every state the class reaches (`explore`).
6. **Inputs for the conditions nobody reached** (TS/JS and Python): see
   [below](#inputs-for-conditions-no-input-reached).

What a type draws (TypeScript names; `explain types <lang>` maps another language's types):

| Type | Generated | Traps added |
| --- | --- | --- |
| `string` | one of 32 strings: empty, case variants, padding, separators (`a.b.c`, `a:b:c`, a path, a glob), a `{name}` template, newline and tab, `straße`, `İstanbul`, Greek, Japanese, emoji with a skin tone, a combining accent, a BOM; one in five is two of them joined | accented and CJK text, a family emoji, a no-break space, dotless `ı`, `²½①`, Roman numerals, a letter outside the BMP, Devanagari and Arabic-Indic digits |
| `number` | 0, ±1, 2, 3, 10, 0.5, -2.5, 42, 100, 1000, 1e6, 2^31, 2^53, and `-0`, `NaN`, `±Infinity` (4 picks in 18) | -7.5, 0.1, 0.30000000000000004, 1e21, 1e-7, the smallest and largest doubles, `-0` |
| integer types (other languages) | 0, ±1, 2, 7, 42, ±100, 255, the `i32` edges, `i64::MAX` | -7, 2^31, -2^31-1, 2^53+1, the `i64` edges |
| `boolean` | `true` or `false` | none |
| `T[]`, `readonly T[]` | 0 to 3 items of `T` | `[]`, and for strings and numbers a list that tests order (`["b", "a", "B", "é", "10", "9", "a"]`) |
| `T \| undefined`, `x?: T`, a default | `undefined` about one time in four, else `T`; trailing `undefined` arguments are sometimes left out | `undefined` and the traps of `T` |
| `'a' \| 'b'` | a literal 85% of the time, any generated string otherwise | |
| `bigint` | 12 values around 2^53, 2^64 and 2^100, both signs | |
| `Date` | 1970-01-01, 1969-07-20, 2024-02-29, a time with milliseconds, an invalid date | |
| `Map`, `Set` | 0 to 3 entries, keys distinct | |
| an object type, `Record<string, T>` | each property from its type (an optional one left out one time in four); an index signature gets 0 to 3 keys from `a`, `nav`, `2`, `10`, `ünï`, `😀`, `a.b` | |
| a structured type other than `Date`, `Map`, `Set` | 15% of calls pass a value of the wrong shape (`null`, `0`, `"x"`, `[]`, `{}`), so error paths are recorded | |
| `any`, `unknown`, no type | `null`, `true`, `0`, `"x"`, `[]`, `{}`, small nested objects | an object with tricky key order, numbers beyond 2^53 |

When a function takes two or more strings, half its calls replace one with a slice of another
(sometimes upper-cased), so a search finds something. Named types resolve from the file and the
files it imports; an `interface` is drawn without what it `extends`; nesting stops at depth 6.

**`fuzz`** draws from the same generator with a new seed each round (no traps, no `--inputs`),
plus the inputs around constants, also those of `src/port.rs`, or
from your own program with `fuzz --generator <command>`, which prints `--inputs` lines.
**`gate`'s held-out step** draws fresh calls from the built-in generator (calls that do not fit the
declared types are left out), inputs around the constants of the original and of `src/port.rs`
(or every call of a small declared domain), plus recorded calls with one argument changed: a character of a
string replaced, a number's sign flipped, a boolean negated, list items swapped, removed or added.
A parameter whose type holds a string literal is never changed. It has no `--generator`: the
declared types are its domain.

**Keep real people out of your inputs.** `cases.jsonl` is meant to be committed and holds every
input as given. `record` warns when the inputs you supplied hold what looks like an email address, a
card number, a private key or an access key, by kind and number of cases and never by value. It
looks for those four only, so no warning is no proof that there is nothing. Use made-up values, with
addresses at `example.com`, and record again.

**Narrow the domain in the types.** A `string` parameter that reaches `new RegExp` or a parser gets
emoji, separators and half-strings, and the port must then match the original's parser on all of
them (the maskito port re-created V8's regex parser this way). Where the real domain is smaller,
declare it: a string-literal union (`mode: 'dd/mm/yyyy' | 'mm/dd/yyyy'`), or a small object type in
an adapter. Then add real data with `record --inputs`, and more of it with `fuzz --generator`.

## Inputs for conditions no input reached

A mistake in a port shows only on an input that gets to it. A line can count as covered while half
of it never ran: in `if (amount > 500000 && amount % 9973 === 5) throw ...` the line runs on every
call and the `throw` on almost none.

For TS/JS and Python, `record` looks below the line. It runs the inputs above once more on copies of
the unit's files that note what each condition did: each side of `&&`, `||`, `and` and `or`, each
`case`, `default`, `catch` and `except`. For an outcome that fewer than three inputs gave, it takes
the inputs that came closest and changes them with what the condition compared: the other side's
value and its neighbours, the prefix or suffix, a text the regular expression accepts, an item of
the set or the list, the length, the value of another argument. It also tries the source's
constants and small changes. An input that gives a rare outcome is recorded, marked
`"from": {"source": "search"}`. The recording itself is still made by your original file. The
copies are only used to choose.

`record` then prints what is left, with its place, and keeps the list in `recorded-from.json`
(`reach`):

```
conditions: the recorded inputs reached 7 of 8 outcomes of the original's conditions; a search tried 480 more inputs and kept 6
not reached by any recorded input, so no port is compared there (add an input with `record --inputs`):
  src/half.ts:2:16 `n < 2` was never true
```

In `reach`, `unreached` lists the conditions that went one way only and the branches that never
ran, and `never_evaluated` the conditions no recorded input got to at all.

The condition is copied from the source without its comments. A text in it is shown only when it has
at most three characters or is made of plain words (`not-found`, `--dry-run`). Every other text is
shown as `[hidden]`, and so is every text compared with a name such as `password` or `token`, and a
regular expression that holds 20 letters and digits in a row. A password made of plain words under
another name is still shown. The place is always there, so you can look it up.

Some of these can never happen (a check for a wrong type, for example). The tool cannot tell, so it
names them. Reaching every outcome is not a proof either. A port can still be wrong when two
outcomes come together (the search looks for each one alone), for one value among those that take
the same way, or somewhere the original has no condition.

- The same source and the same options give the same inputs on every run, unless the search runs out
  of time, and then the output says so. It stops after 12 rounds, 6,000 inputs, or
  `RUST_ANYTHING_SEARCH_TIME` seconds (20 by default, 0 turns it off).
- A text from the source becomes an input, alone or inside a list or an object, only in a unit that
  just computes. In a unit that imports
  a package, or reaches files, the network or processes, a text could be a path or a command.
- An original that directly changes files, uses the network or starts programs is not searched, because
  an extra run could change what the recording sees. Its conditions are listed as unknown.
- Keyword-only arguments, and parameters with a list of values in `domain`, keep their values. With
  `--count 0` or a domain generator nothing is added and the conditions are still counted.
- A file that could not be read or did not parse, or whose copy did not run, is listed as unknown. So
  is a Python condition whose value decides its own truth (`__bool__`, `__len__`) where the original
  does not ask for it: asking could change the answer.

## What `record --messages` costs

Without it, a thrown error matches on its class only (`TypeError`), and the verdict says how many
recorded errors were checked that way. With it, the message must match too, in `diff`, `fuzz` and
`gate`, for every recorded and held-out error.

- Use it when callers read the message: shown to users, parsed, or part of the API.
- Its cost: every generated input on which the original throws now needs the same text from the
  port. Many such throws come from the runtime, not the library (V8's `Invalid regular expression`
  `SyntaxError`, `JSON.parse` positions), so the port must copy the engine's wording on inputs no
  caller sends. On maskito, 946 of 2,630 generated calls threw, many of them V8 regex errors.
- Narrow the domain first (above), then decide. `record --no-messages` goes back to classes only;
  it loosens the verdict, so only the user decides it.
- Go and Swift compare an error's text without the flag: a Go error has no class, and a Swift
  error's text is its enum case. There `record --no-messages` is the way out when no caller reads
  the text: a Go error then matches any error for the same case (a recorded sentinel still has to
  be the same one), a Swift error matches on its type and enum case.

## How values are encoded

A recording (`cases.jsonl`) holds one call per line: `{"fn", "args", "ok": result}` or
`{"fn", "args", "error": message, "error_type": class}`, with `args_after`, `stdout` and
`"post": true` when the call changed an argument or printed. Values JSON cannot hold are
one-key objects (markers), in arguments and results alike:

| Value | In the recording |
| --- | --- |
| `undefined` | `{"$undefined": true}` |
| `NaN`, `Infinity`, `-Infinity`, `-0` | `{"$num": "NaN"}`, `{"$num": "-0"}`, ... |
| BigInt | `{"$bigint": "123"}` |
| a string with a lone surrogate | `{"$utf16": [code units]}` |
| `Date` | `{"$date": "2024-02-29T12:00:00.000Z"}`, or `"Invalid"` |
| `Map`, `Set` | `{"$map": [[key, value], ...]}`, `{"$set": [...]}`, in insertion order |
| `Uint8Array`, `Buffer`, other typed arrays | `{"$bytes": [...]}`, `{"$buffer": [...]}`, `{"$typed": {"kind", "values"}}` |
| an object that looks like a marker | `{"$object": {...}}` |
| results only: a function, symbol, cycle, `RegExp`, `Error` | `{"$function": name}`, `{"$symbol": ..}`, `{"$cycle": true}`, `{"$regexp": "/a/g"}`, `{"$error": message}` |
| Python and Ruby integers beyond 64 bits | `{"$int": "digits"}` |
| a Python `pathlib` path | `{"$path": "..."}` |

Object keys keep their order. A typed port parameter gets a plain Rust value (`undefined` is
`None`, `NaN` is `f64::NAN`); a `serde_json::Value` parameter or result carries the markers as
written above, and `src/js.rs` has helpers for them (`js::undefined()`, `js::is_undefined`,
`js::utf16_string`). `record --inputs` and `fuzz --generator` lines use the same markers.
