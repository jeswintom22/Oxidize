import type { ReactNode } from "react";
import type { MemoryEvent } from "../engine/types";
function Pointer({ kind }: { kind: string }) {
  const borrow = kind !== "owner";
  return (
    <svg
      className={"pointer " + kind}
      viewBox="0 0 84 38"
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <path
        d={
          borrow
            ? "M0 35 H35 Q42 35 42 28 V12 Q42 5 49 5 H80"
            : "M0 3 H35 Q42 3 42 10 V26 Q42 33 49 33 H80"
        }
        strokeDasharray={borrow ? "5 4" : undefined}
      />
      <path d={borrow ? "M73 0 L81 5 L73 10" : "M73 28 L81 33 L73 38"} />
    </svg>
  );
}
export function Memory({
  event: m,
  step,
  controls,
}: {
  event?: MemoryEvent;
  step: number;
  controls?: ReactNode;
}) {
  if (!m)
    return (
      <p className="notice">
        Select a line that borrows or moves a list to see its memory walkthrough.
      </p>
    );
  const move = m.kind === "move",
    mutable = m.kind === "mutable",
    inside = step === 1 && !move;
  const values = step === 2 ? m.after : m.before;
  const owner = move && step > 0 ? m.result : m.owner;
  const title = move
    ? ["Before the move", "Moving the vector", "After the move"][step]
    : ["Before the call", "Inside " + m.function + "()", "After the call"][
        step
      ];
  const why = move
    ? [
        "main owns the vector through " + m.owner + ".",
        "The buffer stays in place. Ownership passes to " + m.result + ".",
        "Only " +
          m.result +
          " can use the vector now. The old binding is unavailable.",
      ]
    : [
        "main owns " +
          owner +
          ". Its stack fields describe the buffer. Capacity is illustrative.",
        mutable
          ? "The function has exclusive access. Appending may reallocate the buffer."
          : "The slice reads the same buffer. No elements are copied.",
        "The borrow ends. " +
          owner +
          " stays accessible until its owner drops it.",
      ];
  return (
    <section className="memory">
      <div className="story">
        {controls}
        <small>Conceptual model</small>
        <h3>{title}</h3>
        <p>{why[step]}</p>
        {step === 2 && !move && (
          <code>
            {m.result} = {m.value}
          </code>
        )}
        {move && step > 0 && <div className="dropped">{m.owner} · moved</div>}
      </div>
      <div className="diagram">
        <div className="stack">
          <small>Stack · main</small>
          <div className="fields owner">
            <b>{owner}: Vec&lt;i64&gt; · owner</b>
            <span>
              ptr　len {values.length}　cap {values.length}*
            </span>
          </div>
          {inside && (
            <div className={"fields " + m.kind}>
              <b>
                {m.function} · {m.parameter}:{" "}
                {mutable ? "&mut Vec<i64>" : "&[i64]"}
              </b>
              <span>
                {mutable
                  ? "ptr · exclusive access"
                  : "ptr　len " + values.length + " · shared"}
              </span>
            </div>
          )}
          <div className="caption">* Illustrative capacity</div>
        </div>
        <div className="arrows">
          {values.length > 0 && (
            <>
              <Pointer kind="owner" />
              {inside && <Pointer kind={m.kind} />}
            </>
          )}
        </div>
        <div className="heap">
          <small>Heap · {values.length ? "buffer" : "empty"}</small>
          <div className="cells">
            {values.map((v, i) => (
              <span key={i}>{v}</span>
            ))}
          </div>
          {!values.length && <span>No allocation</span>}
        </div>
      </div>
    </section>
  );
}
