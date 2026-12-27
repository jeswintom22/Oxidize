import type { Reply, Translation } from "./types";
type Engine = {
  memory: WebAssembly.Memory;
  prepare: (size: number) => number;
  translate: () => number;
  output_len: () => number;
};
async function load() {
  const response = await fetch(`${import.meta.env.BASE_URL}oxidize.wasm`);
  if (!response.ok) throw new Error("Could not load oxidize.wasm");
  const { instance } = await WebAssembly.instantiate(
    await response.arrayBuffer(),
  );
  return instance.exports as unknown as Engine;
}
let engine: Promise<Engine> | undefined;
self.onmessage = async ({
  data: { id, source, benchmark },
}: MessageEvent<{ id: number; source: string; benchmark?: boolean }>) => {
  const reply: Reply = { id };
  try {
    const wasm = await (engine ??= load());
    const bytes = new TextEncoder().encode(source.slice(0, 32769));
    const once = () => {
      const start = wasm.prepare(bytes.length);
      new Uint8Array(wasm.memory.buffer, start, bytes.length).set(bytes);
      const out = wasm.translate();
      return JSON.parse(new TextDecoder().decode(
        new Uint8Array(wasm.memory.buffer, out, wasm.output_len()),
      )) as Translation;
    };
    if (benchmark) {
      const warmup = 3;
      for (let i = 0; i < warmup; i++) {
        if (once().diagnostics.length) throw new Error("Translate successfully before benchmarking.");
      }
      const start = performance.now();
      let samples = 0;
      do {
        once();
        samples++;
      } while (samples < 20 && performance.now() - start < 1000);
      self.postMessage({ id, benchmark: { warmup, samples, milliseconds: (performance.now() - start) / samples } });
      return;
    }
    reply.data = once();
  } catch (err) {
    engine = undefined;
    reply.error =
      "Translation failed. Try a smaller expression. " + String(err);
  }
  self.postMessage(reply);
};
