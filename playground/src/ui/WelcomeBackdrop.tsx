// The traces are decorative. The process itself remains readable without motion.
const traces = [
  "M-40 42 H180 L244 106 H430 L500 36 H690",
  "M-30 860 H160 L242 778 H390 L458 850 H630",
  "M760 -30 V80 L826 146 H1010 L1080 216 H1480",
  "M860 930 V818 L920 758 H1120 L1190 688 H1480",
  "M1110 -20 V90 L1170 150 H1470",
];
const compactTraces = [
  "M-20 22 H52 L96 66 H182",
  "M410 82 H330 L286 38 H214",
  "M-20 700 H58 L106 652 H190",
  "M410 770 H306 L254 718 H180",
];

function Drawing({ compact = false }: { compact?: boolean }) {
  const id = compact ? "welcome-grid-compact" : "welcome-grid-wide";
  return (
    <svg className={compact ? "welcome-drawing compact" : "welcome-drawing wide"}
      viewBox={compact ? "0 0 390 844" : "0 0 1440 900"}
      preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <defs>
        <pattern id={id} width="52" height="52" patternUnits="userSpaceOnUse">
          <path className="welcome-grid-line" d="M52 0 H0 V52" />
        </pattern>
      </defs>
      <rect width="100%" height="100%" fill={`url(#${id})`} />
      {(compact ? compactTraces : traces).map((path, i) => (
        <g key={path}>
          <path className="welcome-trace" d={path} />
          <path className={"welcome-signal signal-" + i} d={path} pathLength="1000" />
        </g>
      ))}
    </svg>
  );
}

export function WelcomeBackdrop() {
  return <div className="welcome-backdrop" aria-hidden="true">
    <Drawing /><Drawing compact />
  </div>;
}
