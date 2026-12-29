import { useEffect, useRef, useState } from "react";
import { useDrag } from "./useDrag";
import { type Clip, frameAt, resolveClip } from "./timing";
import { useAmbient } from "./useAmbient";
export { frameAt } from "./timing";
export type Mode = "animated" | "static" | "hidden";
type Clips = Record<string, Clip>;
declare const __FLECK_CLIPS__: Clips;
declare const __FLECK_SHEET__: string;
const clips = __FLECK_CLIPS__;
const sheet = new Image();
sheet.src = __FLECK_SHEET__;

export function Fleck({
  motion,
  clip = "idle",
  rest = "idle",
  preview = false,
  logo = false,
}: {
  motion: Mode;
  clip?: string;
  rest?: string;
  preview?: boolean;
  logo?: boolean;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const drag = useDrag();
  const { reaction } = drag;
  const ambient = useAmbient(!logo && !preview && motion === "animated", clip);
  const active = resolveClip(clip, reaction, ambient);
  useEffect(() => {
    const node = canvas.current;
    if (!node || motion === "hidden") return;
    let disposed = false,
      raf = 0,
      settle = 0;
    const media = matchMedia("(prefers-reduced-motion: reduce)");
    const play = () => {
      cancelAnimationFrame(raf);
      if (disposed || !sheet.naturalWidth) return;
      let ctx: CanvasRenderingContext2D | null = null;
      try {
        if (sheet.naturalWidth) ctx = node.getContext("2d");
      } catch {
        // Some browsers disable canvas. Use the same sprite as a CSS background.
      }
      if (ctx) ctx.imageSmoothingEnabled = false;
      let id = active;
      let start = performance.now(),
        last = -1;
      function draw(time: number) {
        const anim = clips[id] || clips.idle;
        const frame = frameAt(anim, Math.max(0, time - start));
        if (last !== frame) {
          const { x, y, w, h } = anim.frames[frame];
          if (ctx) {
            try {
              ctx.clearRect(0, 0, 48, 48);
              ctx.drawImage(sheet, x, y, w, h, 0, 0, 48, 48);
            } catch {
              ctx = null;
            }
          }
          if (!ctx) {
            const style = node!.style;
            style.backgroundImage = 'url("' + sheet.src + '")';
            style.backgroundSize =
              (sheet.naturalWidth / w) * 100 +
              "% " +
              (sheet.naturalHeight / h) * 100 +
              "%";
            style.backgroundPosition =
              (x / (sheet.naturalWidth - w)) * 100 +
              "% " +
              (y / (sheet.naturalHeight - h)) * 100 +
              "%";
          } else {
            node!.style.backgroundImage = "";
          }
          node!.dataset.clip = id;
          node!.dataset.frame = String(frame);
          last = frame;
        }
        if (logo || motion === "static" || media.matches) {
          if (reaction && reaction !== "dragging")
            settle = window.setTimeout(drag.finish, 900);
          return;
        }
        if (
          !anim.loop &&
          time - start >= anim.frameDurationMs * anim.frameCount
        ) {
          if (reaction) {
            drag.finish();
            return;
          }
          if (preview) return;
          id = rest;
          start = time;
          last = -1;
        }
        raf = requestAnimationFrame(draw);
      }
      draw(start);
    };
    if (sheet.complete && sheet.naturalWidth) play();
    else sheet.addEventListener("load", play);

    media.addEventListener("change", play);
    return () => {
      disposed = true;
      sheet.removeEventListener("load", play);
      cancelAnimationFrame(raf);
      window.clearTimeout(settle);
      media.removeEventListener("change", play);
    };
  }, [active, motion, reaction, drag.playback, preview, rest, logo]);
  if (motion === "hidden") return null;
  const art = (
    <canvas
      ref={canvas}
      style={drag.style}
      width={48}
      height={48}
      aria-label="Fleck"
    />
  );
  if (logo || preview) return art;
  return (
    <div className="fleck-slot" data-dragging={reaction === "dragging"}>
      <button
        className="fleck"
        aria-label="Say hello to Fleck"
        title="Click to say hello, click five times for a surprise, or drag Fleck"
        {...drag.handlers}
      >
        {art}
      </button>
    </div>
  );
}
export function Gallery() {
  const [selected, setSelected] = useState("idle");
  const [replay, setReplay] = useState(0);
  return (
    <section className="gallery">
      <Fleck key={replay} motion="animated" clip={selected} preview />
      <select
        aria-label="Fleck animation"
        value={selected}
        onChange={(e) => setSelected(e.target.value)}
      >
        {Object.entries(clips).map(([id, c]) => (
          <option key={id} value={id}>
            {c.title}
          </option>
        ))}
      </select>
      <button className="outline" onClick={() => setReplay(replay + 1)}>
        Replay
      </button>
    </section>
  );
}
