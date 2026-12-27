import { WASI, File, OpenFile, ConsoleStdout } from "@bjorn3/browser_wasi_shim";

// Each run has a new worker, three streams and no preopened filesystem.
self.onmessage = async ({
  data: { program, stdin, source },
}: MessageEvent<{ program: ArrayBuffer; stdin: string; source?: string }>) => {
  const buffers: Uint8Array[][] = [[], []];
  let bytes = 0;
  const stream = (index: number) =>
    new ConsoleStdout((b) => {
      bytes += b.length;
      if (bytes > 65536) throw Error("Stopped after 64 KiB of output.");
      buffers[index].push(b.slice());
    });
  let exit = 1,
    problem = "";
  try {
    const args =
      source === undefined ? ["main"] : ["python", "-B", "-S", "-c", source];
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
  const decode = (chunks: Uint8Array[]) => {
    const decoder = new TextDecoder();
    return (
      chunks.map((c) => decoder.decode(c, { stream: true })).join("") +
      decoder.decode()
    );
  };
  self.postMessage({
    exit,
    stdout: decode(buffers[0]),
    stderr: [decode(buffers[1]), problem].filter(Boolean).join("\n"),
  });
};
