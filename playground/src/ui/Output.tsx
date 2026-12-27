import type { RunState } from "../run/useRun";
import { canRun } from "../run/useRun";
import { Terminal } from "lucide-react";
export function Output({
  state,
  stdin,
  setInput,
  valid,
}: {
  state?: RunState;
  stdin: string;
  setInput: (s: string) => void;
  valid: boolean;
}) {
  if (!canRun) {
    return (
      <section className="streams">
        <strong>Browser execution is unavailable in this preview</strong>
        <p>Download the generated main.rs, then compile and run it locally.</p>
        <pre>rustc --edition=2021 main.rs</pre>
      </section>
    );
  }
  const py = state?.python,
    rs = state?.rust;
  const complete =
    py?.exit === 0 && rs?.exit === 0 && !state?.phase && !state?.error;
  return (
    <section className="console">
      <div className="stdin">
        <label htmlFor="stdin">Program input</label>
        <textarea
          id="stdin"
          maxLength={8192}
          placeholder="One value per line"
          value={stdin}
          onChange={(e) => setInput(e.target.value)}
        />
        <span>
          Run sends Python to this site's compiler. Both programs execute in
          your browser.
        </span>
      </div>
      <div className="streams" aria-live="polite">
        {state?.phase && <div className="run-progress" role="progressbar" aria-label={state.phase}><i /></div>}
        <strong>
          {state?.phase ||
            (state?.error
              ? "Run incomplete"
              : complete
                ? py.stdout === rs.stdout
                  ? "Outputs match"
                  : "Outputs differ"
                : state
                  ? "Execution failed"
                  : valid
                    ? "Ready to run"
                    : "Enter valid Python to run")}
        </strong>
        {state?.error && <pre className="failure">{state.error}</pre>}
        <div>
          {[py, rs].map((result, i) => (
            <section key={i}>
              <div className="label">
                <Terminal />
                {i ? "Rust" : "Python"}
                {result && <span>Exit {result.exit}</span>}
              </div>
              <pre>{result ? result.stdout || "No output" : "—"}</pre>
              {result?.stderr && <pre className="failure">{result.stderr}</pre>}
            </section>
          ))}
        </div>
      </div>
    </section>
  );
}
