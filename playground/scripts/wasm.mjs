import { execFileSync } from "node:child_process";
import { copyFileSync, readFileSync, writeFileSync } from "node:fs";
execFileSync(
  "cargo",
  [
    "build",
    "--locked",
    "--release",
    "-p",
    "oxidize-wasm",
    "--target",
    "wasm32-unknown-unknown",
  ],
  { stdio: "inherit" },
);
copyFileSync(
  "../target/wasm32-unknown-unknown/release/oxidize_wasm.wasm",
  "public/oxidize.wasm",
);
execFileSync("cargo", ["build", "--locked", "-p", "oxidize"], {
  stdio: "inherit",
});

// Cap the pinned CPython WASI module's single linear memory at 64 MiB.
// Refuse a different section layout until its limits have been reviewed.
const python = readFileSync(
  "node_modules/@antonz/python-wasi/dist/python.wasm",
);
let i = 8;
while (i < python.length && python[i] !== 5) {
  i++;
  let len = 0,
    shift = 0,
    b;
  do {
    b = python[i++];
    len |= (b & 127) << shift;
    shift += 7;
  } while (b & 128);
  i += len;
}
if (python.subarray(i, i + 6).toString("hex") !== "05040100a001")
  throw new Error("Review Python WASI memory limits");
const capped = Buffer.concat([
  python.subarray(0, i),
  Buffer.from([5, 6, 1, 1, 160, 1, 128, 8]),
  python.subarray(i + 6),
]);
if (!WebAssembly.validate(capped)) throw new Error("Invalid CPython build");
writeFileSync("public/python.wasm", capped);
copyFileSync(
  "node_modules/@antonz/python-wasi/LICENSE",
  "public/python-wasi-LICENSE.txt",
);
copyFileSync(
  "node_modules/@antonz/python-wasi/README.md",
  "public/python-wasi-NOTICE.txt",
);
