import { useEffect, useRef, useState } from "react";
export const canRun = import.meta.env.VITE_STATIC_DEMO !== "true";
type Result = {
  stdout: string;
  stderr: string;
  exit: number;
  transcript?: string;
  prompts?: string[];
};
type State = {
  source: string;
  rustSource: string;
  python?: Result;
  rust?: Result;
  phase: string;
  error?: string;
  transcript?: string;
  input?: { offset: number; prompts: string[]; transcript: string };
};
async function execute(
  program: ArrayBuffer,
  stdin: string,
  signal: AbortSignal,
  source?: string,
  supplied?: number,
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
    w.postMessage({ program, source, stdin, supplied }, [program]);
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
export function useRun(source: string, rust: string) {
  const [state, set] = useState<State>();
  const controller = useRef<AbortController | null>(null);
  const receiveInput = useRef<((values: string[]) => boolean) | null>(null);
  useEffect(() => {
    set(undefined);
    return () => {
      controller.current?.abort();
      controller.current = null;
      receiveInput.current = null;
    };
  }, [source, rust]);
  async function start() {
    controller.current?.abort();
    const c = new AbortController();
    controller.current = c;
    const signal = c.signal;
    const update = (delta: Partial<State>) => {
      if (controller.current === c)
        set((prev) => ({
          ...prev,
          source,
          rustSource: rust,
          phase: "",
          ...delta,
        }));
    };
    set({ source, rustSource: rust, phase: "Starting Python…" });
    let stdin = "";
    let offset = 0;
    function requestInput(prompts: string[], transcript: string) {
      signal.throwIfAborted();
      return new Promise<void>((resolve, reject) => {
        const abort = () => reject(Error("Execution stopped."));
        signal.addEventListener("abort", abort, { once: true });
        receiveInput.current = (answers) => {
          if (
            signal.aborted ||
            answers.length !== prompts.length ||
            answers.some((answer) => /[\r\n]/.test(answer))
          )
            return false;
          const next = stdin + answers.join("\n") + "\n";
          if (new TextEncoder().encode(next).length > 8192) return false;
          stdin = next;
          offset += answers.length;
          signal.removeEventListener("abort", abort);
          receiveInput.current = null;
          update({ phase: "Running Python…", input: undefined });
          resolve();
          return true;
        };
        update({
          phase: "Waiting for input",
          transcript,
          input: { offset, prompts, transcript },
        });
      });
    }
    try {
      const response = await fetch("/python.wasm", {
        signal: AbortSignal.any([signal, AbortSignal.timeout(15000)]),
      });
      if (!response.ok) throw Error("Python runtime unavailable.");
      const runtime = await response.arrayBuffer();
      let python = await execute(
        runtime.slice(0),
        stdin,
        signal,
        source,
        offset,
      );
      while (python.prompts && python.exit === 0) {
        if (offset >= 64) throw Error("Stopped after 64 input values.");
        await requestInput(
          python.prompts.slice(0, 64 - offset),
          python.transcript ?? "",
        );
        python = await execute(runtime.slice(0), stdin, signal, source, offset);
      }
      update({ python, phase: "Waiting for Rust…" });
      const program = await build(
        source,
        rust,
        AbortSignal.any([signal, AbortSignal.timeout(30000)]),
      );
      update({ phase: "Running Rust…" });
      update({ rust: await execute(program, stdin, signal) });
    } catch (error) {
      update({
        error: signal.aborted ? "Execution stopped." : String(error),
        input: undefined,
      });
    } finally {
      if (controller.current === c) {
        controller.current = null;
        receiveInput.current = null;
      }
    }
  }
  return {
    state:
      state?.source === source && state.rustSource === rust ? state : undefined,
    start,
    stop: () => controller.current?.abort(),
    submitInput: (values: string[]) => receiveInput.current?.(values) ?? false,
  };
}
export type RunState = State;
