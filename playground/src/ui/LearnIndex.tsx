import { BookOpen, FlaskConical, Search } from "lucide-react";
import { useState } from "react";
import { type Mode } from "../fleck/Fleck";
import examples from "../verified.json";
import { LearnCardSwap } from "./LearnCardSwap";
import { TopicRoadmap } from "./TopicRoadmap";
import { readCompletedTopics } from "./topicProgress";
import { topics } from "./topics";
import "./learn.css";

const recordedExamples: Record<string, { title: string; description: string }> = {
  arguments: {
    title: "Function arguments and defaults",
    description: "Call the same Python function with positional and keyword arguments, then see how Rust passes every value explicitly.",
  },
  builtins: {
    title: "Python built-ins and Rust iterators",
    description: "Compare sorting, reversing, and truth checks with the methods Rust uses to work through a list.",
  },
  sets: {
    title: "Sets and frozen sets",
    description: "See how Rust represents sets and expresses membership, unions, intersections, and differences.",
  },
  match: {
    title: "Pattern matching",
    description: "Compare Python’s match statement with Rust match arms that handle alternatives, guards, and the default case.",
  },
};

export function LearnIndex({ motion, onCompact, initialLibrary: library = false }: {
  motion: Mode;
  onCompact: (compact: boolean) => void;
  initialLibrary?: boolean;
}) {
  const [query, setQuery] = useState("");
  const [completed] = useState(() => readCompletedTopics());
  const filter = query.trim().toLowerCase();
  const cards = library ? examples.flatMap(example => {
    const topic = topics.find(topic => topic.id === example.id);
    const notes = recordedExamples[example.id];
    const title = topic?.title ?? notes?.title ?? example.id.replace(/[-_]+/g, " ").replace(/^./, letter => letter.toUpperCase());
    const description = topic?.why ?? notes?.description;
    if (!`${example.id} ${title} ${description ?? ""} ${example.source}`.toLowerCase().includes(filter)) return [];
    return [{ ...example, title, description, group: "Recorded example", href: `#/editor/example/${example.id}` }];
  }) : [];
  const searchLabel = library ? "Search examples" : "Search topics";

  return <main className="learn-gallery" onScroll={event => onCompact(event.currentTarget.scrollTop > 48)}>
    <div className="learn-gallery-inner">
      <div className="gallery-heading">
        <div>
          <h1>Learn Rust through Python</h1>
          <p>Explore concepts, compare code and try recorded examples.</p>
        </div>
      </div>
      <div className={"gallery-tabs" + (library ? " library-selected" : "")}>
        <button className={!library ? "active" : ""} aria-pressed={!library} onClick={() => { location.hash = "/learn"; }}><BookOpen /> Topics</button>
        <button className={library ? "active" : ""} aria-pressed={library} onClick={() => { location.hash = "/library"; }}><FlaskConical /> Example library</button>
        <span className="tab-indicator" aria-hidden="true" />
      </div>
      <label className="gallery-search">
        <Search />
        <span className="floating-label">{searchLabel}</span>
        <input type="search" aria-label={searchLabel} placeholder=" " value={query} onChange={event => setQuery(event.target.value)} />
      </label>
      {library ? (cards.length ? <LearnCardSwap key={filter} cards={cards} library={library} staticMotion={motion === "static"} />
        : <p role="status">No results found. Try a different search.</p>)
        : <TopicRoadmap filter={filter} completed={completed} staticMotion={motion === "static"} />}
    </div>
  </main>;
}
