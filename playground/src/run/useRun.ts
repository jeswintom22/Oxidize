import { useEffect, useRef, useState } from "react";
export const canRun = import.meta.env.VITE_STATIC_DEMO !== "true";
type Result = { stdout: string; stderr: string; exit: number };
type State = {
  source: string;
  stdin: string;
  python?: Result;
  rust?: Result;
  phase: string;
  error?: string;
};
async function execute(
  program: ArrayBuffer,
  stdin: string,
  signal: AbortSignal,
  source?: string,
) {
  signal.throwIfAborted();
  return new Promise<Result>((resolve, reject) => {
    const w = new Worker(new URL("./guest.ts", import.meta.url), {
      type: "module",
    });
    const abort = () => {
      cleanup();
      reject(Error("Stopped"));
    };
    const cleanup = () => {
      clearTimeout(timer);
      signal.removeEventListener("abort", abort);
      w.terminate();
    };
    const timer = setTimeout(() => {
      cleanup();
      resolve({ stdout: "", stderr: "Stopped after 5 seconds.", exit: 1 });
    }, 5000);
    signal.addEventListener("abort", abort);
    w.onmessage = (e) => {
      cleanup();
      resolve(e.data);
    };
    w.onerror = () => {
      cleanup();
      reject(Error("The browser worker could not start."));
    };
    w.postMessage({ program, source, stdin }, [program]);
  });
}
async function build(source: string, rust: string, signal: AbortSignal) {
  const response = await fetch("/api/compile", {
    redirect: "error",
    mode: "same-origin",
    method: "POST",
    headers: { "Content-Type": "application/json", "X-Oxidize": "compile" },
    body: JSON.stringify({ source }),
    signal,
  });
  if (!response.ok)
    throw Error(
      response.status === 404
        ? "The Oxidize compile service is unavailable."
        : (await response.text()).slice(0, 4096),
    );
  const hash = await crypto.subtle.digest(
    "SHA-256",
    new TextEncoder().encode(rust),
  );
  const expected = Array.from(new Uint8Array(hash), (x) =>
    x.toString(16).padStart(2, "0"),
  ).join("");
  if (response.headers.get("X-Oxidize-Source") !== expected)
    throw Error(
      "The compiled source differs from the Rust pane. Refresh and try again.",
    );
  return response.arrayBuffer();
}
export function useRun(source: string, rust: string, stdin: string) {
  const [state, set] = useState<State>();
  const controller = useRef<AbortController | null>(null);
  useEffect(() => {
    set(undefined);
    return () => {
      controller.current?.abort();
      controller.current = null;
    };
  }, [source, stdin]);
  async function start() {
    controller.current?.abort();
    const c = new AbortController();
    controller.current = c;
    const signal = c.signal;
    const input = stdin && !stdin.endsWith("\n") ? stdin + "\n" : stdin;
    const update = (delta: Partial<State>) => {
      if (controller.current === c)
        set((prev) => ({ ...prev, source, stdin, phase: "", ...delta }));
    };
    set({ source, stdin, phase: "Starting Python…" });
    const timeout = setTimeout(() => c.abort(), 45000);
    try {
      const python = fetch("/python.wasm", { signal }).then(async (r) => {
        if (!r.ok) throw Error("Python runtime unavailable.");
        return execute(await r.arrayBuffer(), input, signal, source);
      });
      const compiled = build(source, rust, signal);
      const [py, rs] = await Promise.allSettled([
        python.then((result) => {
          update({ python: result, phase: "Waiting for Rust…" });
          return result;
        }),
        compiled.then((program) => {
          update({ phase: "Running Rust…" });
          return execute(program, input, signal);
        }),
      ]);
      const errors = [py, rs].flatMap((v) =>
        v.status === "rejected" ? [String(v.reason)] : [],
      );
      update({
        python: py.status === "fulfilled" ? py.value : undefined,
        rust: rs.status === "fulfilled" ? rs.value : undefined,
        error: signal.aborted ? "Execution stopped." : errors.join("\n"),
      });
    } finally {
      clearTimeout(timeout);
      if (controller.current === c) controller.current = null;
    }
  }
  return {
    state:
      state?.source === source && state.stdin === stdin ? state : undefined,
    start,
    stop: () => controller.current?.abort(),
  };
}
export type RunState = State;
