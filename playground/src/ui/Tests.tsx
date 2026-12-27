import { CheckCircle2, MinusCircle, XCircle } from "lucide-react";
import records from "../verified.json";
import { useEffect, useRef, useState } from "react";
import { canRun } from "../run/useRun";
export type RecordResult = (typeof records)[number];
export const evidence = (source: string, rust: string) =>
  records.find((r) => r.source === source && r.rust === rust);
export function Tests({
  record,
  failed,
  pending,
  source,
}: {
  record?: RecordResult;
  failed: boolean;
  pending: boolean;
  source: string;
}) {
  const match = record && record.pythonOutput === record.rustOutput;
  const worker = useRef<Worker | null>(null);
  const [measurement, setMeasurement] = useState("");
  const [checkedSource, setCheckedSource] = useState<string>();
  const [measuring, setMeasuring] = useState(false);
  useEffect(() => {
    setMeasurement("");
    setMeasuring(false);
    return () => { worker.current?.terminate(); worker.current = null; };
  }, [source]);
  function benchmark() {
    worker.current?.terminate();
    const w = new Worker(new URL("../engine/worker.ts", import.meta.url), { type: "module" });
    worker.current = w;
    setMeasuring(true);
    setMeasurement("");
    const finish = (message: string) => {
      w.terminate();
      if (worker.current === w) worker.current = null;
      setMeasurement(message);
      setMeasuring(false);
    };
    w.onmessage = ({ data }) => {
      const b = data.benchmark;
      finish(b ? `Translation: ${b.milliseconds.toFixed(2)} ms/sample · ${b.samples} samples · ${b.warmup} warmups. Includes Wasm and JSON transfer.` : data.error || "Benchmark failed.");
    };
    w.onerror = () => finish("Benchmark worker failed.");
    w.postMessage({ id: 1, source, benchmark: true });
  }
  return (
    <section className="tests">
      <div>
        <h3>
          {pending
            ? "Translating…"
            : failed
              ? "Translation failed"
              : record
                ? match
                  ? "Outputs match"
                  : "Output mismatch"
                : "Translation only"}
        </h3>
        <p>
          {record
            ? "Local fixture run · " +
              record.id +
              ". Both programs ran for these exact sources. Results apply only to this case."
            : canRun
              ? "This edit differs from the recorded lesson. Use Run for live output or reset the example for its saved checks."
              : "This edit has no recorded result. Run it locally or reset the example for its saved checks."}
        </p>
        <details className="local-instructions">
          <summary>Run locally</summary>
          <p>Save the generated code as main.rs, then compile and run it in a terminal.</p>
          <pre>{"rustc --edition=2021 main.rs\n./main"}</pre>
          <p>On Windows, run .\main.exe after compiling.</p>
        </details>
        <button className="text-link" disabled={pending || failed || !source.trim()} onClick={() => setCheckedSource(source)}>
          Check saved test cases →
        </button>
        {checkedSource === source && <p role="status">
          {record ? `Found the recorded case “${record.id}”.` : "No saved test case matches this source."}
        </p>}
      </div>
      <div className="checks">
        {[
          "Translation",
          "Rust compilation",
          "Python execution",
          "Rust execution",
        ].map((stage, i) => {
          const done = i === 0 ? !pending && !failed : !!record;
          return (
            <div key={stage}>
              {done ? (
                <CheckCircle2 />
              ) : i === 0 && failed ? (
                <XCircle />
              ) : (
                <MinusCircle />
              )}
              {stage}
              <span>
                {done
                  ? "Passed"
                  : i === 0 && failed
                    ? "Failed"
                    : i === 0
                      ? "Pending"
                      : "Not run"}
              </span>
            </div>
          );
        })}
      </div>
      <div>
        <button className="text-link" disabled={pending || failed || !source.trim() || measuring} onClick={benchmark}>
          {measuring ? "Measuring…" : "Benchmark translation"}
        </button>
        {measurement && <p role="status">{measurement}</p>}
      </div>
      {record && (
        <div className="results">
          <div>
            <small>Python stdout</small>
            <pre>{record.pythonOutput}</pre>
          </div>
          <div>
            <small>Rust stdout</small>
            <pre>{record.rustOutput}</pre>
          </div>
        </div>
      )}
    </section>
  );
}
