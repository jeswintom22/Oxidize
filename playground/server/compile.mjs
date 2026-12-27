// Only the trusted translator writes compiler input. Never run the returned module here.
import { execFile } from "node:child_process";
import { promisify } from "node:util";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {fileURLToPath} from "node:url";
const run = promisify(execFile);
const cli = join(
  fileURLToPath(new URL("../../target/debug/", import.meta.url)),
  process.platform === "win32" ? "oxidize.exe" : "oxidize",
);
let active = 0;
export async function compile(req, res) {
  const fail = (status, message) => {
    res.writeHead(status, { "Content-Type": "text/plain;charset=utf-8" });
    res.end(message);
  };
  res.setHeader("Cache-Control", "no-store");
  if (
    req.method !== "POST" ||
    req.headers["content-type"] !== "application/json" ||
    req.headers["x-oxidize"] !== "compile"
  )
    return fail(400, "Expected a playground compilation request.");
  if (
    req.headers["sec-fetch-site"] &&
    req.headers["sec-fetch-site"] !== "same-origin"
  )
    return fail(403, "Same-origin requests only.");
  if (active >= 2) return fail(429, "Compiler busy. Try again shortly.");
  active++;
  let dir;
  try {
    let size = 0;
    const chunks = [];
    for await (const chunk of req) {
      size += chunk.length;
      if (size > 200000) return fail(413, "Input is too large.");
      chunks.push(chunk);
    }
    let data;
    try {
      data = JSON.parse(Buffer.concat(chunks).toString());
    } catch {
      return fail(400, "Invalid request.");
    }
    const source = data?.source;
    if (
      typeof source !== "string" ||
      !source.trim() ||
      Buffer.byteLength(source) > 32768
    )
      return fail(400, "Expected Python up to 32 KiB.");
    dir = await mkdtemp(join(tmpdir(), "oxidize-compile-"));
    const opts = {
      cwd: dir,
      windowsHide: true,
      timeout: 5000,
      maxBuffer: 256 * 1024,
    };
    await writeFile(join(dir, "main.py"), source);
    try {
      await run(cli, ["main.py", "--output", "main.rs"], opts);
    } catch (e) {
      return fail(
        422,
        e.code === "ENOENT"
          ? "Build the Oxidize CLI first."
          : "The server could not translate this Python. Check the source or refresh the page.",
      );
    }
    const rust = await readFile(join(dir, "main.rs"), "utf8");
    if (Buffer.byteLength(rust) > 262144)
      return fail(413, "Generated Rust exceeds the compile limit.");
    try {
      await run(
        "rustc",
        [
          "--edition=2021",
          "--target",
          "wasm32-wasip1",
          "--cap-lints=allow",
          "-C",
          "link-arg=--max-memory=67108864",
          "main.rs",
          "-o",
          "program.wasm",
        ],
        { ...opts, timeout: 15000 },
      );
    } catch (e) {
      return fail(
        422,
        e.stderr?.slice(0, 4096) ||
          "Rust compilation failed or timed out. Check rustc and the wasm32-wasip1 target.",
      );
    }
    const wasm = await readFile(join(dir, "program.wasm"));
    res.writeHead(200, {
      "Content-Type": "application/wasm",
      "X-Oxidize-Source": (await import("node:crypto"))
        .createHash("sha256")
        .update(rust)
        .digest("hex"),
    });
    res.end(wasm);
  } catch {
    if (!res.headersSent) fail(500, "The compiler is unavailable.");
  } finally {
    active--;
    if (dir)
      await rm(dir, { force: true, recursive: true, maxRetries: 3 }).catch(
        () => {},
      );
  }
}
