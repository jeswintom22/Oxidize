import { CheckCircle2, MinusCircle, XCircle } from "lucide-react";
import records from "../verified.json";
export type RecordResult = (typeof records)[number];
export const evidence = (source: string, rust: string) =>
  records.find((r) => r.source === source && r.rust === rust);
export function Tests({
  record,
  failed,
  pending,
  openDocs,
}: {
  record?: RecordResult;
  failed: boolean;
  pending: boolean;
  openDocs: () => void;
}) {
  const match = record && record.pythonOutput === record.rustOutput;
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
            : "This edit differs from the recorded lesson. Use Run for live output or reset the example for its saved checks."}
        </p>
        <button className="text-link" onClick={openDocs}>
          How to run locally →
        </button>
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
