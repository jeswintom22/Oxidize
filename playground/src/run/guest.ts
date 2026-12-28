import { WASI, File, OpenFile, ConsoleStdout } from "@bjorn3/browser_wasi_shim";
import { interactivePython } from "./interactive";

// Each run has a new worker, three streams and no preopened filesystem.
self.onmessage = async ({
  data: { program, stdin, source, supplied },
}: MessageEvent<{
  program: ArrayBuffer;
  stdin: string;
  source?: string;
  supplied?: number;
}>) => {
  const buffers: Uint8Array[][] = [[], []];
  let bytes = 0;
  let transcript = "";
  let outputOffset = 0;
  let pendingEvent = "";
  let prompts: string[] | undefined;
  const prefix =
    supplied === undefined ? undefined : `\x1e${crypto.randomUUID()} `;
  const decodeEvents = new TextDecoder();
  const readEvents = (chunk: Uint8Array) => {
    pendingEvent += decodeEvents.decode(chunk, { stream: true });
    const lines = pendingEvent.split("\n");
    pendingEvent = lines.pop()!;
    for (const line of lines) {
      if (!prefix || !line.startsWith(prefix)) continue;
      const event = JSON.parse(line.slice(prefix.length)) as
        { answer: string } | { prompts: string[] };
      if ("prompts" in event) {
        prompts = event.prompts;
      } else {
        transcript +=
          decode(buffers[0].slice(outputOffset)) + event.answer + "\n";
        outputOffset = buffers[0].length;
      }
    }
  };
  const stream = (index: number) =>
    new ConsoleStdout((b) => {
      bytes += b.length;
      if (bytes > 65536) throw Error("Stopped after 64 KiB of output.");
      buffers[index].push(b.slice());
      if (index === 1 && prefix) readEvents(b);
    });
  let exit = 1,
    problem = "";
  try {
    const args =
      source === undefined
        ? ["main"]
        : supplied === undefined
          ? ["python", "-B", "-S", "-c", source]
          : [
              "python",
              "-B",
              "-S",
              "-c",
              interactivePython,
              source,
              String(supplied),
              prefix!,
            ];
    const wasi = new WASI(
      args,
      ["PYTHONUTF8=1", "PYTHONHASHSEED=0"],
      [
        new OpenFile(
          new File(new TextEncoder().encode(stdin), { readonly: true }),
        ),
        stream(0),
        stream(1),
      ],
      { debug: false },
    );
    const { instance } = await WebAssembly.instantiate(program, {
      wasi_snapshot_preview1: wasi.wasiImport,
    });
    exit = wasi.start(instance as Parameters<WASI["start"]>[0]);
  } catch (err) {
    problem = String(err);
  }
  function decode(chunks: Uint8Array[]) {
    const decoder = new TextDecoder();
    return (
      chunks.map((c) => decoder.decode(c, { stream: true })).join("") +
      decoder.decode()
    );
  }
  const stderr = decode(buffers[1]);
  const programError = prefix
    ? stderr
        .split("\n")
        .filter((line) => !line.startsWith(prefix))
        .join("\n")
    : stderr;
  self.postMessage({
    exit,
    stdout: decode(buffers[0]),
    stderr: [programError, problem].filter(Boolean).join("\n"),
    ...(supplied === undefined
      ? {}
      : {
          transcript: transcript + decode(buffers[0].slice(outputOffset)),
          prompts,
        }),
  });
};
