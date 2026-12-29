import { useLayoutEffect, useRef } from "react";
import { type Mode } from "../fleck/Fleck";
import { ArrowRevealButton } from "./ArrowRevealButton";
import { GlyphMorph } from "./GlyphMorph";
import { playEditorEntrance } from "./editorEntrance";
import { Ascii } from "../components/ui/ascii";
import "@fontsource/ibm-plex-sans/latin-400.css";
import "@fontsource/ibm-plex-sans/latin-600.css";
import "@fontsource/ibm-plex-sans/latin-700.css";
import "@fontsource/ibm-plex-sans-condensed/latin-700.css";
import "./welcome.css";

const stages = [
  ["Read the source", "Read the Python in your editor."],
  ["Parse the code", "Build a syntax tree and locate errors."],
  ["Check support", "Flag Python we can’t translate yet."],
  ["Infer types and borrows", "Find each value’s type and owner."],
  ["Generate Rust", "Write Rust from the analysis."],
  ["Link the lines", "Match Python lines to their Rust equivalents."],
];

const asciiColors = ["#3776ab", "#ffd43b", "#ce412b", "#f74c00"];

export function Welcome({
  start,
  motion,
  exiting,
  onExit,
}: {
  start: () => void;
  motion: Mode;
  exiting: boolean;
  onExit: () => void;
}) {
  const landing = useRef<HTMLElement>(null);
  const guide = useRef<HTMLDetailsElement>(null);
  const guideBody = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    if (exiting) return playEditorEntrance(landing.current!, onExit);
  }, [exiting, onExit]);

  useLayoutEffect(() => {
    const root = landing.current!;
    const details = guide.current!;
    const body = guideBody.current!;
    const measure = () => {
      if (details.open)
        root.style.setProperty(
          "--guide-size",
          `${Math.ceil(body.getBoundingClientRect().height)}px`,
        );
    };
    const observer = new ResizeObserver(measure);
    observer.observe(body);
    details.addEventListener("toggle", measure);
    return () => {
      observer.disconnect();
      details.removeEventListener("toggle", measure);
    };
  }, []);

  return (
    <main className="welcome" ref={landing} inert={exiting}>
      <Ascii
        className="welcome-ascii"
        color="#0d1117"
        colors={asciiColors}
        contrast={1.4}
        fade="radial"
        intensity={1}
        size={15}
        variant="rings"
        staticFrame={motion === "static"}
      />
      <section className="welcome-hero">
        <h1 className="welcome-sr">OXIDISE, .py to .rs transpiler</h1>
        <GlyphMorph animated={motion !== "static"} />
        <ArrowRevealButton className="welcome-start" onClick={start}>
          Start coding
        </ArrowRevealButton>
        <details className="translation-guide" ref={guide}>
          <summary>
            How translation works
            <span className="guide-disclosure" aria-hidden="true" />
          </summary>
          <div className="guide-body" ref={guideBody}>
            <ol className="translation-stages">
              {stages.map(([name, detail]) => (
                <li key={name}>
                  <strong>{name}</strong>
                  <p>{detail}</p>
                </li>
              ))}
            </ol>
            <section
              className="guide-example"
              aria-labelledby="guide-example-title"
            >
              <h2 id="guide-example-title">Borrowing a list</h2>
              <div className="guide-code-pair">
                <div className="guide-code guide-python">
                  <span>Python</span>
                  <pre>
                    <code>result = total(scores)</code>
                  </pre>
                </div>
                <div className="guide-code guide-rust">
                  <span>Rust</span>
                  <pre>
                    <code>
                      let result = total(<mark>&amp;scores</mark>);
                    </code>
                  </pre>
                </div>
              </div>
              <p>
                <code>total</code> reads a shared slice. The caller keeps the
                vector and can still print it.
              </p>
            </section>
          </div>
        </details>
      </section>
    </main>
  );
}
