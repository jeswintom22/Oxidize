import { useId, useState } from "react";
import { Copy, Check, ChevronLeft, ChevronRight } from "lucide-react";
import { siPython, siRust } from "simple-icons";
import type { Side } from "../engine/types";

export function Language({ side }: { side: Side }) {
  const python = side === "python";
  const gradient = useId();
  return (
    <svg aria-hidden="true" viewBox="0 0 24 24" width="18" height="18">
      {python && (
        <linearGradient id={gradient} x2="100%" y2="100%">
          <stop offset="50%" stopColor="#65b5ff" />
          <stop offset="50%" stopColor="#ffd75a" />
        </linearGradient>
      )}
      <path
        fill={python ? "url(#" + gradient + ")" : "#ff895b"}
        d={(python ? siPython : siRust).path}
      />
    </svg>
  );
}
export function CopyButton({
  text,
  label = "Copy",
  ariaLabel,
  disabled = false,
}: {
  text: string;
  label?: string;
  ariaLabel?: string;
  disabled?: boolean;
}) {
  const [status, set] = useState("");
  return (
    <button
      className={"copy" + (status === "Copied" ? " confirmed" : "")}
      aria-label={ariaLabel}
      aria-live="polite"
      disabled={disabled || !text}
      onClick={async () => {
        try {
          await navigator.clipboard.writeText(text);
          set("Copied");
        } catch {
          set("Copy failed");
        }
        setTimeout(() => set(""), 1800);
      }}
    >
      <span className="icon-fade" aria-hidden="true">
        <Copy className={status === "Copied" ? "" : "shown"} />
        <Check className={status === "Copied" ? "shown" : ""} />
      </span>
      {status || label}
    </button>
  );
}
export function Steps({
  index,
  total,
  onChange,
}: {
  index: number;
  total: number;
  onChange: (i: number) => void;
}) {
  return (
    <div className="steps">
      <button
        aria-label="Previous step"
        disabled={index <= 0}
        onClick={() => onChange(index - 1)}
      >
        <ChevronLeft />
      </button>
      <span>
        {index + 1} / {total}
      </span>
      <button
        aria-label="Next step"
        disabled={index >= total - 1}
        onClick={() => onChange(index + 1)}
      >
        <ChevronRight />
      </button>
    </div>
  );
}
export function Divider({
  vertical,
  value,
  set,
  min,
  max,
}: {
  vertical: boolean;
  value: number;
  set: (v: number) => void;
  min: number;
  max: number;
}) {
  const adjust = (v: number) => set(Math.max(min, Math.min(max, v)));
  return (
    <div
      className={"divider " + (vertical ? "vertical" : "horizontal")}
      role="separator"
      tabIndex={0}
      aria-label={vertical ? "Resize editors" : "Resize lower panel"}
      aria-orientation={vertical ? "vertical" : "horizontal"}
      aria-valuenow={Math.round(value)}
      aria-valuemin={min}
      aria-valuemax={max}
      onPointerDown={(e) => e.currentTarget.setPointerCapture(e.pointerId)}
      onPointerMove={(e) => {
        if (!e.currentTarget.hasPointerCapture(e.pointerId)) return;
        const box = e.currentTarget.parentElement!.getBoundingClientRect();
        adjust(
          100 *
            (vertical
              ? (e.clientX - box.left) / box.width
              : (box.bottom - e.clientY) / window.innerHeight),
        );
      }}
      onKeyDown={(e) => {
        if (
          ["ArrowRight", "ArrowUp", "ArrowLeft", "ArrowDown"].includes(e.key)
        ) {
          e.preventDefault();
          adjust(value + (["ArrowRight", "ArrowUp"].includes(e.key) ? 3 : -3));
        }
      }}
    />
  );
}
