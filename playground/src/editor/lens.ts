import { monaco } from "./setup";
import type { Diagnostic } from "../engine/types";

export function issueLabel(d: Diagnostic) {
  if (d.hint) return d.hint.label;
  if (d.kind === "ownership") return "Ownership conflict";
  if (d.kind === "limit") return "Input too large";
  if (d.message.includes("Unknown variable")) return "Unknown variable";
  if (d.kind === "unsupported") return "Unsupported code";
  if (/indent/i.test(d.message)) return "Check indentation";
  return "Syntax error";
}

// A view zone keeps the hint below long lines instead of covering the code.
export function attachLens(
  ed: monaco.editor.IStandaloneCodeEditor,
  d: Diagnostic,
  show: () => void,
) {
  const model = ed.getModel()!;
  const line = Math.min(model.getLineCount(), d.span.start.line);
  const range = new monaco.Range(line, 1, line, model.getLineMaxColumn(line));
  const marks = ed.createDecorationsCollection([
    {
      range,
      options: {
        isWholeLine: true,
        className: "error-line",
        linesDecorationsClassName: "error-stripe",
        lineNumberClassName: "error-number",
      },
    },
  ]);
  const node = document.createElement("div");
  const content = document.createElement("div");
  content.className = "inline-issue";
  node.append(content);
  const label = document.createElement("span");
  label.textContent = issueLabel(d);
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = d.hint ? "Fix" : "Explain";
  button.setAttribute("aria-label", d.hint ? "Fix" : "Explain issue");
  button.title = d.message;
  content.append(label, button);
  button.onpointerdown = (e) => e.stopPropagation();
  button.onclick = (e) => {
    e.stopPropagation();
    show();
  };
  const widget: monaco.editor.IContentWidget = {
    getId: () => "oxidize.lens",
    getDomNode: () => node,
    getPosition: () => ({
      position: { lineNumber: line, column: model.getLineMaxColumn(line) },
      preference: [monaco.editor.ContentWidgetPositionPreference.EXACT],
    }),
    suppressMouseDown: true,
  };
  const zone = document.createElement("div");
  zone.className = "lens-zone";
  let zoneId: string | undefined,
    inline = false;
  function place() {
    if (model.isDisposed() || line > model.getLineCount()) return;
    const col = model.getLineMaxColumn(line);
    const width = ed.getLayoutInfo().contentWidth;
    const height = ed.getOption(monaco.editor.EditorOption.lineHeight);
    content.style.height = height + "px";
    const left = ed.getOffsetForColumn(line, col);
    if (
      left + Math.max(width < 450 ? 175 : 235, content.scrollWidth + 12) <
      width
    ) {
      if (zoneId) {
        ed.changeViewZones((a) => a.removeZone(zoneId!));
        zoneId = undefined;
      }
      if (!inline) {
        node.remove();node.className="";node.removeAttribute("style");inline = true;
        ed.addContentWidget(widget);
      }
      ed.layoutContentWidget(widget);
    } else if (!zoneId) {
      if (inline) {
        inline = false;
        ed.removeContentWidget(widget);
      }
      // Monaco hides the spacer from screen readers. Keep the actual
      // button in an accessible sibling and follow the spacer as it scrolls.
      node.className="wrapped-lens"
      ed.getDomNode()!.parentElement!.append(node);
      ed.changeViewZones((a) => {
        zoneId = a.addZone({
          afterLineNumber: line,
          heightInPx: height + 3,
          domNode: zone,
          onDomNodeTop:top=>{if(node.classList.contains("wrapped-lens"))node.style.top=top+"px"},
          suppressMouseDown: true,
        });
      });
    }
  }
  place();
  const frame = requestAnimationFrame(place);
  const resize = ed.onDidLayoutChange(place);
  return () => {
    cancelAnimationFrame(frame);
    resize.dispose();
    marks.clear();
    if (inline) ed.removeContentWidget(widget);
    if (zoneId) ed.changeViewZones((a) => a.removeZone(zoneId!));
    node.remove();
  };
}
