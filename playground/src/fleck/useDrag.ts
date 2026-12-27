import { useRef, useState, type PointerEvent, type CSSProperties } from "react";

type Grip = {
  id: number;
  x: number;
  y: number;
  rect: DOMRect;
  moving: boolean;
};
type Reaction = "dragging" | "landing" | "click-reaction" | null;

// Keep the layout slot in place while the sprite follows the captured pointer.
export function useDrag() {
  const grip = useRef<Grip | null>(null);
  const suppressClick = useRef(false);
  const [reaction, set] = useState<Reaction>(null);
  const [style, position] = useState<CSSProperties>();
  function start(e: PointerEvent<HTMLButtonElement>) {
    if (!e.isPrimary || e.button !== 0) return;
    const rect = e.currentTarget
      .querySelector("canvas")!
      .getBoundingClientRect();
    grip.current = {
      id: e.pointerId,
      x: e.clientX,
      y: e.clientY,
      rect,
      moving: false,
    };
    suppressClick.current = false;
    e.currentTarget.setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent<HTMLButtonElement>) {
    const g = grip.current;
    if (!g || g.id !== e.pointerId) return;
    const dx = e.clientX - g.x,
      dy = e.clientY - g.y;
    if (!g.moving && Math.hypot(dx, dy) < 5) return;
    g.moving = true;
    suppressClick.current = true;
    set("dragging");
    position({
      position: "fixed",
      left: Math.round(g.rect.left + dx),
      top: Math.round(g.rect.top + dy),
      bottom: "auto",
      zIndex: 100,
      transform: "none",
    });
  }
  function end(e: PointerEvent<HTMLButtonElement>) {
    const g = grip.current;
    if (!g || g.id !== e.pointerId) return;
    grip.current = null;
    if (g.moving) {
      position(undefined);
      set("landing");
    }
  }
  return {
    style,
    reaction,
    finish: () => set(null),
    handlers: {
      onPointerDown: start,
      onPointerMove: move,
      onPointerUp: end,
      onPointerCancel: end,
      onLostPointerCapture: end,
      onClick: (e: React.MouseEvent) => {
        if (!suppressClick.current || e.detail === 0) set("click-reaction");
        suppressClick.current = false;
      },
    },
  };
}
