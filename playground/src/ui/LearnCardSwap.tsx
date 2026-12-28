import { useLayoutEffect, useRef, useState } from "react";
import { ArrowLeft, ArrowRight, ArrowUpRight } from "lucide-react";
import CardSwap, { Card, type CardSwapHandle } from "../components/ui/CardSwap.jsx";

export type LearnCard = {
  id: string;
  title: string;
  group: string;
  description?: string;
  href: string;
  source: string;
  rust: string;
};

export function LearnCardSwap({ cards, library, staticMotion }: {
  cards: LearnCard[];
  library: boolean;
  staticMotion: boolean;
}) {
  const [active, setActive] = useState(0);
  const [available, setAvailable] = useState(0);
  const container = useRef<HTMLDivElement>(null);
  const deck = useRef<CardSwapHandle>(null);

  useLayoutEffect(() => {
    const element = container.current!;
    const measure = () => setAvailable(element.clientWidth);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  if (!available) return <div ref={container} className="learn-card-stack" />;

  const compact = available < 600;
  const multiple = cards.length > 1;
  const mobileGutter = multiple ? (library ? 108 : 88) : 30;
  const width = Math.min(940, Math.max(180, available - (compact ? mobileGutter : 238)));

  return <div ref={container} className="learn-card-stack">
    <CardSwap
      ref={deck}
      className="learn-swap"
      label={library ? "Example card stack" : "Topic card stack"}
      width={width}
      height={compact ? 284 : 390}
      cardDistance={compact ? 25 : 45}
      verticalDistance={compact ? 22 : 29}
      depth={compact ? 35 : 52}
      skewAmount={compact ? 0 : 2}
      visibleCards={compact ? 2 : 3}
      autoplay={false}
      intro={false}
      parallax={0}
      hoverSpread={0}
      reducedMotion={staticMotion}
      extendedDrag={library}
      onChange={setActive}
    >
      {cards.map((card, index) => <Card key={card.id} className="learn-swap-card" aria-hidden={index !== active || undefined}>
        <div className="learn-swap-preview">
          <div className="learn-swap-python"><span>Python</span><pre>{card.source}</pre></div>
          <div className="learn-swap-rust"><span>Rust</span><pre>{card.rust}</pre></div>
        </div>
        <div className="learn-swap-copy">
          <span>{card.group}</span>
          <h2>{card.title}</h2>
          {card.description && <p>{card.description}</p>}
          {index === active && <a href={card.href} aria-label={`${library ? "Open in editor" : "Open topic"}: ${card.title}`}>
            {library ? "Open in editor" : "Open topic"} <ArrowUpRight aria-hidden="true" />
          </a>}
        </div>
      </Card>)}
    </CardSwap>
    {multiple && <>
      <button className="learn-swap-arrow learn-swap-prev" type="button" aria-label="Previous card" onClick={() => deck.current?.prev()}><ArrowLeft aria-hidden="true" /></button>
      <button className="learn-swap-arrow learn-swap-next" type="button" aria-label="Next card" onClick={() => deck.current?.next()}><ArrowRight aria-hidden="true" /></button>
    </>}
    <span className="learn-swap-position" role="status">{cards[active]?.title}, {active + 1} of {cards.length}</span>
  </div>;
}
