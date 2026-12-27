# Oxidize

Learn Rust by writing Python. The browser playground and the CLI share one RustPython-based translation engine. Supported programs generate standalone Rust source using the standard library. No Python interpreter, bridge, API key or backend service is needed to run the compiled Rust executable.

![Fleck, the Oxidize mascot](docs/fleck-idle.gif)
![Fleck transpiling](docs/fleck-transpiling.gif)
![Fleck celebrating](docs/fleck-success.gif)

**Status:** early-stage open-source project in active development. Contributions and feedback are welcome.

## Quick start

Clone the repository, install stable Rust and Node.js 22+, then from the repository root:

```sh
rustup target add wasm32-unknown-unknown wasm32-wasip1
npm --prefix playground ci
npm --prefix playground run dev
```

Open the URL printed by Vite. Local development includes the compile-and-run service. The static web demo supports live translation, learning tools and mascot animations, but not server-side compilation.

## Fresh Windows setup

Use 64-bit Windows with winget. Skip tools you already have. The MSVC C++ workload includes a linker and Windows SDK for Rust.

```powershell
winget install --exact --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install --exact --id Rustlang.Rustup
winget install --exact --id OpenJS.NodeJS.LTS
winget install --exact --id Python.Python.3.12
```

Open a fresh PowerShell in the project root. Use stable Rust and a recent Node LTS (22.12 or newer).

```powershell
rustup default stable
rustup component add rustfmt clippy
rustup target add wasm32-unknown-unknown wasm32-wasip1
cargo build --locked --workspace
npm.cmd --prefix playground ci
npm.cmd --prefix playground run dev -- --host 127.0.0.1
```

A host Python installation is only required for the offline fixture suite. On Windows, if the Store launcher shadows Python, you can set `$env:PYTHON = uv python find` for verification.

## Try the playground

- Start with a blank file in Playground. Live translation uses a browser worker. Toggle Error Lens for inline diagnostics. A missing colon or closing bracket gets a one-click insertion when the repaired program parses. Ctrl + . applies the suggested edit, Ctrl + Z undoes it.
- Open **Learn Rust** to try lessons and view their recorded tests. Select Python line 5 in **Borrowing a list**. Rust line 7 borrows the vector. The slice carries a pointer and length, so the function can read the scores without taking ownership. Change 20 to 25 to see the predicted sum change from 50 to 55.
- Open Memory and step through the owner, temporary borrow and return. Capacity is illustrative. The diagrams cover direct integer vector moves and assigned function calls in straight-line code. Complex control flow, large lists and other data types have no diagram.
- Pick **Mixed lists**. `range(len(details))` produces indices. `details[i]` reads the corresponding value. A generated enum keeps the different scalar types in one vector.
- Click or drag Fleck, then release to see the landing. Settings includes a preview of all 30 clips and static or hidden modes. Device reduced motion is respected.
- Use **Open .py** or paste source. Copy or download `main.rs` from the Rust pane. Share copies Python to your clipboard. The latest draft lives in the browser tab's session storage. Learn Rust has its own buffer. New and Open ask before replacing a draft.
- **Run** or Ctrl+Enter compiles and executes the current translation. Enter values in the Output tab, one per line, for programs using input(). Both programs receive the same standard input. The explanation preview is a prediction. Only successful runs for the same sources with identical stdout report a match.
- Download main.rs or a Cargo ZIP using the Rust toolbar. Unzip the project, review src/main.rs, then run `cargo check` and `cargo run` from the folder containing Cargo.toml.

## Browser execution

Run sends Python to the same site's /api/compile endpoint. The server uses the CLI to regenerate Rust and invokes rustc with a fixed wasm32-wasip1 target and fixed arguments. It accepts no raw Rust, compiler options or filenames from the client. The browser verifies the Rust source digest against the visible pane. No submitted program runs natively on the server. Temporary files are removed after compilation.

Python 3.12 and generated Rust execute in separate disposable Web Workers with WASI stdin, stdout and stderr. There are no preopened directories. Each guest has a 64 MiB linear memory maximum, a five-second timeout and 64 KiB combined stdout and stderr. The initial Python runtime download is about 26 MB. Program input is provided before execution. The browser runtime is the pinned @antonz/python-wasi package with its memory limit set by scripts/wasm.mjs. Its license and notice are copied to public at build time.

Use the included Vite dev or preview server on localhost. Static-only hosting cannot compile Rust. Public deployment is separate. Isolate the build service, use HTTPS, restrict requests and set process, CPU and memory quotas before exposing it to untrusted traffic. The development middleware limits concurrent compiles and wall time but does not isolate the compiler at the OS level.

## CLI

From the project root, use a trusted example.

```powershell
cargo run --locked -p oxidize -- examples/borrowing.py --explain --output main.rs
Get-Content main.rs
rustc --edition=2021 main.rs -o demo.exe
.\demo.exe
cargo run --locked -p oxidize -- examples/details.py --json
```

Omit `--output` to print the Rust source. Explanations and failures go to stderr. JSON includes the generated code, diagnostics, 1-based UTF-16 editor spans, explanations, optional memory events and prediction. A failed conversion exits nonzero and leaves the destination alone. Review source before compiling or running it.

## What translates

| Area | Supported subset |
| --- | --- |
| Scalars | Signed 64-bit integers, finite floating-point numbers, booleans, strings, basic interpolation, concatenation and string length |
| Expressions | Numeric +, -, *, / and integer %, pairwise comparisons, boolean operators, conditional expressions |
| Bindings | Assignments, matching annotations, same-type numeric or boolean updates, numeric +=, -= and *= |
| Collections | Integer vectors, scalar mixed lists, positive and negative list indexing, integer append and sum, length, dictionary literals with unique string keys and scalar values, lookup, single-generator integer list comprehensions with one optional filter |
| Control flow | Boolean if / elif / else, while, for over a list or one- and two-argument range, break, continue |
| Functions | Positional parameters, local bindings and control flow, one final scalar return. Supported annotations are int, float, bool, str and list[int] parameters. Unannotated parameters default to int. A single literal append to a list parameter before return uses an exclusive borrow. |
| Output | Top-level print, including multiple values and simple f-strings |

This is a subset compiler. It cannot translate all Python. Unsupported cases include imports and external packages, generators, decorators, classes, exceptions, nested collections, arbitrary aliases, general object mutation, recursion, calls between user functions, keyword arguments, and complex formatting. Basic input(), literal prompts and int(text) are supported. Loop and branch locals are scoped to their Rust block. Reuse of a moved owner is diagnosed. The browser and CLI accept small inputs up to 32 KiB and 1,000 lines with additional expression complexity limits.

Python integers have arbitrary precision. Rust i64 arithmetic can overflow. Division by a computed zero, out-of-range indexing, missing keys, floating-point formatting, and escaping or representation of unusual strings can differ from Python. A successful translation alone gives no compilation or execution guarantee. Prediction is limited by work and output budgets. Passing fixtures establish agreement for those inputs only.

## Verification

```powershell
cargo fmt --all --check
cargo check --locked --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --locked --workspace
$env:PYTHON = (Get-Command python.exe).Source
# If python.exe opens the Store and uv is installed, use this instead
# $env:PYTHON = uv python find
node tests/verify.mjs
npm.cmd --prefix playground run build
npm.cmd --prefix playground test
```

The fixture runner checks source digests before it runs the reviewed files from `examples/`, invokes the CLI, compiles with rustc and compares stdout with Python and the prediction. It refreshes `playground/src/verified.json`. No browser request can trigger the fixture script. Playwright starts an isolated local preview on port 4173 and uses Edge. With Edge unavailable, run the following from the project root.

```powershell
Push-Location playground
npx.cmd playwright install chromium
$env:OX_BROWSER = 'chromium'
npm.cmd test
Pop-Location
```

## Project layout

- `crates/oxidize-core` parses Python, checks types and ownership, builds a typed representation, emits Rust, and computes teaching data. Statement, expression, control-flow and function checks live in separate modules. The prediction pass is independent of rendering.
- `crates/oxidize-cli` handles local files and terminal output. `crates/oxidize-wasm` provides a synchronous buffer interface for a dedicated browser worker.
- `playground/src/engine` debounces requests and discards outdated replies. React views consume structured results. Monaco, Fleck, Memory and Tests have separate modules.
- `playground/public/fleck` holds the supplied manifest and original sprite sheet. Fonts are bundled from the Fontsource packages. The Vite build separates the large Monaco dependency for browser caching.
- `crates/oxidize-core/tests`, `tests/verify.mjs` and `playground/spec` cover compiler behavior, real local program pairs and browser interactions.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and [ROADMAP.md](ROADMAP.md). Fleck has 30 animations and 276 frames; the animation gallery is in Settings.
