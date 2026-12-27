import { useCallback, useEffect, useRef, useState, type CSSProperties, type KeyboardEvent } from "react";
import { ArrowLeft, ArrowRight, ArrowUpRight } from "lucide-react";

export type TravelerCard = {
  id: string; title: string; group: string; description: string; href: string;
  source?: string; rust?: string;
};

export function CardTraveler({ cards, library }: { cards: TravelerCard[]; library: boolean }) {
  const [active, setActive] = useState(0);
  const rail = useRef<HTMLDivElement>(null);
  const touchStart = useRef<{ x: number; y: number } | null>(null);
  const wheelTime = useRef({ time: 0, direction: 0 });
  const count = cards.length;
  const go = useCallback((index: number) => {
    if (count) setActive(((index % count) + count) % count);
  }, [count]);
  const step = useCallback((direction: number) => {
    if (count) setActive(i => ((i + direction) % count + count) % count);
  }, [count]);
  useEffect(() => {
    const el = rail.current;
    if (!el) return;
    const wheel = (e: WheelEvent) => {
      const delta = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
      if (Math.abs(delta) < 12 || count < 2) return;
      // Let the page continue scrolling at either end of the collection.
      if ((delta < 0 && active === 0) || (delta > 0 && active === count - 1)) return;
      e.preventDefault();
      const now = performance.now();
      const direction = delta > 0 ? 1 : -1;
      if (direction === wheelTime.current.direction && now - wheelTime.current.time < 400) return;
      wheelTime.current = { time: now, direction };
      step(direction);
    };
    el.addEventListener("wheel", wheel, { passive: false });
    return () => el.removeEventListener("wheel", wheel);
  }, [active, count, step]);
  function onKeyDown(e: KeyboardEvent) {
    if (e.altKey || e.ctrlKey || e.metaKey || !count) return;
    if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
      e.preventDefault(); step(e.key === "ArrowLeft" ? -1 : 1);
      rail.current?.focus({ preventScroll: true });
    } else if (e.key === "Home" || e.key === "End") {
      e.preventDefault(); go(e.key === "Home" ? 0 : count - 1);
    }
  }
  function position(index: number) {
    const forward = (index - active + count) % count;
    const offset = forward > count / 2 ? forward - count : forward;
    return offset === 0 ? "center" : offset === -1 ? "left" : offset === 1 ? "right" : offset < 0 ? "far-left" : "far-right";
  }
  if (!count) return null;
  return <section className="traveler" aria-label={library ? "Example carousel" : "Topic carousel"}>
    <div className="traveler-rail" ref={rail} tabIndex={0} onKeyDown={onKeyDown}
      aria-label="Browse cards with arrow keys"
      onTouchStart={e => { touchStart.current = { x: e.touches[0].clientX, y: e.touches[0].clientY }; }}
      onTouchEnd={e => {
        if (!touchStart.current) return;
        const dx = e.changedTouches[0].clientX - touchStart.current.x;
        const dy = e.changedTouches[0].clientY - touchStart.current.y;
        if (Math.abs(dx) > 45 && Math.abs(dx) > Math.abs(dy)) step(dx < 0 ? 1 : -1);
        touchStart.current = null;
      }}
      onTouchCancel={() => { touchStart.current = null; }}>
      {cards.map((card, index) => {
        const pos = position(index);
        const selected = index === active;
        return <article key={card.id} className="traveler-card" data-position={pos} data-active={selected}
          aria-hidden={pos.startsWith("far") ? true : undefined}>
          <div className="traveler-cover">
            <div className="traveler-code python-cover"><span>Python</span><pre>{card.source || ""}</pre></div>
            <div className="traveler-code rust-cover"><span>Rust</span><pre>{card.rust || ""}</pre></div>
          </div>
          <div className="traveler-copy">
            <span className="traveler-group">{card.group}</span>
            <h2>{card.title}</h2>
            <p>{card.description}</p>
            {selected && <a className="traveler-open" href={card.href}>
              {library ? "Open in editor" : "Open topic"} <ArrowUpRight />
            </a>}
          </div>
          {!selected && !pos.startsWith("far") &&
            <button className="traveler-select" aria-label={`Show ${card.title}`} onClick={() => go(index)} />}
        </article>;
      })}
    </div>
    <div className="traveler-controls">
      <button aria-label="Previous card" disabled={count < 2} onClick={() => step(-1)}><ArrowLeft /></button>
      <span role="status" aria-live="polite">{active + 1} of {count}</span>
      <button aria-label="Next card" disabled={count < 2} onClick={() => step(1)}><ArrowRight /></button>
    </div>
  </section>;
}
