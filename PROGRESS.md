# Oxidise · 23 December 2026

## Working tree
The existing desktop project is the working copy. It has no Git metadata. Before editing, all 80 non-cache entries matched the original desktop ZIP. Production Oxy.json and Oxy-Sprites.png matched the supplied Oxy-Pack.zip. Neither archive was modified. The original cli and crate names remain oxidize. No deployment, external source submission or push took place.

## Changes
- Extended the RustPython AST checks, typed representation, Rust emitter and bounded predictor in crates/oxidize-core. See analysis/operators.rs for coercion, comparisons and numeric decisions. Native typed maps retain known key order for display and use the last value for repeated keys. Mixed values still need a tagged representation.
- Added Unicode indexing and slicing, list concatenation, straight-line integer list aliases and indexed writes, short circuit and operand returns, floor division, power, bitwise operations, tuple assignment, membership, multiple comprehension filters, stepped ranges, nested loop else and limited recursion. README tracks boundaries. Integer-vs-float comparisons preserve large integers by comparing integer and fractional parts separately.
- Added error codes and severity to the CLI/JSON workflow, more actionable messages, related lesson links and diagnostics for imports, classes and exceptions. Existing single-insertion syntax repairs are retained.
- Added 10 reviewed example files, expanded tests/verify.mjs and regenerated playground/src/verified.json. tests/differential.py compares Python, formatted and compiled Rust, and predictions on deterministic cases. Rust tests now assert positive support where old tests required rejection, with replacement negative cases.
- Playground opens on Borrowing a list. My draft is separate. The hash route #/learn/borrowing opens one searchable curriculum. See playground/src/ui/Learn.tsx, topics.ts and learn.css. Each topic has paired source, recorded output, an exercise, a Rust Book link and an editor action. Completion uses local storage. Verified 14 distinct chapter URLs.
- Oxy uses the approved 30 animations. Added inactivity, sleep/wake, five-tap Easter egg, learning, compiler, success and mismatch triggers, plus timing and priority checks. No new pixel art or walking/running strips were created.
- Compile middleware resolves the trusted CLI relative to its module. Public deployment still requires an isolated build service. Keep Vite on localhost.

## Verification
- Rust formatting, workspace check, strict Clippy and 19 Rust integration tests passed. The baseline had 13 tests and 9 paired examples.
- 19 digest-pinned examples passed Python, compiled Rust and predicted stdout. Nine additional differential programs passed including 64 seeded signed arithmetic pairs. The test runner uses the direct Python 3.11.18 path in README on this computer.
- Release Wasm, native CLI, TypeScript and Vite production build succeeded. Vite warns about the large Monaco chunk.
- Offline verification passed for all 19 Wasm/CLI examples, edits and recovery, 30 Oxy IDs and 276 frame coordinates and timings, compiler digests and five Python/Rust WASI execution pairs. All 19 React lesson pages and the three borrowing views rendered with Monaco and canvas stubbed. This does not verify the browser layout.
- Playwright discovered 14 tests. The sandbox denied loopback client access with EACCES even in a same-process HTTP probe. The preview suite stalled and was stopped. A direct Edge launch exited during startup with a Crashpad pipe error. Desktop and iPhone touch layout, Monaco behavior, animations, clipboard and downloads need a real browser rerun. Run the README verification commands after reconnecting to an environment that permits localhost and Edge.


## Start here in the next Codex session

Work in C:\Users\Niwssa\Desktop\Oxidise Transpiler or extract the latest source archive to a fresh folder. This document describes the work and does not contain the implementation. The original 303 MB archive predates the changes above. Use this working folder or its latest snapshot to resume. Read AGENTS.md, InstantAgents.md, README.md and this file. Check for newer user directions and preserve local edits. Use the original Oxy sheet. Do not replace existing source with the initial archive.

The goal is to learn Rust by writing Python. Prefer native standard-library Rust. Show a specific explanation when exact translation cannot be established. Never use an embedded Python interpreter in generated Rust. Keep local translation deterministic. Do not publish, push, send source to third parties or expose a development compilation service publicly.

### What to do first
1. Check the latest checkpoint below and rerun the verification commands. Record tool errors separately from compiler errors. Treat an unchecked item as open, even if its syntax parses.
2. Pick a coherent feature from the queue. Add both success and rejection cases. Modify analysis, IR, emission and prediction together. Test the CLI and Wasm on the same source and compare real execution for fixed reviewed programs.
3. Preserve single evaluation, left-to-right ordering, short circuit, scope, mutation, aliasing and ownership. Never change an expected answer to conceal a regression. Reject an unsupported form at its original Python span.
4. Refresh recorded lesson evidence only after both programs pass. Rebuild Wasm and the production client. Record the new results and remaining limits here before handing off.

### What lives where

| Path | Responsibility |
| --- | --- |
| crates/oxidize-core/src/lib.rs and hints.rs | Parser boundary, input limits, syntax errors and safe repair suggestions |
| analysis.rs and analysis/ | Names and ownership, types, control flow, functions, comparisons and operators |
| model.rs | Typed expression, action and function forms, diagnostics, mappings and memory events |
| emit.rs and emit/ | Rust code, demand-driven helpers, teaching text and source spans |
| predict.rs and predict/walk.rs | Bounded evaluation of the checked program. A missing prediction is preferable to an invented answer |
| crates/oxidize-cli, crates/oxidize-wasm | Native CLI, JSON and the browser ABI sharing the same core |
| playground/src/main.tsx, editor/, engine/ | Editor sessions, split panes, linked selection, error lens, debouncing and worker replies |
| playground/src/ui/ | Learn.tsx, topics.ts, Memory, Tests, Output, controls and file export |
| playground/src/oxy/ and playground/public/oxy/ | Clip priority, drag, scaling, ambient timers, original Oxy.json and Oxy-Sprites.png |
| playground/server/compile.mjs and playground/src/run/ | Same-origin compilation, source digest check and isolated browser guest workers |
| examples/, tests/, crates/oxidize-core/tests/, playground/spec/ | Trusted lesson sources, paired execution, negative tests and browser scenarios |

## Compatibility and outstanding work

The target is Python 3.12 syntax through RustPython Parser 0.4. The current engine supports a subset. Passing examples establish agreement only for those inputs. See the latest checkpoint for changes since the baseline.

### Priority 1 · Correctness and common Python

- [ ] **Function calls.** Positional parameters, narrow recursion and some calls between functions work. Add immutable defaults, keyword binding, positional-only and keyword-only arguments. Preserve source evaluation order when keywords reorder parameters. Reject duplicates, missing and unknown names with the offending span. Mutable defaults persist across Python calls and need explicit state. Add variadic arguments and dictionary expansion only after typing and order are addressed.
- [ ] **Built-ins.** The baseline covers print, len, sum, range, input and int(text). Extend abs, min, max, sorted, reversed, all, any, conversions, enumerate, zip, map, filter and round. Test empty collections, ties, boolean coercion, Unicode, exhaustion and laziness. Avoid changes to the input list during sorted.
- [ ] **Strings.** Unicode indexing, length, basic interpolation, repeat and stepped slices work. Add common methods, split and join, format flags, escaping and Python representation. Test multibyte scalars, empty patterns, negative bounds and expressions creating temporary strings. Keep literals borrowed. Own storage that escapes a temporary or must be mutated.
- [ ] **Lists and iterables.** Integer vectors and mixed scalar lists, append, index writes, concatenation and filtered single-generator comprehensions work. Add insert, extend, pop, remove, sort, reverse, count, index, copy, slice assignment, deletion, repetition and multi-generator comprehensions. Test alias mutation, iteration invalidation, negative indices and independent slices.
- [ ] **Dictionaries.** Homogeneous string-key literals use typed HashMap. Printing follows first insertion order. Mixed scalar dictionaries keep a tagged representation. Add get with defaults, insertion, update, deletion, keys, values, items, iteration, comprehensions and other safe key types. Track ordering across overwrites and reinsertions. Test missing keys, duplicate values with side effects and dynamic strings stored beyond their creating statement.
- [ ] **Tuples and nested containers.** Numeric and boolean parallel assignment and swaps work. General tuple values, indexing, nested destructuring, starred targets, structural records and nested collections need recursive type information. Distinguish nested independent storage from repeated references to one inner list.
- [ ] **Sets.** Add set literals, set(), frozenset, membership, deduplication, operations, comprehensions and hashability checks. Use HashSet when ordering is unobservable. Avoid promising a particular printed order.
- [ ] **Numbers and operators.** i64, f64, bool arithmetic, comparisons, integer floor/remainder, nonnegative integer powers and basic bitwise operations work. Add overflow handling, arbitrary precision, negative exponent semantics, shifts, complex numbers, bytes, None, identity and mixed operand returns. Test i64 boundaries, signs, zeros, large float comparisons, NaN and Python formatting. Document any dependency for big integers.
- [ ] **Binding and flow analysis.** Track variables assigned on all live branches and loop exits. Preserve existing loop targets on empty ranges. Add general early return paths, match/case guards and destructuring, pass, del, global and nonlocal. Detect uninitialized and potentially moved references. Distinguish shadowing from mutation through a reference.
- [ ] **Ownership.** Straight-line integer list aliases share one Rust owner. Handle alias rebindings, borrowed returns, dynamic string lifetimes, mutations through functions and conditional ownership changes. Prefer slices for reads and &mut for exclusive writes. Use shared ownership only when observable aliasing requires it. Avoid cloning to suppress borrow errors.

### Priority 2 · Larger programs

- [ ] **Functions and inference.** Infer unannotated parameters from compatible call sites instead of defaulting to integers. Resolve nested functions, recursion across calls, closures, lambdas, higher-order functions and decorators. Infer return types across all exits. Enforce depth and work budgets on cyclic programs.
- [ ] **Classes and objects.** Begin with typed fields from __init__, constructors, field access and instance methods. Emit a Rust struct and impl with self, &self or &mut self as appropriate. Test two independent instances. Then handle static/class methods, properties, inheritance, traits, polymorphism, dataclass-like structures and special methods.
- [ ] **Exceptions and cleanup.** Add assert, raise, try/except/else/finally and context managers. Map recoverable errors to Result and missing values to Option. Preserve cleanup on return, break and failure. Distinguish compilation errors from runtime failures and compare stderr and exit status.
- [ ] **Generators and async.** Model suspended state, lazy iteration, yield, yield from, generator expressions and exhaustion. Add async/await, async iterators and concurrency only with explicit runtime support. Do not materialize infinite iterators.
- [ ] **Modules and I/O.** Imports currently diagnose unsupported modules. Keep them outside general equivalence promises. Classify standard-library, local and third-party imports, document verified Rust alternatives and emit dependencies only when needed. Add multi-file resolution and file I/O with isolated fixtures. Never grant arbitrary browser code access to host files.
- [ ] **Dynamic behavior.** Document why eval, exec, reflection, monkey patching and metaclasses can lack a static equivalent. Prefer precise rejection with a concrete restructuring suggestion over misleading translation.

### Priority 3 · Rust quality, diagnostics and learning

- [ ] **Idiomatic generation.** Eliminate unused helpers, simplify noisy casts and unnecessary temporaries, select &str or String by lifetime, use idiomatic collections and iterators, and add a manifest for crate-dependent output. Verify native and Wasm spans after any formatting. Do not require a native formatter for browser translation.
- [ ] **Diagnostics.** Keep stable codes, severity and UTF-16 spans. Add specific reasons, suggested alternatives, links to relevant lessons and Rust compiler error mapping. Add multiple independent diagnostics without cascading errors. Only offer automatic repairs that can be verified. Existing fixes cover unambiguous missing colons and closing delimiters.
- [ ] **Learn Rust.** Keep a unified searchable topic route. Add arrays, true tuples, sets, structs, enums with match, generics, traits, lifetimes, Copy/Clone, Option, Result, error propagation, modules, Cargo dependencies, testing, debugging, documentation, smart pointers, shared ownership, interior mutability, threads, channels, async and performance. Each topic needs a runnable Python/Rust comparison, conceptual differences, a pitfall, a practice problem, expected answer, relevant diagnostic and verified official reference. Label material beyond current translation support.
- [ ] **Exercises.** Add editable challenges, public sample tests, graded output comparisons, hints, progress and a reset action. Only report a match after both programs actually ran. Keep lesson editing independent from the Python draft.
- [ ] **Memory.** Preserve the three list-borrowing steps and current simple moves and exclusive borrows. Extend to aliases, branching, stack frames, lifetimes, reallocation, drops and borrow conflicts. Drive diagrams from analysis events. Use labels, line styles and colors. Mark capacity estimates as illustrative and never invent addresses.

### Priority 4 · Oxy, user experience and release

- [x] Preserve the original 768 × 1440 sprite sheet with 30 clip IDs and 276 active 48 × 48 frames. Preserve the chunky minotaur, deliberately misaligned pupils, serpent tail, fixed (24, 42) anchor and original palette.
- [x] Connect additional existing clips to idle thinking, sleep/wake, compilation, success, mismatch, learning and five-tap Easter egg events. These are additional triggers, not new drawings.
- [ ] **New animation art.** Draw and preview fresh frames for blinking, looking around, walking, running, jumping, falling, alternate landings, reading, debugging, forging and celebrations. Add independent tail reactions. Keep existing files unchanged until new artwork is approved. Use a separate sheet/manifest for additions, test transparency and anchor alignment, and inspect the last frame and return to idle. Do not use CSS rotation to simulate new poses.
- [ ] **Browser and mobile.** Run Playwright desktop and 390 × 844 touch cases. Inspect editor alignment, keyboard controls, clipboard, line linking, stale Rust after errors, code editing and undo, scrolling, mobile tabs, drawer resizing, file import/export, reduced motion and draft recovery. Test memory and navigation after edits. The previous sandbox could not open loopback connections.
- [ ] **Sharing and benchmarks.** Share currently copies Python. Add explicit opt-in local URL fragments with size and privacy warnings, safe decoding, and a separate open action. Benchmark translation separately from compilation and execution. Show measured warmup, sample count and units. Do not invent performance figures.
- [ ] **Tools.** Keep the CLI and local file conversion. Add watch mode, batch conversion, VS Code extension with linked spans and diagnostics, then consider an LSP. Reuse the same core for every client.
- [ ] **Deployment.** Static hosting supports local Wasm translation. Run needs the same-origin compile service. Before any public use, isolate compilers, restrict filesystem access, network, privileges, process count, memory, CPU and time, clean up workers and rate-limit requests. Keep credentials out of generated code. Do not deploy without a separate request.

## Repeatable verification on this PC

Run from the project root in PowerShell. The Windows Store Python alias was unusable here. Use the installed interpreter below or substitute your actual Python path on another PC. See README.md for a new machine.

~~~powershell
$env:PYTHON = "$HOME\AppData\Roaming\uv\python\cpython-3.11.18-windows-x86_64-none\python.exe"
$env:PYTHONIOENCODING = "utf-8"
cargo fmt --all --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --locked -p oxidize
& $env:PYTHON tests/differential.py
node tests/verify.mjs
npm.cmd --prefix playground run build
npm.cmd --prefix playground run test:offline
npm.cmd --prefix playground test
npm.cmd --prefix playground run dev -- --host 127.0.0.1
~~~

Run each check separately and investigate failures. Do not run arbitrary submitted code as native tests. New trusted examples need reviewed digests, expected stdout and a matching topic. Preserve the borrowing fixture, including Python line 5 to Rust line 7, sum 50 changing to 55, renames, blank lines, incomplete input and recovery. A prediction is not proof of execution.

## Latest checkpoint

The expanded backlog was written before the next implementation pass. Update this section with verified changes and remaining work.
