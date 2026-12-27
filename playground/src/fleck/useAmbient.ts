import { useState, useEffect } from "react";

// User input resets the inactivity timers. Animation playback still follows Fleck.json.
export function useAmbient(enabled: boolean, clip: string) {
  const [state, set] = useState<string | null>(null);
  useEffect(() => {
    set(null);
    if (!enabled) return;
    const reduced = matchMedia("(prefers-reduced-motion: reduce)");
    let timers: number[] = [];
    let asleep = false;
    const clear = () => {
      timers.forEach(window.clearTimeout);
      timers = [];
    };
    const reset = () => {
      clear();
      if (reduced.matches) {
        asleep = false;
        set(null);
        return;
      }
      if (asleep) {
        asleep = false;
        set("waking-up");
        timers.push(window.setTimeout(() => set(null), 1300));
      } else set(null);
      timers.push(
        window.setTimeout(() => set("thinking"), 15000),
        window.setTimeout(() => set("idle"), 17700),
        window.setTimeout(() => {
          asleep = true;
          set("sleeping");
        }, 45000),
      );
    };
    const activity = ["pointerdown", "keydown", "wheel", "focus"];
    activity.forEach((name) =>
      window.addEventListener(name, reset, { passive: true }),
    );
    reduced.addEventListener("change", reset);
    reset();
    return () => {
      clear();
      activity.forEach((name) => window.removeEventListener(name, reset));
      reduced.removeEventListener("change", reset);
    };
  }, [enabled, clip]);
  return state;
}
