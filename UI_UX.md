# Oxidise UI and UX Agent Guide

Use this file when changing the browser interface, visual design, interaction patterns, or responsive behavior. Read the root `AGENTS.md` first for product, compiler, execution, and Oxy requirements. This guide records the current UI direction visible in the project; inspect the implementation before changing it because source code is the current truth.

## Product experience

Oxidise teaches Rust through comparison with Python. The editor is the main workspace: users edit Python, inspect generated Rust, follow linked source locations, and learn the ownership or language change behind the selected code. Keep the interface compact and useful for writing code. Avoid turning the editor into a marketing page or adding decorative UI that takes space from code.

The primary route opens the centered landing page with the clickable glyph morph, gold animated Start coding button, and translation accordion. The shadcn.io Mesh Gradient uses `#151B2B`, `#555C78`, `#6F86BF`, and `#C7656F` at an angle of `-5`. It responds to pointer movement, holds a still frame with reduced motion, and uses a CSS fallback when WebGL is unavailable. The wordmark morphs from ice white (`#EDF6FF`) to pale apricot (`#FFE0C2`). Opening the guide keeps the hero in place when there is room below it. On shorter screens, shift the group only as needed and compact the hero if the full guide would otherwise overflow. Start coding opens the workspace, where visitors can find Learn Rust, examples and Rust export. Returning from Learn Rust preserves the user's draft and editing context.

## Current implementation to preserve

- React and TypeScript UI is under `playground/src/`.
- The playground is organized around the editor, a lower Explain/Memory/Tests area, Oxy, diagnostics, and output. Inspect `main.tsx`, `studio.css`, `style.css`, and the component modules before editing.
- The Python and Rust panes currently have distinct blue and copper accents with dark tinted surfaces. Keep this language distinction unless a deliberate redesign replaces it consistently.
- The IDE uses the 21st Code Block’s rounded frame, inset filename tab, copy feedback, and compact language and line-count footer around both Monaco panes. Use deeper shades of the current Python blue and Rust copper. Keep the language-colored highlights, live Python editing, linked read-only Rust, export actions, and phone language switcher.
- Current controls include example selection, draft switching, live translation status, line linking, Error Lens, Run, Copy/export, and mobile Python/Rust tabs. Keep each visible action functional or label it clearly unavailable.
- The output console accepts stdin and reports Python and Rust results separately. Preserve the distinction between translation, compilation, execution, and output comparison.
- Learn Rust has its own topic navigation and lesson content. Preserve editor navigation and draft state when entering or leaving Learn.
- The approved Oxy sprite sheet and manifest are in `playground/public/oxy/`. Use the original sprites and current animation system; do not replace Oxy with a redraw, emoji, or CSS-posed character.
- Design references and prior mockups are in `playground/designs/`. Treat them as references, not as more current than the running implementation.

## Visual system

- Keep a restrained dark editor palette, thin separators, flat surfaces, and compact chrome. Favor alignment and readable code over shadows, gradients, and rounded card stacks.
- Use the bundled JetBrains Mono for editor and output text. Use the existing sans-serif family for navigation, labels, and explanations. Keep practical fallback fonts.
- Preserve high-contrast syntax tokens and a clear visual distinction between Python and Rust. Linked-line highlights should remain subtle, with a visible gutter cue.
- Keep diagnostics visually distinct from ordinary status, and do not communicate state using color alone. Include text, icons, or labels.
- Keep the app's orange accent for primary actions and Oxy-related emphasis. Do not introduce a second competing primary accent.
- Follow existing tokens and component styles where possible instead of adding one-off colors or duplicate CSS rules.

## Layout and interaction

### Desktop

- Give Python and Rust comparable editor space. Keep the split resizable and make the read-only/generated status of Rust clear.
- Keep the lower drawer resizable and large enough to read its content. Explain should pair a short, code-specific explanation and Oxy with the program output. Memory should show a labelled conceptual model. Tests should show the actual run stages and results.
- Keep line selection and linked highlights synchronized using engine-provided mappings. Do not hardcode line numbers in UI behavior.
- Keep code copy and export controls close to the Rust pane. Show clear feedback after clipboard actions.

### Small screens

- Use Python/Rust tabs rather than compressing both editors into unreadable columns. Switching panes must preserve cursor, selection, and scroll position.
- Put the lower panel below the editor. Keep its tabs and step controls reachable without horizontal page scrolling.
- Ensure toolbars, diagnostics, output, and memory diagrams fit narrow screens. Code itself may scroll horizontally inside its editor.
- Keep touch targets usable and make resize controls work with pointer and touch input where offered.

### Keyboard and accessibility

- Preserve visible focus indicators and logical keyboard order. All actions must be keyboard reachable.
- Respect reduced-motion settings for Oxy and interface transitions. Provide the existing static or hidden mascot options where applicable.
- Give icon-only controls accessible names, expose selected tab state, and associate diagnostics with their source location.
- Do not make Oxy's decorative interactions block editor controls or keyboard navigation.

## Truthful UI states

- Mark generated Rust as stale after invalid or unsupported input. Keep the last successful output visibly separate from current translation status.
- Show location-specific diagnostics and recovery actions only when they apply to the current input.
- Never silently omit Python statements or show a successful conversion after a failed translation.
- A predicted output is not an execution result. Label prediction and invalidate it when source or stdin changes.
- Show **Outputs match** only after Python and Rust have both run successfully with the same source and input, and their outputs agree. Keep compile errors, runtime errors, and mismatches distinguishable.
- Do not imply that a disabled or unavailable header action works. Give a direct reason or omit it.

## Oxy behavior

- Drive animation from real UI events and application states. Avoid restarting a typing animation on every keystroke or delaying work to show an animation.
- Let error and direct-interaction reactions take priority over idle reactions. One-shot clips should finish and return to the current state.
- Respect the manifest's frame rectangles, timing, loop flags, fixed anchor, and pixel rendering rules from the root `AGENTS.md`.
- Keep Oxy's deliberately mismatched eyes, proportions, palette, and living tail intact.

## Change workflow

1. Inspect the current component and CSS before editing. Preserve existing features and user state.
2. Make the smallest coherent change across desktop, narrow desktop, and phone layouts.
3. Use real application state and engine results for labels, highlights, diagnostics, and output.
4. When asked to verify, run the relevant existing UI checks and report exactly what ran. Do not claim a visual or interaction check that was not performed.
5. Update this guide when the established UI structure or interaction model changes materially.

## UI files

- `playground/src/main.tsx` — application composition and primary routes/states
- `playground/src/style.css` — base theme and playground layout
- `playground/src/studio.css` — editor-specific chrome, diagnostics, and console adjustments
- `playground/src/editor/` — code editor setup, panes, and linked source display
- `playground/src/ui/` — Explain, Memory, Tests, Learn, dialogs, and related controls
- `playground/src/oxy/` — Oxy rendering, timing, and interaction state
- `playground/spec/` — Playwright interaction and layout coverage
- `playground/designs/` — design references and mockups
