import type { ReactNode } from "react";
import type { Side } from "../../engine/types";
import "./code-block.css";

type CodeBlockProps = {
  side: Side;
  source: string;
  actions?: ReactNode;
  children: ReactNode;
};

// Frame adapted from @edwinvakayil's Code Block for an interactive Monaco body.
export function CodeBlock({ side, source, actions, children }: CodeBlockProps) {
  const python = side === "python";
  const count = source.split(/\r\n|\r|\n/).length;

  return (
    <div className={`pane editor-code-block ${side}`} data-slot="code-block">
      <div className="file" data-slot="code-block-header">
        <span className="code-block-tab">{python ? "main.py" : "main.rs"}</span>
        {actions}
      </div>
      {children}
      <div className="code-block-status" data-slot="code-block-footer">
        <span className="code-block-language">{python ? "Python" : "Rust"}</span>
        <span className="code-block-separator" aria-hidden="true">·</span>
        <span className="code-block-lines">{count} {count === 1 ? "line" : "lines"}</span>
      </div>
    </div>
  );
}
