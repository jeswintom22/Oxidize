import { useEffect, useState } from "react";
import MorphingGlyphCloud from "./OriginkitGlyphCloud";

export function GlyphMorph({ animated }: { animated: boolean }) {
  const [toggle, setToggle] = useState(0);
  const [reduced, setReduced] = useState(() => matchMedia("(prefers-reduced-motion: reduce)").matches);
  const showingDescription = toggle % 2 === 1;
  useEffect(() => {
    const media = matchMedia("(prefers-reduced-motion: reduce)");
    const update = () => setReduced(media.matches);
    media.addEventListener("change", update);
    return () => media.removeEventListener("change", update);
  }, []);
  return <button type="button" className="glyph-trigger" onClick={() => setToggle(n => n + 1)}
    aria-label={showingDescription ? "Switch to OXIDISE" : "Switch to .py to .rs Transpiler"}
    data-word={showingDescription ? "description" : "brand"}>
    {reduced || !animated
      ? <span className={`glyph-word ${showingDescription ? "rust-word" : "python-word"}`} aria-hidden="true">
          {showingDescription ? ".py to .rs\nTranspiler" : "OXIDISE"}
        </span>
      : <div className="glyph-cloud" aria-hidden="true">
          <MorphingGlyphCloud background="transparent" baseColor="#f4844d" toggle={toggle}
            glyphSize={64} cloud={{ spacing: 28 }}
            mark={{ source: "text", textA: "OXIDISE", textB: ".py to .rs\nTranspiler" }} />
        </div>}
  </button>;
}
