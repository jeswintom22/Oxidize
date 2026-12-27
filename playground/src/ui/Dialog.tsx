import { download } from "./export";
import { useEffect, useRef, useState } from "react";
import { X } from "lucide-react";
import { fleckEnabled, Gallery, type Mode } from "../fleck/Fleck";
export type Page = "Settings" | "Menu" | "Share";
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
  shareLink,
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
  shareLink?: string;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    ref.current?.showModal();
  }, []);
  return (
    <dialog
      ref={ref}
      className={page === "Share" ? "share-sheet" : undefined}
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
        {page === "Share" && (
          <>
            <p>The link contains your Python source. Anyone with the link can read it. Review it for secrets before sharing.</p>
            {shareLink ? (
              <>
                <label>Playground link
                  <input aria-label="Playground link" readOnly value={shareLink} onFocus={e => e.currentTarget.select()} />
                </label>
                <button className="lesson" onClick={async () => {
                  try { await navigator.clipboard.writeText(shareLink); setCopied(true); }
                  catch { setCopied(false); }
                }}>{copied ? "Link copied" : "Copy link"}</button>
                <p>Links are created locally. Opening a link asks before replacing your draft.</p>
              </>
            ) : <p>This program exceeds the 6,000-byte sharing limit. Download it instead.</p>}
          </>
        )}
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
            {fleckEnabled && (
              <>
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
      </article>
    </dialog>
  );
}
