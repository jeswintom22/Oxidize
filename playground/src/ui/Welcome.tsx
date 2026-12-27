import { BookOpen } from "lucide-react";
import { type Mode } from "../fleck/Fleck";
import { ArrowRevealButton, ArrowRevealLink } from "./ArrowRevealButton";
import { GlyphMorph } from "./GlyphMorph";
import "@fontsource/ibm-plex-sans/latin-400.css";
import "@fontsource/ibm-plex-sans/latin-600.css";
import "@fontsource/ibm-plex-sans/latin-700.css";
import "@fontsource/ibm-plex-sans-condensed/latin-700.css";
import "./welcome.css";

const stages = [
  ["Python source", "Read the Python you write in the editor."],
  ["Syntax tree", "Parse statements and report syntax errors."],
  ["Validation", "Check that each construct is supported."],
  ["Type analysis", "Infer types and track ownership and borrowing."],
  ["Rust emitter", "Generate readable Rust from the analysis."],
  ["Linked result", "Connect the source to the generated code and explanations."],
];
const numerals = ["i", "ii", "iii", "iv", "v", "vi"];

export function Welcome({ start, motion }: { start: () => void; motion: Mode }) {
  return <main className="welcome">
    <section className="welcome-hero">
      <h1 className="welcome-sr">OXIDISE, .py to .rs transpiler</h1>
      <GlyphMorph animated={motion !== "static"} />
      <div className="welcome-actions">
        <ArrowRevealButton className="welcome-start" onClick={start}>Start coding</ArrowRevealButton>
        <ArrowRevealLink className="welcome-learn" href="#/learn" icon={<BookOpen />}>Learn Rust</ArrowRevealLink>
      </div>
      <details className="translation-guide">
        <summary>How translation works</summary>
        <ol className="translation-stages">
          {stages.map(([name, detail], index) => <li key={name}>
            <span className="stage-numeral" aria-hidden="true">{numerals[index]}.</span>
            <div><strong>{name}</strong><p>{detail}</p></div>
          </li>)}
        </ol>
      </details>
    </section>
  </main>;
}
