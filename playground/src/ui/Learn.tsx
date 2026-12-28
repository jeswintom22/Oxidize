import { useEffect, useMemo, useRef, useState } from "react";
import {
  ArrowLeft,
  ArrowRight,
  BookOpen,
  Check,
  ChevronRight,
  ExternalLink,
  Search,
  PanelLeftClose,
  PanelLeftOpen,
} from "lucide-react";
import { type Mode } from "../fleck/Fleck";
import { monaco } from "../editor/setup";
import { CopyButton, Language } from "./controls";
import { readCompletedTopics, saveTopicCompletion } from "./topicProgress";
import { topics } from "./topics";
import "./learn.css";

export function Code({
  language,
  text,
}: {
  language: "rust" | "python";
  text: string;
}) {
  const code = useMemo(() => {
    const lines = text.trimEnd().split("\n");
    return monaco.editor.tokenize(text.trimEnd(), language).map((tokens, i) => (
      <span className="book-line" key={i}>
        {tokens.map((token, j) => (
          <span
            key={token.offset}
            className={"book-" + token.type.split(".")[0]}
          >
            {lines[i].slice(token.offset, tokens[j + 1]?.offset)}
          </span>
        ))}
      </span>
    ));
  }, [text, language]);
  return (
    <section className="book-code">
      <div>
        <Language side={language} />
        {language === "python" ? "Python" : "Rust"}
        <CopyButton text={text} />
      </div>
      <pre tabIndex={0}>
        <code>{code}</code>
      </pre>
    </section>
  );
}

export function Learn({
  id,
  open,
  back,
  motion,
}: {
  id: string;
  open: (id: string) => void;
  back: () => void;
  motion: Mode;
}) {
  const [query, search] = useState("");
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [done, mark] = useState(() => readCompletedTopics());
  const found = topics.find((x) => x.id === id);
  const selected = found ?? topics[0];
  const index = topics.indexOf(selected);
  const filtered = topics.filter((t) =>
    [t.group, t.title, t.why, t.detail]
      .join(" ")
      .toLowerCase()
      .includes(query.toLowerCase().trim()),
  );
  const article = useRef<HTMLElement>(null);
  const manualChoice = useRef<HTMLElement | null>(null);
  useEffect(() => {
    article.current?.scrollTo(0, 0);
    article.current?.focus({ preventScroll: true });
  }, [id]);
  const completed = done.includes(selected.id);
  function toggle() {
    manualChoice.current = article.current;
    mark(saveTopicCompletion(selected.id, !completed, done));
  }
  useEffect(() => {
    const lesson = article.current;
    if (!lesson || !found || completed || manualChoice.current === lesson) return;

    let viewed: [number, number][] = [];
    let finishTimer: ReturnType<typeof setTimeout> | undefined;
    const atEnd = () => lesson.scrollHeight - lesson.scrollTop - lesson.clientHeight <= 20;
    const checkReading = () => {
      clearTimeout(finishTimer);
      if (document.visibilityState !== "visible") return;

      // Merge the portions of the lesson that have actually been in view.
      // Jumping to the footer leaves a gap until the skipped portion is visited.
      let start = Math.max(0, lesson.scrollTop);
      let end = start + lesson.clientHeight;
      viewed = viewed.filter(range => {
        if (range[1] + 12 < start || end + 12 < range[0]) return true;
        start = Math.min(start, range[0]);
        end = Math.max(end, range[1]);
        return false;
      });
      viewed.push([start, end]);

      if (!atEnd() || !viewed.some(([from, to]) => from <= 12 && to >= lesson.scrollHeight - 20)) return;
      const shortLesson = lesson.scrollHeight - lesson.clientHeight <= 20;
      finishTimer = setTimeout(() => {
        if (document.visibilityState === "visible" && atEnd() && manualChoice.current !== lesson) {
          mark(saveTopicCompletion(selected.id, true, done));
        }
      }, shortLesson ? 6000 : 1000);
    };

    lesson.addEventListener("scroll", checkReading, { passive: true });
    document.addEventListener("visibilitychange", checkReading);
    const size = new ResizeObserver(checkReading);
    size.observe(lesson);
    if (lesson.firstElementChild) size.observe(lesson.firstElementChild);
    checkReading();
    return () => {
      clearTimeout(finishTimer);
      lesson.removeEventListener("scroll", checkReading);
      document.removeEventListener("visibilitychange", checkReading);
      size.disconnect();
    };
  }, [completed, done, found, selected.id]);
  const pair = selected.example;
  const sections = [
    ["overview", "Overview"],
    ["examples", "Python and Rust"],
    ["changes", "What changes"],
    ["practice", "Practice"],
  ];
  function jump(section: string) {
    article.current?.querySelector(`[data-section="${section}"]`)?.scrollIntoView({ block: "start", behavior: "smooth" });
  }
  if (!found) return <main className="example-detail">
    <h1>Topic not found</h1>
    <a href="#/learn">Back to topics</a>
  </main>;
  return (
    <div className={"book" + (sidebarOpen ? "" : " sidebar-closed")}>
      <aside>
        <button className="sidebar-toggle" onClick={() => setSidebarOpen(!sidebarOpen)} aria-label={sidebarOpen ? "Collapse sidebar" : "Expand sidebar"} aria-expanded={sidebarOpen}>
          {sidebarOpen ? <PanelLeftClose /> : <PanelLeftOpen />}
        </button>
        <div className="book-sidebar-content">
        <a className="all-topics" href="#/learn"><ArrowLeft /> All topics</a>
        <div className="book-name">
          <BookOpen />
          Learn Rust{" "}
          <span>
            {done.length} / {topics.length}
          </span>
        </div>
        <label>
          <Search />
          <input
            type="search"
            placeholder="Search topics"
            aria-label="Search topics"
            value={query}
            onChange={(e) => search(e.target.value)}
          />
        </label>
        <select
          aria-label="Choose topic"
          value={selected.id}
          onChange={(e) => (location.hash = "/learn/" + e.target.value)}
        >
          {topics.map((t) => (
            <option key={t.id} value={t.id}>
              {t.title}
            </option>
          ))}
        </select>
        <div className="book-index">
          {filtered.length === 0 && (
            <p>No topics found. Try “list” or “loop”.</p>
          )}
          {[...new Set(filtered.map(t => t.group))].map(group => (
            <details key={group + selected.id} open={query ? true : group === selected.group}>
              <summary>{group}</summary>
              <div className="book-details-content">
              {filtered.filter(t => t.group === group).map(t => <div key={t.id}><a
                href={"#/learn/" + t.id}
                aria-current={t === selected ? "page" : undefined}
              >
                <span>
                  {done.includes(t.id) ? (
                    <Check />
                  ) : (
                    <BookOpen />
                  )}
                </span>
                {t.title}
              </a>
              {t.id === selected.id && <div className="subtopics">
                {sections.map(([key, title]) => <button key={key} onClick={() => jump(key)}>{title}</button>)}
              </div>}
              </div>)}
              </div>
            </details>
          ))}
        </div>
        </div>
      </aside>
      <article ref={article} key={id} tabIndex={-1}>
        <div className="book-inner">
          <div className="book-row">
            <button onClick={back}>
              <ArrowLeft />
              Back to editor
            </button>
            <a href="#/learn">All topics</a>
            <a
              href={
                "https://doc.rust-lang.org/book/" + selected.chapter + ".html"
              }
              target="_blank"
              rel="noreferrer"
            >
              The Rust Book <ExternalLink />
            </a>
          </div>
          <div className="book-title" data-section="overview">
            <div>
              <small>
                {selected.group} &nbsp; / &nbsp;{" "}
                {String(index + 1).padStart(2, "0")}
              </small>
              <h1>{selected.title}</h1>
              <p>{selected.why}</p>
            </div>
          </div>
          {selected.id === "hello" && (
            <details className="setup">
              <summary>Install Rust and create a project</summary>
              <p>
                Install{" "}
                <a href="https://rustup.rs/" target="_blank" rel="noreferrer">
                  rustup
                </a>
                . On Windows, follow the prompt for Visual Studio C++ Build
                Tools and the Windows SDK. On macOS, install the command line
                tools with xcode-select --install. On Linux, install a C
                compiler and linker using your package manager.
              </p>
              <p>
                Reopen your terminal. If rustc is missing, check that Cargo’s
                bin folder is on PATH. Use VS Code with rust-analyzer or{" "}
                <a
                  href="https://www.jetbrains.com/help/rust/register.html"
                  target="_blank"
                  rel="noreferrer"
                >
                  RustRover
                </a>{" "}
                with a non-commercial license for personal learning or a
                commercial license for paid work.
              </p>
              <pre>
                {
                  "rustc --version\ncargo --version\nrustup update\ncargo new hello_rust\ncd hello_rust\ncargo run"
                }
              </pre>
              <p>
                Replace src/main.rs with the Rust example below. Cargo.toml
                holds project metadata and dependencies. Use cargo check for
                type errors, cargo build for an executable, cargo test for
                tests, cargo fmt for formatting and cargo clippy for
                suggestions.
              </p>
            </details>
          )}
          <div className="book-pair" data-section="examples">
            <Code language="python" text={pair.source} />
            <Code language="rust" text={pair.rust} />
          </div>
          <div className="book-result">
            <span>
              <Check />
              Recorded output
            </span>
            <pre>{pair.pythonOutput.trimEnd()}</pre>
            <button className="run" onClick={() => open(selected.id)}>
              Open in editor <ArrowRight />
            </button>
          </div>
          <h2 data-section="changes">What changes in Rust</h2>
          <p>{selected.detail}</p>
          <div className="book-task" data-section="practice">
            <small>Try it</small>
            <p>{selected.task}</p>
            <details>
              <summary>Show answer</summary>
              <p>{selected.answer}</p>
            </details>
          </div>
          <div className="book-row bottom">
            <button
              className="outline"
              aria-pressed={completed}
              onClick={toggle}
            >
              <Check />
              {completed ? "Completed" : "Mark complete"}
            </button>
            {topics[index + 1] && (
              <a href={"#/learn/" + topics[index + 1].id}>
                Next · {topics[index + 1].title}
                <ChevronRight />
              </a>
            )}
          </div>
        </div>
      </article>
    </div>
  );
}
