import { BookOpen, FlaskConical, Search } from "lucide-react";
import { useState } from "react";
import { type Mode } from "../fleck/Fleck";
import examples from "../verified.json";
import { ExampleLibrary } from "./ExampleLibrary";
import { TopicRoadmap } from "./TopicRoadmap";
import { readCompletedTopics } from "./topicProgress";
import { topics } from "./topics";
import "./learn.css";

const recordedExamples: Record<string, { title: string; description: string; group: string }> = {
  arguments: {
    group: "Functions",
    title: "Function arguments and defaults",
    description: "Call the same Python function with positional and keyword arguments, then see how Rust passes every value explicitly.",
  },
  builtins: {
    group: "Collections",
    title: "Python built-ins and Rust iterators",
    description: "Compare sorting, reversing, and truth checks with the methods Rust uses to work through a list.",
  },
  sets: {
    group: "Collections",
    title: "Sets and frozen sets",
    description: "See how Rust represents sets and expresses membership, unions, intersections, and differences.",
  },
  match: {
    group: "Control flow",
    title: "Pattern matching",
    description: "Compare Python’s match statement with Rust match arms that handle alternatives, guards, and the default case.",
  },
};

const cards = examples.map(example => {
  const topic = topics.find(topic => topic.id === example.id);
  const notes = recordedExamples[example.id];
  return {
    ...example,
    title: topic?.title ?? notes?.title ?? example.id,
    description: topic?.why ?? notes?.description,
    group: topic?.group ?? notes?.group ?? "Other",
    href: `#/editor/example/${example.id}`,
  };
});

export function LearnIndex({ motion, onCompact, initialLibrary: library = false }: {
  motion: Mode;
  onCompact: (compact: boolean) => void;
  initialLibrary?: boolean;
}) {
  const [query, setQuery] = useState("");
  const [completed] = useState(() => readCompletedTopics());
  const filter = query.trim().toLowerCase();
  return <main className={library ? "learn-gallery library" : "learn-gallery"} onScroll={event => onCompact(event.currentTarget.scrollTop > 48)}>
    <div className="learn-gallery-inner">
      <div className="gallery-heading">
        <div>
          <h1>Learn Rust through Python</h1>
          {!library && <p>Explore concepts, compare code and try recorded examples.</p>}
        </div>
      </div>
      <div className={"gallery-tabs" + (library ? " library-selected" : "")}>
        <button className={!library ? "active" : ""} aria-pressed={!library} onClick={() => { location.hash = "/learn"; }}><BookOpen /> Topics</button>
        <button className={library ? "active" : ""} aria-pressed={library} onClick={() => { location.hash = "/library"; }}><FlaskConical /> Example library</button>
        <span className="tab-indicator" aria-hidden="true" />
      </div>
      {library ? <ExampleLibrary cards={cards} motion={motion} /> : <>
        <label className="gallery-search">
          <Search />
          <span className="floating-label">Search topics</span>
          <input type="search" aria-label="Search topics" placeholder=" " value={query} onChange={event => setQuery(event.target.value)} />
        </label>
        <TopicRoadmap filter={filter} completed={completed} staticMotion={motion === "static"} />
      </>}
    </div>
  </main>;
}
