import { useEffect, useRef, useState } from "react";
import { useDrag } from "./useDrag";
import { useScale } from "./useScale";
export type Mode = "animated" | "static" | "hidden";
type Clip = {
  title: string;
  loop: boolean;
  frameDurationMs: number;
  frameCount: number;
  frames: { x: number; y: number; w: number; h: number }[];
};
type Clips = Record<string, Clip>;
const sheet = new Image();
sheet.src = import.meta.env.BASE_URL + "fleck/Fleck-Sprites.png";
const assets = Promise.all([
  fetch(import.meta.env.BASE_URL + "fleck/Fleck.json").then((r) => r.json()),
  sheet.decode(),
]).then(([data]) => data.animations as Clips);

export function frameAt(clip: Clip, elapsed: number) {
  const frame = Math.floor(elapsed / clip.frameDurationMs);
  return clip.loop
    ? frame % clip.frameCount
    : Math.min(frame, clip.frameCount - 1);
}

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
  const { slot, style } = useScale(!logo && !preview && motion !== "hidden");
  const [missing, setMissing] = useState(false);
  useEffect(() => {
    const node = canvas.current;
    if (!node || motion === "hidden") return;
    let disposed = false,
      raf = 0;
    const media = matchMedia("(prefers-reduced-motion: reduce)");
    const play = () => {
      cancelAnimationFrame(raf);
      assets
        .then((clips) => {
          if (disposed) return;
          const ctx = node.getContext("2d")!;
          ctx.imageSmoothingEnabled = false;
          let id = reaction ?? clip;
          let start = performance.now(),
            last = -1;
          function draw(time: number) {
            const anim = clips[id] || clips.idle;
            const frame = frameAt(anim, Math.max(0, time - start));
            if (last !== frame) {
              const { x, y, w, h } = anim.frames[frame];
              ctx.clearRect(0, 0, 48, 48);
              ctx.drawImage(sheet, x, y, w, h, 0, 0, 48, 48);
              node!.dataset.clip = id;
              node!.dataset.frame = String(frame);
              last = frame;
            }
            if (logo || motion === "static" || media.matches) {
              if (reaction && reaction !== "dragging") drag.finish();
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
        })
        .catch(() => {
          if (!disposed) setMissing(true);
        });
    };
    play();
    media.addEventListener("change", play);
    return () => {
      disposed = true;
      cancelAnimationFrame(raf);
      media.removeEventListener("change", play);
    };
  }, [clip, motion, reaction, preview, rest, logo]);
  if (motion === "hidden") return null;
  if (missing) return <span>Fleck unavailable</span>;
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
    <div
      className="fleck-slot"
      data-dragging={reaction === "dragging"}
      style={style}
      ref={slot}
    >
      {motion === "static" ? (
        art
      ) : (
        <button
          className="fleck"
          aria-label="Say hello to Fleck"
          title="Click to say hello or drag Fleck"
          {...drag.handlers}
        >
          {art}
        </button>
      )}
    </div>
  );
}
export function Gallery() {
  const [clips, setClips] = useState<Clips>({});
  const [selected, setSelected] = useState("idle");
  const [replay, setReplay] = useState(0);
  useEffect(() => {
    assets.then(setClips);
  }, []);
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
