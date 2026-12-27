import { download } from "./export";
import { useEffect, useRef } from "react";
import { X } from "lucide-react";
import { Gallery, type Mode } from "../fleck/Fleck";
export type Page = "Settings" | "Docs" | "Menu";
export function Dialog({
  page,
  show,
  size,
  setSize,
  mode,
  setMode,
  goLearn,
  goHome,
  rust,
}: {
  page: Page;
  show: (p: Page | null) => void;
  size: number;
  setSize: (n: number) => void;
  mode: Mode;
  setMode: (mode: Mode) => void;
  goLearn: () => void;
  goHome: () => void;
  rust: string;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    ref.current?.showModal();
  }, []);
  return (
    <dialog
      ref={ref}
      onCancel={() => show(null)}
      onClick={(e) => {
        if (e.target === ref.current) show(null);
      }}
      aria-label={page}
    >
      <article>
        <div className="row">
          <h2>{page}</h2>
          <button aria-label="Close" onClick={() => show(null)}>
            <X />
          </button>
        </div>
        {page === "Settings" && (
          <>
            <label>
              Editor font size{" "}
              <input
                type="range"
                min={12}
                max={22}
                value={size}
                onChange={(e) => setSize(+e.target.value)}
              />
              {size}px
            </label>
            <label>
              Fleck{" "}
              <select
                value={mode}
                onChange={(e) => setMode(e.target.value as Mode)}
              >
                <option value="animated">Animated</option>
                <option value="static">Static</option>
                <option value="hidden">Hidden</option>
              </select>
            </label>
            <h3>Animation library</h3>
            <Gallery />
            <p>Reduced motion follows your device settings.</p>
          </>
        )}
        {page === "Menu" && (
          <>
            <button
              className="lesson"
              onClick={() => {
                goHome();
                show(null);
              }}
            >
              Playground
            </button>
            <button
              className="lesson"
              onClick={() => {
                goLearn();
                show(null);
              }}
            >
              Learn Rust
            </button>
            <button className="lesson" onClick={() => show("Docs")}>
              Docs
            </button>
            <button className="lesson" onClick={() => show("Settings")}>
              Settings
            </button>
            {rust && (
              <>
                <button className="lesson" onClick={() => download(rust)}>
                  Download Rust
                </button>
                <button className="lesson" onClick={() => download(rust, true)}>
                  Download Cargo project
                </button>
              </>
            )}
          </>
        )}
        {page === "Docs" && (
          <>
            <h3>Write and run</h3>
            <p>
              Live translation happens in this tab. Error Lens highlights the
              first problem. Use Apply fix or Ctrl + . when a repair is
              available. Undo it with Ctrl + Z.
            </p>
            <p>
              {import.meta.env.VITE_STATIC_DEMO === "true" ? "In the public demo, translation runs locally in your browser. Download the generated Rust to execute it locally." : <>Run sends your Python to this Oxidize server to compile the
              generated Rust. Python and Rust run in separate WebAssembly
              workers in your browser. Enter input lines in Output before
              running. Each program gets five seconds and 64 KiB of output.</>}
            </p>
            <p>
              Learn Rust keeps examples and recorded tests separate from your
              draft. Share copies Python to your clipboard.
            </p>
            <h3>Supported Python</h3>
            <p>
              Use integers, floats, booleans, strings, simple f-strings, lists,
              string-key dictionaries, arithmetic, comparisons, if / else, for,
              while and filtered integer list comprehensions. Try print, sum,
              len, range and append.
            </p>
            <p>
              Functions take positional parameters. Unannotated parameters
              default to int. Use local bindings, loops and conditions with one
              final return. A single append of a literal before return gives the
              function an exclusive borrow.
            </p>
            <p>
              Rust i64 has a fixed range. Python integers can grow larger. Avoid
              overflow and shared mutable aliases. Generators, classes, imports
              and arbitrary Python packages are outside this subset.
            </p>
            <h3>Run with Cargo</h3>
            <p>
              Install Rust and Cargo from{" "}
              <a href="https://rustup.rs/" target="_blank" rel="noreferrer">
                rustup.rs
              </a>
              . Save the Cargo project, extract the ZIP and open the folder
              containing Cargo.toml in a terminal.
            </p>
            <button
              className="lesson"
              disabled={!rust}
              onClick={() => download(rust, true)}
            >
              Download Cargo project
            </button>
            <p>
              Review src/main.rs before running the code. Cargo.toml describes
              the package. Run these commands inside the package folder.
            </p>
            <pre>{"cargo check\ncargo run\ncargo build --release"}</pre>
            <p>For a single downloaded file on Windows, use PowerShell.</p>
            <pre>{"rustc --edition=2021 main.rs -o demo.exe\n.\\demo.exe"}</pre>
          </>
        )}
      </article>
    </dialog>
  );
}
