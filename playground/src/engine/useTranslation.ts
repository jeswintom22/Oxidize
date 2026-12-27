import { useEffect, useRef, useState } from "react";
import type { Reply, Translation } from "./types";
export function useTranslation(source: string, run: number) {
  const worker = useRef<Worker | null>(null);
  const sequence = useRef(0);
  const [state, setState] = useState<{
    source?: string;
    run?: number;
    data?: Translation;
    rust: string;
    error?: string;
  }>({ rust: "" });
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    const w = new Worker(new URL("./worker.ts", import.meta.url), {
      type: "module",
    });
    worker.current = w;
    return () => w.terminate();
  }, []);
  useEffect(() => {
    const w = worker.current!;
    const id = ++sequence.current;
    setBusy(false);
    const slow = setTimeout(() => setBusy(true), 420);
    const send = setTimeout(
      () => w.postMessage({ id, source }),
      id === 1 ? 0 : 160,
    );
    w.onmessage = ({ data: reply }: MessageEvent<Reply>) => {
      if (reply.id !== id) return;
      clearTimeout(slow);
      setBusy(false);
      setState((old) => ({
        source,
        run,
        data: reply.data,
        rust: !source.trim()
          ? ""
          : reply.data?.rust || (old.run === run ? old.rust : ""),
        error: reply.error,
      }));
    };
    w.onerror = () => {
      clearTimeout(slow);
      setState((old) => ({
        source,
        run,
        rust: old.rust,
        error: "Worker unavailable. Check the local build and reload.",
      }));
    };
    return () => {
      clearTimeout(send);
      clearTimeout(slow);
      w.onmessage = null;
    };
  }, [source, run]);
  const pending = source !== state.source || run !== state.run;
  return {
    pending,
    busy,
    rust: source.trim() && state.run === run ? state.rust : "",
    data: pending ? undefined : state.data,
    error: pending ? undefined : state.error,
  };
}
