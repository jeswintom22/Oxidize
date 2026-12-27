import { useLayoutEffect, useRef, useState, type CSSProperties } from "react";

// The resting silhouette is centered near (21, 26) in a 48px cell.
// Keep one anchor for every frame, including gestures that extend outside it.
export function useScale(enabled: boolean) {
  const slot = useRef<HTMLDivElement>(null);
  const [style, set] = useState<CSSProperties>({});
  useLayoutEffect(() => {
    const drawer = slot.current?.closest(".content");
    if (!enabled || !drawer) return;
    const resize = () => {
      const w = drawer.clientWidth,
        h = drawer.clientHeight;
      const phone = w <= 760;
      const scale = phone
        ? w >= 360
          ? 2
          : 1
        : Math.max(
            2,
            Math.min(Math.floor((h - 8) / 38), Math.floor(w / 185), 10) - 1,
          );
      const side = phone ? 44 * scale : Math.min(h, Math.floor(w * 0.29));
      set({
        "--cell": 48 * scale + "px",
        "--fleck-width": side + "px",
        "--fleck-height": side + "px",
        "--fleck-left": Math.round(side / 2 - 21 * scale) + "px",
        "--fleck-top": Math.round(side / 2 - 26 * scale) + "px",
      } as CSSProperties);
    };
    resize();
    const observer = new ResizeObserver(resize);
    observer.observe(drawer);
    return () => observer.disconnect();
  }, [enabled]);
  return { slot, style };
}
