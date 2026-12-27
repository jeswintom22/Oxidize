// The fragment stays in the browser when the page is requested. Anyone who
// receives the link can read the source, so sharing is an explicit action.
const limit = 6000;
export function shareUrl(source: string): string | undefined {
  const bytes = new TextEncoder().encode(source);
  if (bytes.length > limit) return undefined;
  let binary = "";
  for (const byte of bytes) binary += String.fromCharCode(byte);
  const payload = btoa(binary).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  return `${location.origin}${location.pathname}${location.search}#/share/${payload}`;
}
export function readShare(hash: string): string | undefined {
  if (!hash.startsWith("#/share/")) return undefined;
  const payload = hash.slice(8);
  if (payload.length > Math.ceil(limit * 4 / 3) || !/^[A-Za-z0-9_-]*$/.test(payload)) return undefined;
  try {
    const binary = atob(payload.replace(/-/g, "+").replace(/_/g, "/"));
    if (binary.length > limit) return undefined;
    return new TextDecoder("utf-8", { fatal: true }).decode(Uint8Array.from(binary, c => c.charCodeAt(0)));
  } catch {
    return undefined;
  }
}
