import { useState, useEffect, useRef, type CSSProperties } from "react";
import { createRoot } from "react-dom/client";
import {
  Settings,
  Share2,
  Play,
  ChevronDown,
  BookOpen,
  Lightbulb,
  MemoryStick,
  FlaskConical,
  Terminal,
  ArrowRight,
  Check,
  AlertCircle,
  Menu,
  FilePlus2,
  History,
  CircleX,
  Square,
  Package,
  RotateCcw,
  Download,
  FolderOpen,
} from "lucide-react";
import "@fontsource-variable/inter";
import "@fontsource-variable/jetbrains-mono";
import { CodePane, type EditorActions } from "./editor/CodePane";
import { useTranslation } from "./engine/useTranslation";
import type { Position, Side } from "./engine/types";
import { Fleck, type Mode } from "./fleck/Fleck";
import { CopyButton, Steps, Language, Divider } from "./ui/controls";
import { Memory } from "./ui/Memory";
import { Tests, evidence } from "./ui/Tests";
import { Dialog, type Page } from "./ui/Dialog";
import examples from "./verified.json";
import { useRun } from "./run/useRun";
import { Output } from "./ui/Output";
import { Fix } from "./ui/Fix";
import { download } from "./ui/export";
import "./style.css";
import "./studio.css";

const lessons: Record<string, string> = {
  borrowing: "Borrowing a list",
  mutable: "Mutable borrowing",
  move: "Moving a vector",
  arithmetic: "Integer arithmetic",
  numbers: "Numbers and types",
  details: "Mixed lists",
  loops: "Loops and conditions",
  collections: "Dictionaries and functions",
  functions: "Sum even numbers",
};
const panels = {
  Explain: Lightbulb,
  Memory: MemoryStick,
  Output: Terminal,
  Tests: FlaskConical,
};
type Panel = keyof typeof panels;
const staticDemo = import.meta.env.VITE_STATIC_DEMO === "true";
const initial = { side: "python" as Side, line: 1, column: 1 };
function App() {
  const [draft, setDraft] = useState(
    () => sessionStorage.getItem("draft") ?? "",
  );
  const [example, setExample] = useState(examples[0]);
  const [learning, learn] = useState(false);
  const [lessonText, setLessonText] = useState(example.source);
  const source = learning ? lessonText : draft;
  const edit = learning ? setLessonText : setDraft;
  const [stdin, setInput] = useState("");
  const [lens, setLens] = useState(
    () => localStorage.getItem("lens") !== "off",
  );
  const editor = useRef<EditorActions>(null);
  const [revision, reset] = useState(0);
  useEffect(() => {
    if (!draft || draft.length > 32768) sessionStorage.removeItem("draft");
    else sessionStorage.setItem("draft", draft);
  }, [draft]);
  useEffect(() => {
    localStorage.setItem("lens", lens ? "on" : "off");
  }, [lens]);
  const [panel, setPanel] = useState<Panel>("Explain");
  const [page, show] = useState<Page | null>(null);
  const [side, setSide] = useState<Side>("python");
  const [linked, link] = useState(true);
  const [point, setPoint] = useState(initial);
  const [memStep, step] = useState(0);
  const [memIndex, setMem] = useState(0);
  const [split, setSplit] = useState(50);
  const [drawer, setDrawer] = useState(35);
  const [size, setSize] = useState(
    +(localStorage.getItem("size") || (innerWidth < 760 ? 13 : 16)),
  );
  const [mode, setMode] = useState<Mode>(
    (localStorage.getItem("motion") as Mode) || "animated",
  );
  const [shared, share] = useState("");
  const [welcome, greet] = useState(true);
  useEffect(() => {
    localStorage.setItem("size", String(size));
    localStorage.setItem("motion", mode);
  }, [size, mode]);
  useEffect(() => {
    const t = setTimeout(() => greet(false), 1400);
    return () => clearTimeout(t);
  }, []);
  const { pending, busy, data, rust, error } = useTranslation(source, revision);
  const diagnostic = data?.diagnostics[0];
  const failed = !!(diagnostic || error);
  const empty = !source.trim();
  const valid = !!data && !failed && !empty;
  const run = useRun(source, rust, stdin);
  const running = !!run.state?.phase;
  const issue = diagnostic || error;
  function revealError() {
    setPanel("Explain");
    setSide("python");
    if (diagnostic) editor.current?.goTo(diagnostic.span.start);
  }
  function applyFix() {
    setSide("python");
    setPanel("Explain");
    editor.current?.fix();
  }
  const record = learning && valid ? evidence(source, rust) : undefined;
  const maps = data?.mappings || [];
  const events = data?.memory || [];
  const event = events[memIndex] || events[0];
  const lineMatches = maps
    .map((m, i) => ({ i, span: m[point.side] }))
    .filter(
      ({ span: s }) => point.line >= s.start.line && point.line <= s.end.line,
    );
  const selected = (
    lineMatches.find(
      ({ span: s }) =>
        (point.line !== s.start.line || point.column >= s.start.column) &&
        (point.line !== s.end.line || point.column <= s.end.column),
    ) || lineMatches[0]
  )?.i;
  const index = panel === "Memory" && event ? event.steps[memStep] : selected;
  const current = maps[index ?? -1];
  const position = (i: number) => {
    if (maps[i]) setPoint({ side: "python", ...maps[i].python.start });
  };
  function select(next: Side, p: Position) {
    setPoint({ side: next, ...p });
    if (panel === "Memory") {
      const hit = events.findIndex((m) =>
        m.steps.some((i) => maps[i][next].start.line === p.line),
      );
      if (hit >= 0) {
        setMem(hit);
        step(
          events[hit].steps.findIndex(
            (i) => maps[i][next].start.line === p.line,
          ),
        );
      }
    }
  }
  function switchFile(isLesson: boolean, line = 1) {
    learn(isLesson);
    reset((n) => n + 1);
    setInput("");
    setPoint({ ...initial, line });
    setSide("python");
    setMem(0);
    step(0);
    setPanel("Explain");
  }
  function load(id: string) {
    const value = examples.find((e) => e.id === id)!;
    setExample(value);
    setLessonText(value.source);
    switchFile(
      true,
      id === "move" ? 2 : id === "mutable" ? 6 : id === "borrowing" ? 5 : 1,
    );
  }
  function goLearn() {
    if (!learning) switchFile(true, example.id === "borrowing" ? 5 : 1);
  }
  function replaceDraft(text: string) {
    if (
      draft &&
      draft !== text &&
      !window.confirm("Replace your current Python draft?")
    )
      return;
    setDraft(text);
    switchFile(false);
  }
  function open(p: Panel) {
    if (p === "Memory") {
      const hit = events.findIndex((m) => m.steps.includes(selected ?? -1));
      setMem(hit < 0 ? 0 : hit);
      step(0);
    } else if (panel === "Memory" && current) position(index!);
    setPanel(p);
  }

  function execute() {
    if (staticDemo) { setPanel("Output"); return; }
    if (running) {
      run.stop();
      return;
    }
    if (!valid) {
      revealError();
      return;
    }
    setPanel("Output");
    void run.start();
  }
  async function copySource() {
    try {
      await navigator.clipboard.writeText(source);
      share("Python copied");
    } catch {
      share("Copy failed");
    }
    setTimeout(() => share(""), 2000);
  }
  const clip = running
    ? "running-code"
    : failed
      ? diagnostic?.kind === "syntax"
        ? "syntax-error"
        : diagnostic?.kind === "ownership"
          ? "borrow-checker-error"
          : "confused"
      : busy
        ? "transpiling"
        : pending
          ? "typing"
          : welcome
            ? "greeting"
            : panel === "Memory"
              ? "inspecting-memory"
              : panel === "Output" && run.state
                ? run.state.error ||
                  run.state.rust?.exit ||
                  run.state.python?.exit
                  ? "compilation-error"
                  : "idle"
                : panel === "Tests"
                  ? record
                    ? "success"
                    : "idle"
                  : current?.event || "idle";
  const vars = {
    "--split": split + "%",
    "--drawer": drawer + "%",
  } as CSSProperties;
  return (
    <div
      className="app"
      style={vars}
      onKeyDownCapture={(e) => {
        if (page) return;
        if ((e.ctrlKey || e.metaKey) && e.key === "." && diagnostic?.hint) {
          e.preventDefault();
          e.stopPropagation();
          applyFix();
        }
        if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
          e.preventDefault();
          execute();
        }
      }}
    >
      <header>
        <div className="brand">
          <Fleck logo motion={mode} />
          Oxidize
        </div>
        <nav>
          <button
            className={!learning ? "active" : ""}
            onClick={() => {
              if (learning) switchFile(false);
            }}
          >
            Playground
          </button>
          <button className={learning ? "active" : ""} onClick={goLearn}>
            Learn Rust
          </button>
          <button onClick={() => show("Docs")}>Docs</button>
        </nav>
        <div className="actions">
          <button
            aria-label="Settings"
            className="settings"
            onClick={() => show("Settings")}
          >
            <Settings />
          </button>
          <button
            className="share outline"
            title="Copy Python to clipboard"
            onClick={copySource}
          >
            <Share2 />
            {shared || "Share"}
          </button>
          <button
            className="run"
            title={staticDemo ? "Execution requires a local compile service; see Output" : "Compile on this Oxidize server and run both programs in the browser (Ctrl+Enter)"}
            disabled={!running && (empty || pending)}
            onClick={execute}
          >
            {running ? (
              <>
                <Square fill="currentColor" />
                Stop
              </>
            ) : (
              <>
                <Play fill="currentColor" />
                Run
              </>
            )}
          </button>
          <button
            className="mobile"
            aria-label="Open menu"
            onClick={() => show("Menu")}
          >
            <Menu />
          </button>
        </div>
      </header>
      <div className="toolbar">
        {learning ? (
          <>
            <label className="picker">
              <BookOpen />
              <select
                aria-label="Example"
                value={example.id}
                onChange={(e) => load(e.target.value)}
              >
                {examples.map((ex) => (
                  <option key={ex.id} value={ex.id}>
                    {lessons[ex.id]}
                  </option>
                ))}
              </select>
              <ChevronDown />
            </label>
            {source !== example.source && (
              <button
                aria-label="Reset example"
                onClick={() => load(example.id)}
              >
                <RotateCcw />
              </button>
            )}
          </>
        ) : (
          <>
            <button
              className="outline new-file"
              onClick={() => replaceDraft("")}
            >
              <FilePlus2 />
              New
            </button>
            <input
              type="file"
              hidden
              id="load-file"
              accept=".py,.txt"
              onChange={async (e) => {
                const file = e.currentTarget.files?.[0];
                e.currentTarget.value = "";
                if (!file) return;
                if (file.size > 32768) {
                  window.alert("Choose a Python file up to 32 KiB.");
                  return;
                }
                const text = await file.text();
                replaceDraft(text.replace(/\r\n?/g, "\n"));
              }}
            />
            <button
              className="outline open-file"
              onClick={() => document.getElementById("load-file")?.click()}
            >
              <FolderOpen />
              Open .py
            </button>
          </>
        )}
        <div role="status" className={"live " + (pending ? "pending" : "")}>
          <i />
          {pending ? "Translating…" : "Live translation"}
        </div>
        <button
          className="toggle lens"
          role="switch"
          aria-checked={lens}
          onClick={() => setLens(!lens)}
        >
          Error Lens
          <i />
        </button>
        <button
          className="toggle"
          role="switch"
          aria-checked={linked}
          onClick={() => link(!linked)}
        >
          Link lines
          <i />
        </button>
      </div>
      <main>
        <section className={"editors showing-" + side}>
          <div className="mobile file-tabs">
            {(["python", "rust"] as Side[]).map((s) => (
              <button
                key={s}
                className={side === s ? "active" : ""}
                onClick={() => setSide(s)}
              >
                <Language side={s} />
                {s === "python" ? "Python" : "Rust"}
              </button>
            ))}
            {side === "rust" && (
              <>
                {failed && rust && <em>Last valid Rust</em>}
                <CopyButton text={rust} disabled={!valid} />
              </>
            )}
          </div>
          {(["python", "rust"] as Side[]).map((s) => (
            <div className={"pane " + s} key={s}>
              <div className="file">
                <span>
                  <Language side={s} />
                  {s === "python" ? "main.py" : "main.rs"}
                </span>
                {s === "rust" && (
                  <div className="exports">
                    {!valid && rust && (
                      <em>
                        <History />
                        Last valid Rust
                      </em>
                    )}
                    <button
                      title="Download Cargo project"
                      aria-label="Download Cargo project"
                      disabled={!valid}
                      onClick={() => download(rust, true)}
                    >
                      <Package />
                    </button>
                    <button
                      title="Save main.rs"
                      aria-label="Download Rust"
                      disabled={!valid}
                      onClick={() => download(rust)}
                    >
                      <Download />
                    </button>
                    <CopyButton text={rust} disabled={!valid} />
                  </div>
                )}
              </div>
              <div className="surface">
                <CodePane
                  side={s}
                  text={s === "python" ? source : rust}
                  fontSize={size}
                  onSelect={select}
                  onChange={s === "python" ? edit : undefined}
                  diagnostic={s === "python" ? diagnostic : undefined}
                  lens={lens}
                  actions={s === "python" ? editor : undefined}
                  revealError={diagnostic?.hint ? applyFix : revealError}
                  active={linked || point.side === s ? current?.[s] : undefined}
                />
                {empty && (
                  <span
                    className="placeholder"
                    style={{ fontSize: size, lineHeight: size + 11 + "px" }}
                  >
                    {s === "python"
                      ? "Write Python here…"
                      : "Generated Rust appears here"}
                  </span>
                )}
              </div>
            </div>
          ))}
          <Divider vertical value={split} set={setSplit} min={23} max={77} />
        </section>
        <Divider
          vertical={false}
          value={drawer}
          set={setDrawer}
          min={23}
          max={70}
        />
        <section className="drawer">
          <div className="tabbar">
            {(Object.keys(panels) as Panel[])
              .filter((p) => learning || p !== "Tests")
              .map((p) => {
                const Icon = panels[p];
                return (
                  <button
                    key={p}
                    className={p === panel ? "active" : ""}
                    onClick={() => open(p)}
                  >
                    <Icon />
                    {p}
                  </button>
                );
              })}
            {issue && (
              <button className="error-count" onClick={revealError}>
                <CircleX />1 error
              </button>
            )}
            {panel === "Explain" && maps.length > 0 && (
              <Steps
                index={index ?? -1}
                total={maps.length}
                onChange={position}
              />
            )}
            {panel === "Memory" && event && (
              <Steps index={memStep} total={3} onChange={step} />
            )}
          </div>
          <div className="content">
            {panel === "Explain" ? (
              <div className="explain">
                <div className="lesson-body">
                  <Fleck motion={mode} clip={clip} />
                  <div className="explanation" aria-live="polite">
                    {diagnostic ? (
                      <div className="location-error">
                        Python · Line {diagnostic.span.start.line}
                      </div>
                    ) : (
                      current && (
                        <div className="locations">
                          <span>Python {current.python.start.line}</span>
                          <ArrowRight />
                          <span>Rust {current.rust.start.line}</span>
                        </div>
                      )
                    )}
                    <h3>
                      {diagnostic?.hint?.title ||
                        (failed
                          ? diagnostic?.kind === "unsupported"
                            ? "Unsupported Python"
                            : "Check your Python"
                          : empty
                            ? "Start with Python"
                            : current?.title || "Select a line")}
                    </h3>
                    <p role={failed ? "alert" : undefined}>
                      {diagnostic?.message ||
                        error ||
                        (empty
                          ? "Type or open a Python file. Select a line to see how it translates to Rust."
                          : current?.explanation ||
                            "Choose a statement in either editor to see its Rust equivalent.")}
                    </p>
                  </div>
                </div>
                {diagnostic?.hint ? (
                  <Fix
                    source={source}
                    hint={diagnostic.hint}
                    apply={applyFix}
                  />
                ) : (
                  <div className="output">
                    <div className="label">
                      <Terminal />
                      Output
                      <span>
                        {empty
                          ? ""
                          : valid
                            ? "Prediction · not run"
                            : "Unavailable"}
                      </span>
                    </div>
                    <pre>
                      {empty
                        ? "Run to see both programs’ output."
                        : valid
                          ? (data?.prediction ??
                              "Run to compute the result.") ||
                            "No output"
                          : "—"}
                    </pre>
                  </div>
                )}
              </div>
            ) : (
              <div className="detail">
                <Fleck
                  motion={mode}
                  clip={clip}
                  rest={panel === "Memory" ? "inspecting-memory" : "idle"}
                />
                {panel === "Output" ? (
                  <Output
                    state={run.state}
                    stdin={stdin}
                    setInput={setInput}
                    valid={valid}
                  />
                ) : panel === "Memory" ? (
                  <div className="walk">
                    {events.length > 1 && (
                      <select
                        aria-label="Memory event"
                        value={memIndex}
                        onChange={(e) => {
                          setMem(+e.target.value);
                          step(0);
                        }}
                      >
                        {events.map((m, i) => (
                          <option key={i} value={i}>
                            {m.owner} → {m.result}
                          </option>
                        ))}
                      </select>
                    )}
                    <Memory event={event} step={memStep} />
                  </div>
                ) : (
                  <Tests
                    record={record}
                    failed={failed}
                    pending={pending}
                    openDocs={() => show("Docs")}
                  />
                )}
              </div>
            )}
          </div>
        </section>
      </main>
      <footer>
        <span>
          {failed ? <AlertCircle /> : <Check />}
          {failed
            ? "Needs attention"
            : pending
              ? "Updating"
              : empty
                ? "Ready"
                : "Translated locally"}
        </span>
        <span>Spaces: 4</span>
        <span>
          Ln {point.line}, Col {point.column}
        </span>
        <span>UTF-8</span>
      </footer>
      {page && (
        <Dialog
          page={page}
          show={show}
          size={size}
          setSize={setSize}
          mode={mode}
          setMode={setMode}
          goLearn={goLearn}
          goHome={() => switchFile(false)}
          rust={valid ? rust : ""}
        />
      )}
    </div>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
