import type { Hint } from "../engine/types";
export function Fix({
  source,
  hint,
  apply,
}: {
  source: string;
  hint: Hint;
  apply: () => void;
}) {
  const line = source.split("\n")[hint.at.line - 1] || "";
  const index = hint.at.column - 1;
  return (
    <div className="output fix">
      <h3>Suggested fix</h3>
      <pre>
        {line.slice(0, index)}
        <mark>{hint.insert}</mark>
        {line.slice(index)}
      </pre>
      <div className="fix-controls">
        <button onClick={apply}>Apply fix</button>
        <kbd>Ctrl + .</kbd>
      </div>
    </div>
  );
}
