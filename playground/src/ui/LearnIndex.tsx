import { BookOpen, Braces, Code2, GitBranch, Layers, List, Search, ArrowUpRight, FlaskConical, GalleryHorizontal, LayoutGrid } from "lucide-react";
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type PointerEvent } from "react";
import { topics } from "./topics";
import examples from "../verified.json";
import { type Mode } from "../fleck/Fleck";
import { CardTraveler } from "./CardTraveler";
import "./learn.css";

export function LearnIndex({ back, motion, onCompact, initialLibrary = false }: { back: () => void; motion: Mode; onCompact: (compact: boolean) => void; initialLibrary?: boolean }) {
  const [query, setQuery] = useState("");
  const [library, setLibrary] = useState(initialLibrary);
  const [view, setView] = useState<"travel" | "grid">("travel");
  const grid = useRef<HTMLDivElement>(null);
  const previous = useRef(new Map<string, DOMRect>());
  const reduced = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
  function capture() {
    previous.current.clear();
    grid.current?.querySelectorAll<HTMLElement>("[data-card]").forEach(card => {
      previous.current.set(card.dataset.card!, card.getBoundingClientRect());
      card.getAnimations().forEach(animation => animation.cancel());
    });
  }
  function search(value: string) { capture(); setQuery(value); }
  function chooseLibrary(value: boolean) {
    capture();
    setLibrary(value);
    setQuery("");
    location.hash = value ? "/library" : "/learn";
  }
  useLayoutEffect(() => {
    if (!reduced()) grid.current?.querySelectorAll<HTMLElement>("[data-card]").forEach(card => {
      const before = previous.current.get(card.dataset.card!);
      if (!before) return;
      const after = card.getBoundingClientRect();
      const x = before.x - after.x, y = before.y - after.y;
      if (x || y) card.animate(
        [{ transform: `translate(${x}px, ${y}px)` }, { transform: "translate(0, 0)" }],
        { duration: 240, easing: "cubic-bezier(.2,.8,.2,1)" },
      );
    });
    previous.current.clear();
  }, [query, library]);
  useEffect(() => {
    if (reduced() || !("IntersectionObserver" in window)) return;
    const observer = new IntersectionObserver(entries => {
      for (const entry of entries) if (entry.isIntersecting) {
        const card = entry.target as HTMLElement;
        card.style.setProperty("--reveal-delay", `${(Number(card.dataset.order) % 3) * 45}ms`);
        card.classList.add("revealed");
        observer.unobserve(card);
      }
    }, { threshold: .15 });
    grid.current?.querySelectorAll(".topic-card").forEach(card => observer.observe(card));
    return () => observer.disconnect();
  }, [query, library]);
  function spotlight(e: PointerEvent<HTMLDivElement>) {
    if (e.pointerType !== "mouse" || reduced()) return;
    const card = (e.target as Element).closest<HTMLElement>(".topic-card");
    if (!card) return;
    const rect = card.getBoundingClientRect();
    card.style.setProperty("--spot-x", `${e.clientX - rect.left}px`);
    card.style.setProperty("--spot-y", `${e.clientY - rect.top}px`);
  }
  const filtered = topics.filter(t => `${t.title} ${t.group} ${t.why}`.toLowerCase().includes(query.trim().toLowerCase()));
  const cases = examples.filter(e => `${topics.find(t => t.id === e.id)?.title ?? e.id} ${e.source}`.toLowerCase().includes(query.trim().toLowerCase()));
  const travelCards = useMemo(() => library
    ? examples.filter(e => `${topics.find(t => t.id === e.id)?.title ?? e.id} ${e.source}`.toLowerCase().includes(query.trim().toLowerCase())).map(e => ({
      id: e.id, title: topics.find(t => t.id === e.id)?.title ?? e.id,
      group: "Recorded example", description: "Open this recorded Python and Rust pair in the editor.",
      href: `#/editor/example/${e.id}`, source: e.source, rust: e.rust,
    }))
    : topics.filter(t => `${t.title} ${t.group} ${t.why}`.toLowerCase().includes(query.trim().toLowerCase())).map(t => ({
      id: t.id, title: t.title, group: t.group, description: t.why,
      href: `#/learn/${t.id}`, source: t.example.source, rust: t.example.rust,
    })), [library, query]);
  const icons = [Code2, Braces, Layers, GitBranch, List, BookOpen];
  return (
    <main className="learn-gallery" onScroll={e => onCompact(e.currentTarget.scrollTop > 48)}>
      <div className="learn-gallery-inner">
        <div className="gallery-heading">
          <div>
            <h1>Learn Rust through Python</h1>
            <p>Explore concepts, compare code and try recorded examples.</p>
            <button className="gallery-action" onClick={back}>Open playground <ArrowUpRight /></button>
          </div>
        </div>
        <div className={"gallery-tabs" + (library ? " library-selected" : "")}>
          <button className={!library ? "active" : ""} aria-pressed={!library} onClick={() => chooseLibrary(false)}><BookOpen /> Topics</button>
          <button className={library ? "active" : ""} aria-pressed={library} onClick={() => chooseLibrary(true)}><FlaskConical /> Example library</button>
          <span className="tab-indicator" aria-hidden="true" />
        </div>
        <label className="gallery-search">
          <Search />
          <span className="floating-label">{library ? "Search examples" : "Search topics"}</span>
          <input type="search" aria-label={library ? "Search examples" : "Search topics"} placeholder=" " value={query} onChange={e => search(e.target.value)} />
        </label>
        <div className="gallery-view-switch" aria-label="Card view">
          <button aria-pressed={view === "travel"} onClick={() => setView("travel")}><GalleryHorizontal /> Browse cards</button>
          <button aria-pressed={view === "grid"} onClick={() => setView("grid")}><LayoutGrid /> Grid</button>
        </div>
        {view === "travel" && <CardTraveler key={`${library}:${query}`} cards={travelCards} library={library} />}
        {view === "grid" && <div className="topic-grid" ref={grid} onPointerMove={spotlight}>
        {!library && filtered.map((t, order) => {
            const index = topics.indexOf(t);
            const Icon = icons[index % icons.length];
            return (
              <a className="topic-card" data-card={t.id} data-order={order} href={`#/learn/${t.id}`} key={t.id}>
                <span className="topic-icon"><Icon /></span>
                <span className="topic-group">{t.group}</span>
                <strong>{t.title}</strong>
                <ArrowUpRight className="topic-arrow" />
              </a>
            );
          })}
        {library && cases.map((e, order) => <a className="topic-card" data-card={e.id} data-order={order} key={e.id} href={`#/editor/example/${e.id}`}>
            <span className="topic-icon"><FlaskConical /></span>
            <span className="topic-group">Recorded example</span>
            <strong>{topics.find(t => t.id === e.id)?.title ?? e.id}</strong>
          </a>)}
        </div>}
        {!(library ? cases.length : filtered.length) && <p role="status">No results found. Try a different search.</p>}
      </div>
    </main>
  );
}
