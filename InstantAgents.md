# AGENTS.md — Oxidise

## 1. Mission and product vision
Oxidise is a Python-to-Rust source-to-source transpiler and an interactive Rust learning platform. Its owner understands Python well and is learning Rust for the first time. The ultimate experience is to write an entire Python program and see its equivalent, readable, runnable Rust implementation, learning Rust through comparison rather than merely translating isolated snippets.

Aim for comprehensive Python language support, not a toy subset or a collection of hardcoded examples. Imports and external modules are an explicit qualification: equivalent Rust libraries may not exist. Full equivalence for arbitrary dynamic Python is an aspirational goal, not a claim of current compatibility. Never misrepresent coverage.

Long-term goals: a technically credible portfolio project, a maintainable transpiler, and a publicly deployable web application useful to other Python developers learning Rust.

## 2. Starting point and mandatory repository inspection
The owner will attach the existing Oxidise project archive (ZIP or 7z). Extract it safely and inspect its actual contents before changing anything. The original Windows project directory was `C:\Users\Niwssa\Desktop\Oxidise Transpiler`. Do not assume access to that path in a remote environment.

- Read existing README, AGENTS files, manifests, source, tests, UI routes, assets and build/deployment instructions. Treat the actual repository as the source of truth for implementation details.
- Identify parser, semantic analysis, type inference, intermediate representation (if present), Rust emitter, runtime helpers, WASM/CLI interfaces, frontend, execution service and Oxy assets. Prior discussion indicates Rust core and TypeScript/React frontend with WASM integration; verify these against the archive.
- Establish a baseline: build, run existing tests, record failures, inspect existing example output and capture UI behavior. Do not claim tests passed unless actually run.
- Extend the existing project in place; do not rebuild from scratch, remove working features, replace approved visual assets, or silently change public interfaces. Preserve existing changes and avoid destructive Git operations.
- Ignore dependency caches and generated build artifacts when inspecting source. Do not commit secrets or local environment files.
- If archive extraction, toolchain, dependencies or execution are blocked, report the exact blocker and what remains unverified.

## 3. Non-negotiable code-generation philosophy
**Native Rust first, semantic correctness always.** Generate Rust that a human Rust developer would recognize and want to learn from. Prefer the standard library, native types, collections, traits, iterators, pattern matching, structs, enums, Option and Result where appropriate. Prefer readable names and formatting; use rustfmt where available.

Do not indiscriminately emit PyDict, PyValue, generic Python object wrappers or a Python interpreter disguised as Rust. Do not simply embed Python or call CPython to pretend a translation succeeded. Use type inference and semantic analysis to choose the most idiomatic correct representation. Use borrowed strings or owned String according to actual ownership and mutation requirements; String::from is not mandatory when &str is sufficient.

Decision order:
1. Native Rust construct with equivalent behavior.
2. Idiomatic alternative Rust implementation with a concise explanation of the difference.
3. A narrowly scoped helper or well-justified Rust crate when needed to preserve semantics; explain why and emit only what is used.
4. A precise unsupported-feature diagnostic when correct translation is not yet possible. Never silently emit invalid or behaviorally incorrect Rust.

The default output should be standalone and compile with rustc where practical. If crates are necessary, provide a Cargo.toml and exact build instructions. Distinguish dependency-free output from crate-dependent output. Keep explanatory notes separate from the code where possible. Do not optimize away observable side effects or change evaluation order, exceptions, mutation or aliasing just to produce prettier code.

### Dictionary specialization (specific existing concern)
The observed current output wraps even homogeneous dictionaries in a vector-backed PyDict with PyValue variants Text, Int, Float and Bool, plus Display, Debug, get and len implementations. The owner wants native Rust rather than these unnecessary wrappers.
- Infer key and value types across construction and subsequent uses. For homogeneous dictionaries, use typed native collections wherever correct, e.g. HashMap<&str, i64> or HashMap<String, i64> depending on ownership.
- Python dict preserves insertion order; HashMap does not. If iteration, printing or order is observable, choose a suitable ordered representation (e.g. IndexMap with declared dependency, or a typed ordered vector when appropriate). Do not substitute BTreeMap and assume sorted order equals insertion order.
- Mixed-value dictionaries may require a purpose-specific enum, struct when the shape and usage justify it, or a minimal compatibility representation. Explain why. Avoid a universal dynamic wrapper when static analysis can do better.
- Preserve duplicate-key last-value-wins behavior, missing-key behavior, mutation and aliasing when supported. Eliminate unused helpers.

Example target for lookup-only homogeneous dictionaries:
```python
scores = {"Ashwin": 95, "Alex": 82, "Sam": 76}
print(scores["Ashwin"])
```
```rust
use std::collections::HashMap;
fn main() {
    let scores = HashMap::from([("Ashwin", 95i64), ("Alex", 82i64), ("Sam", 76i64)]);
    println!("{}", scores["Ashwin"]);
}
```
This is illustrative, not a required exact output string.

## 4. Language coverage roadmap
Implement general language features, not special cases matching examples. Establish a documented Python version target based on the parser and toolchain; propose it explicitly if none exists. Track supported, partial, unsupported and unverified features separately.

Cover progressively:
- Lexical and syntactic constructs, literals, annotations, scopes, binding, assignment, augmented assignment, unpacking, destructuring, global/nonlocal and deletion.
- Integers (including Python arbitrary precision and overflow differences), floats, complex, bool, None, strings, bytes and Unicode; numeric coercion, truthiness, equality and identity.
- Arithmetic, floor division, modulo, exponentiation, bitwise operators, comparisons, chained comparisons, membership and short-circuit operators (including Python's operand-returning and/or semantics).
- Lists, tuples, dicts, sets, nested and heterogeneous collections; indexing, slicing, negative indices, mutation, methods, comprehensions, iteration, order, references and aliasing.
- if/elif/else, while, for, range with all forms, break, continue, loop-else, match/case and loop-variable scope.
- Functions, recursion, inference across calls, return types, default/keyword/variadic arguments, lambdas, closures, higher-order functions, decorators.
- Classes, constructors, attributes, methods, inheritance, properties, class/static methods, dataclass-like patterns, polymorphism and special methods.
- Exceptions, try/except/else/finally, raise, assertions, context managers and resource cleanup.
- Iterators, generators, yield, async/await and concurrency, where meaningful Rust equivalents exist.
- Python built-ins and common standard-library functionality; file I/O and other side effects with appropriate execution safeguards.
- Advanced dynamic features such as reflection, eval/exec, monkey patching and metaclasses: assess feasibility, document semantic constraints and avoid claiming full native translation where impossible.

### Imports and modules
Do not promise universal Python package compatibility. Classify imports as standard-library mappings, local modules, third-party packages with Rust equivalents, or unsupported/unknown. Prefer std; otherwise use vetted crates and show dependency declarations and API differences. Never invent a crate or assume an equivalent API exists. For unsupported imports, identify the module/symbol, explain the limitation and suggest a verified alternative when possible. Do not silently remove imports. Treat multi-file project support as a later architectural milestone unless already implemented.

## 5. Known regression cases from owner testing
These are owner-reported observations from the prior build, not newly executed tests. Reproduce them against the attached repository. Passing means generated Rust compiles and its observable behavior matches Python, not merely that the transpiler returns text.

| Case | Python example / expected behavior | Reported status |
|---|---|---|
| Floor division | -7 // 3 = -3; 7 // -3 = -3 | Unsupported |
| Chained comparisons | 10 < x < 20 | Unsupported |
| Cross-type reassignment | x=42; x='Oxidise'; x=3.14 | Rejected; same-type numeric/bool reassignment restriction reported |
| Slicing | word[::-1], word[::2], word[-3:] | Rejected |
| Range step | range(10,-1,-2) gives 10,8,6,4,2,0 | Unsupported; only one/two argument forms reported |
| Loop else | for i in range(5): ... else: ... | Failed |
| Negative modulo | -7 % 3 = 2 | Passed |
| Variable swapping | temp=a; a=b; b=temp | Passed |
| Unicode length | len('🐍🦀') = 2 | Passed |
| Short circuit | x=0; x != 0 and 10/x > 2 | Rejected with same-scalar-type comparison diagnostic; short circuit itself not isolated |
| Loop variable persistence | x=100; for x in range(3): print(x); then print(x) gives 2 | Failed |
| Boolean arithmetic | True+True=2; False+5=5; True*10=10 | Failed |
| Mixed numeric comparison | 10 == 10.0 is True | Failed |
| Recursion | factorial(5)=120 | Failed |
| Truthiness | if 5; if not 0 | Failed |
| String repetition | 'Rust'*3 = 'RustRustRust' | Latest group reported not working; verify individually |
| List concatenation | [1,2,3]+[4,5,6] | Latest group reported not working; verify individually |
| List aliasing | a=[10,20,30]; b=a; b[0]=99; print(a) | Latest group reported not working; verify individually |
| Exponentiation | 2**10=1024 | Latest group reported not working; verify individually |
| Unicode indexing | '🐍🦀'[0] = '🐍' | Latest group reported not working; verify individually |
| Duplicate dict keys | {'x':10,'x':20}['x'] = 20 | Latest group reported not working; verify individually |
| Negative list indexing | [10,20,30,40][-1] = 40 | Unconfirmed |
| Short circuit isolation | x=0; x != 0 and 10.0/x > 2.0 | Unconfirmed; also test pure same-type boolean expressions |
| Homogeneous dict specialization | string keys and all int or all string values | Transpiles but unnecessarily emits PyDict/PyValue |

Do not treat this deliberately difficult sample as an overall compatibility percentage. Add positive, negative, boundary, interaction and randomized/property tests beyond this list.

## 6. Compiler architecture and engineering
Prefer extending the existing architecture over introducing a new one unnecessarily. Where needed, separate parsing, semantic analysis, type/flow inference, lowering, Rust emission, diagnostics and formatting. Maintain source spans through transformations. Infer types across control flow and function calls; use liveness and escape/alias analysis to choose ownership, borrowing, shadowing or shared state. Preserve Python evaluation order, single evaluation of chained-comparison operands, and lazy boolean evaluation. Handle numeric and Unicode differences deliberately.

Avoid regex-based source rewriting and hardcoded source patterns. Build reusable lowering rules and helper dependency tracking. Keep generated code deterministic and easy to read. Document trade-offs and use focused modules rather than a monolithic emitter. Do not introduce major dependencies without explaining why.

## 7. Educational diagnostics
Provide detailed, actionable errors, not generic 'unsupported' messages. Every diagnostic should ideally include a stable code, severity, source line/column/span, highlighted expression, what happened, why Python and Rust differ, whether the limitation belongs to Oxidise or Rust, a concrete alternative or fix, and a relevant Learn Rust topic/official documentation link.

Distinguish syntax errors, unsupported features, type inference failures, semantic incompatibilities, dependency issues, Rust compilation errors and runtime errors. Preserve compiler messages where useful and map them back to Python source when possible. Offer suggestions without silently modifying the user's input. If translation is possible but requires a non-obvious alternative, show an educational note rather than a misleading error. Do not claim Rust cannot implement a feature merely because Oxidise has not implemented it yet.

## 8. Dedicated Learn Rust experience
Replace the current Learn Rust tab content with a dedicated navigable page/route. Users select topics from a structured curriculum, with search or filtering if useful. Merge existing Cases and Concepts into ONE topic system, not separate redundant sections. Preserve existing useful content while expanding it substantially.

Every topic should contain: clear beginner-friendly explanation, equivalent runnable Python and Rust snippets, line-by-line or conceptual differences, practical cases, common pitfalls, exercises with expected results, relevant diagnostics, and an action to open the example in the transpiler. Label examples that exceed current transpiler support rather than pretending they work. Link to the appropriate specific chapter/section of the official Rust Book (https://doc.rust-lang.org/book/), or official Rust documentation when the Book does not cover the topic. Verify links before shipping.

Curriculum (expand beyond these):
- Getting started: installation via rustup, Windows prerequisites (MSVC build tools when needed), macOS/Linux guidance, rustc/cargo version checks, updating Rust, cargo new/run/build/test/check/fmt/clippy, Hello World, project structure and troubleshooting. Recommend VS Code + rust-analyzer and RustRover with accurate licensing notes; mention other suitable editors optionally.
- Variables, mutability, shadowing, constants, scalar types, type inference, conversions, numeric semantics.
- Strings, &str vs String, Unicode, formatting, slices, arrays, tuples, vectors, maps, sets.
- Conditions, loops, pattern matching, ranges, iterators, comprehensions versus iterator chains.
- Functions, closures, recursion, generics, traits, structs, enums and Python OOP equivalents.
- Ownership, borrowing, references, lifetimes, moves, Copy/Clone, shared ownership, interior mutability.
- Option, Result, error propagation, panic, exception alternatives and resource management.
- Modules, crates, Cargo dependencies, visibility, testing, debugging, documentation.
- Smart pointers, concurrency, threads, async, channels, performance and idiomatic design.

Use the existing visual identity, accessible navigation, responsive layouts, readable code panels and keyboard-friendly controls. Provide navigation back to the transpiler without losing editor contents. Avoid turning the learning page into an unstructured wall of text.

## 9. Oxy mascot and animation expansion
Preserve the approved Oxy identity and existing working animations. Prior design context: chunky 8-bit Python/Rust hybrid, blue/yellow serpent elements intertwined with orange Ferris-like crab body, oversized claws, stubby legs, deliberately goofy misaligned pupils. Inspect the actual approved sprites in the archive; they override descriptive assumptions. Do not redesign Oxy or replace it with generic emoji, thin pixel art or CSS-only approximations.

Inventory existing sprite sheets, frame dimensions, timing, transparency, anchors and animation states. Expand the library considerably with coherent, frame-based animations: varied idle poses, blinking, looking around, walking/running, jumping, falling/landing, dragging/release, thinking, parsing, blacksmith forging/compiling, successful translation, celebration, warning/confusion, error reaction, debugging with magnifying glass, reading/studying in Learn Rust, sleeping/waking, and occasional rare Easter eggs. These are suggested additions; preserve approved behavior and choose exact frames based on assets and owner feedback.

Tie animations to real application states, with priorities, transitions, cancellation and idle recovery. Prevent overlapping animations, jitter, inconsistent sprite scaling and frame clipping. Respect reduced-motion preferences, mobile performance and accessibility. Keep mascot decorative interactions from blocking editor controls. If new art cannot be generated in the environment, implement the animation infrastructure and clearly identify missing assets; do not claim placeholder sprites are final approved art. Show previews of significant visual changes before treating them as approved.

## 10. Web application and deployment
Keep existing editor, transpile/compile/run controls, output, examples, themes and functionality unless changes are explicitly justified. Improve readability of side-by-side Python/Rust code, copy/export, diagnostics and learning navigation. Support mobile and desktop without sacrificing the code editor experience.

Prepare for public deployment, but do not deploy or publish without explicit authorization. Inspect the existing hosting setup and propose a suitable deployment architecture. A static frontend/WASM transpiler may be hosted separately from any compilation/execution service. Do not assume a static host can safely execute arbitrary Rust or Python.

If executing user code, isolate it from host files, secrets and networks; use a proper sandbox, least privilege, resource/time/output limits, process cleanup, rate limiting and abuse protections. Do not run arbitrary submitted code directly in the web server process. If safe execution is unavailable, disable that capability and explain it rather than presenting an unsafe demo as production-ready. Document deployment, environment variables, limitations and local setup.

## 11. Testing and acceptance criteria
- Run existing tests before and after changes; add unit tests for parser/analysis/lowering, integration tests for emitted Rust, and end-to-end tests for UI where feasible.
- For supported safe test fixtures, execute Python and compile/run generated Rust in isolated environments; compare stdout, relevant stderr, exit status and observable side effects. Use deterministic fixtures and document unavoidable platform differences.
- Include type-specialization tests proving unnecessary helpers are absent, plus cases where helpers are genuinely necessary. Verify generated Rust with rustfmt and compiler checks.
- Test negative/zero boundaries, Unicode, overflow, aliasing, short circuit, scope, duplicate keys, ordering and evaluation side effects. Test interactions between features, not just isolated happy paths.
- Unsupported features must yield precise diagnostics without crashing or falsely claiming success.
- Verify Learn Rust links, examples, navigation, responsive layouts and Oxy event transitions. Preserve existing functionality.
- Maintain a compatibility matrix and report actual tested results. Do not advertise complete Python compatibility until evidence supports the claim.

## 12. Suggested implementation sequence
This sequence is a proposed engineering plan, not an owner-imposed deadline. Adapt after repository inspection and explain significant deviations.
1. Baseline and architecture audit; establish reproducible tests and coverage matrix.
2. Strengthen type inference and native code emission; dictionary specialization and helper elimination.
3. Implement operators, numeric semantics, coercion, truthiness, short circuit, chained comparisons and range/loop semantics.
4. Expand strings, collections, indexing, slicing, mutation and ownership/aliasing analysis.
5. Expand functions, recursion, scopes, comprehensions, classes, exceptions and advanced constructs progressively.
6. Build detailed diagnostics and the unified Learn Rust curriculum alongside compiler work.
7. Expand Oxy animation assets/state machine and polish the interface.
8. Harden execution, test deployment readiness, document and prepare portfolio presentation.

Do not stop after fixing the listed regression cases. They are evidence of missing language capabilities, not the full scope. Implement in verifiable increments rather than attempting an untested wholesale rewrite.

## 13. Agent working agreement
Start by inspecting the attached project and giving a concise evidence-based baseline and implementation plan. Then implement the requested work in the existing codebase, testing each increment. Ask only when a material product decision cannot reasonably be inferred. Do not repeatedly ask for approval for routine engineering decisions, but do not invent approvals for new visual designs, destructive changes or public deployment.

At the end of each work session, report changed files, implemented features, test commands/results, remaining limitations, blockers, assumptions and next steps. Update project documentation and this context file when appropriate. Never claim to have pushed, deployed, tested or modified files unless the corresponding action succeeded. Keep the owner's educational goal central: the generated Rust should teach Rust, not merely conceal Python semantics behind a runtime.
