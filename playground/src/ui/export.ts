import { zipSync, strToU8 } from "fflate";
export function download(rust: string, cargo = false) {
  const project = cargo
    ? zipSync({
        "oxidize_demo/Cargo.toml": strToU8(
          '[package]\nname = "oxidize_demo"\nversion = "0.1.0"\nedition = "2021"\n',
        ),
        "oxidize_demo/src/main.rs": strToU8(rust),
        "oxidize_demo/README.md": strToU8(
          "Review src/main.rs, then run cargo run from this folder.\n",
        ),
      })
    : new Uint8Array();
  const a = document.createElement("a");
  a.href = URL.createObjectURL(
    cargo
      ? new Blob([new Uint8Array(project)], { type: "application/zip" })
      : new Blob([rust], { type: "text/plain;charset=utf-8" }),
  );
  a.download = cargo ? "oxidize_demo.zip" : "main.rs";
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}
