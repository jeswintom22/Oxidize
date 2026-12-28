import { useState, type FormEvent } from "react";
import { Input } from "@heroui/react/input";
import { Terminal } from "lucide-react";
import { canRun, type RunState } from "../run/useRun";

function ProgramInput({
  input,
  submit,
}: {
  input: NonNullable<RunState["input"]>;
  submit: (values: string[]) => boolean;
}) {
  const [error, setError] = useState(false);
  function send(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const values = new FormData(event.currentTarget);
    setError(
      !submit(
        input.prompts.map((_, index) => String(values.get(String(index)))),
      ),
    );
  }

  return (
    <form
      className="program-input"
      aria-label="Program input"
      onSubmit={send}
    >
      <span id="program-input-help" hidden>Press Enter to submit.</span>
      <div className="program-input-fields" data-grouped={input.prompts.length > 1}>
        {input.prompts.map((prompt, index) => {
          const label = prompt.trim() || `Input ${input.offset + index + 1}`;
          return (
            <Input
              key={index}
              name={String(index)}
              aria-label={label}
              aria-describedby="program-input-help"
              placeholder={prompt.trim() ? prompt : label}
              title={label}
              autoFocus={index === 0}
              autoComplete="off"
              enterKeyHint="send"
              maxLength={8192}
              variant="secondary"
              fullWidth
            />
          );
        })}
      </div>
      {error && (
        <p role="alert" className="failure">
          Program input must fit within 8 KiB for this run.
        </p>
      )}
      <button type="submit" hidden>Submit input</button>
    </form>
  );
}

export function Output({
  state,
  valid,
  prediction,
  verified,
  submitInput,
}: {
  state?: RunState;
  valid: boolean;
  prediction?: string | null;
  verified: boolean;
  submitInput: (values: string[]) => boolean;
}) {
  const py = state?.python;
  const rs = state?.rust;
  const complete =
    py?.exit === 0 && rs?.exit === 0 && !state?.phase && !state?.error;
  const match = complete && py.stdout === rs.stdout;
  const predicted = !state && valid && prediction != null;
  const transcript =
    state?.input?.transcript ?? state?.transcript ?? py?.transcript;
  return (
    <section className="console streams">
      <strong role="status">
        {state?.phase ||
          (state?.error
            ? "Run incomplete"
            : complete
              ? match
                ? "Outputs match"
                : "Outputs differ"
              : state
                ? "Execution failed"
                : predicted
                  ? "Predicted output"
                  : canRun
                    ? valid
                      ? "Ready to run"
                      : "Enter valid Python to run"
                    : "Browser execution is unavailable in this preview")}
      </strong>
      {state?.phase && !state.input && (
        <div
          className="run-progress"
          role="progressbar"
          aria-label={state.phase}
        >
          <i />
        </div>
      )}
      {predicted && <pre>{prediction || "No output"}</pre>}
      {!state && verified && (
        <details className="saved-verification">
          <summary>Saved verification</summary>
          <p>Python and Rust produced matching output when this exact example was verified.</p>
        </details>
      )}
      {!canRun && (
        <p>
          Download the generated main.rs and compile it locally with{" "}
          <code>rustc --edition=2021 main.rs</code>.
        </p>
      )}
      {state?.error && <pre className="failure">{state.error}</pre>}
      {match ? (
        <section aria-label="Program transcript">
          <pre>{py.transcript || py.stdout || "No output"}</pre>
        </section>
      ) : state && !state.phase ? (
        <div className="stream-results">
          {[py, rs].map((result, i) => (
            <section key={i}>
              <div className="label">
                <Terminal />
                {i ? "Rust" : "Python"}
                {result && <span>Exit {result.exit}</span>}
              </div>
              <pre>
                {result
                  ? result.transcript || result.stdout || "No output"
                  : "—"}
              </pre>
              {result?.stderr && <pre className="failure">{result.stderr}</pre>}
            </section>
          ))}
        </div>
      ) : transcript ? (
        <pre aria-label="Program transcript">{transcript}</pre>
      ) : null}
      {state?.input && (
        <ProgramInput
          key={state.input.offset}
          input={state.input}
          submit={submitInput}
        />
      )}
    </section>
  );
}
