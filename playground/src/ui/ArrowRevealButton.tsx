import { ArrowRight } from "lucide-react";
import { useLayoutEffect, useRef, type AnchorHTMLAttributes, type ButtonHTMLAttributes, type ReactNode } from "react";

function useRevealScale<T extends HTMLElement>() {
  const ref = useRef<T>(null);
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const measure = () => {
      const style = getComputedStyle(el);
      const center = parseFloat(style.getPropertyValue("--reveal-center")) || 25;
      const size = parseFloat(style.getPropertyValue("--badge-size")) || 36;
      const radius = Math.hypot(Math.max(center, el.offsetWidth - center), el.offsetHeight / 2);
      el.style.setProperty("--reveal-scale", String(2 * radius * 1.02 / size));
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  return ref;
}

function RevealContents({ children, icon }: { children: ReactNode; icon: ReactNode }) {
  return <>
    <span className="arrow-reveal-label">{children}</span>
    <span className="arrow-reveal-badge" aria-hidden="true" />
    <span className="arrow-reveal-icon" aria-hidden="true">{icon}</span>
  </>;
}

/** Arrow Reveal interaction adapted from the supplied Originkit example. */
export function ArrowRevealButton({ children, className = "", ...props }:
  ButtonHTMLAttributes<HTMLButtonElement> & { children: ReactNode }) {
  const ref = useRevealScale<HTMLButtonElement>();
  return <button ref={ref} type="button" className={`arrow-reveal ${className}`} {...props}>
    <RevealContents icon={<ArrowRight />}>{children}</RevealContents>
  </button>;
}

export function ArrowRevealLink({ children, icon, className = "", ...props }:
  AnchorHTMLAttributes<HTMLAnchorElement> & { children: ReactNode; icon?: ReactNode }) {
  const ref = useRevealScale<HTMLAnchorElement>();
  return <a ref={ref} className={`arrow-reveal ${className}`} {...props}>
    <RevealContents icon={icon ?? <ArrowRight />}>{children}</RevealContents>
  </a>;
}
