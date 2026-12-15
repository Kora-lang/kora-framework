---
name: tailwind-frontend-design
description: Architectural frontend design system and Tailwind CSS v4 guidelines for Kora web portals and documentation. Enforces sharp geometry (0-3px radii), Carbon Monochrome + Emerald palette, native light-dark() color-scheme support, zero emojis, balanced grids, and Modern Web Guidance primitives.
---

# Kora Frontend & Tailwind CSS v4 Design Standard

## 1. Visual Identity & Color Discipline
- **Carbon / Zinc Monochrome Base** — never generic dark navy blue or neon rainbow badges.
  - Dark Surface: `#09090b` (page), `#111113` (panel), `#18181b` (elevated), `#27272a` (1px architectural borders), `#fafafa` (primary ink), `#a1a1aa` (secondary ink).
  - Light Surface: `#ffffff` (page), `#fafafa` (panel), `#f4f4f5` (elevated), `#e4e4e7` (1px architectural borders), `#09090b` (primary ink), `#52525b` (secondary ink).
  - Single Intentional Technical Accent: Kora Logo Blue (`#0047ff` / `#1a73ff` / `#4da6ff` in dark; `#0047ff` in light) paired with monochrome high-contrast CTAs (`#fafafa` button on dark, `#09090b` button on light).
- **Color Scheme & Toggle**: Use `<meta name="color-scheme" content="light dark">` + CSS `light-dark()` tokens + inline FOUC prevention script so OS preferences and manual toggles work natively with zero flicker.

## 2. Geometry & Grid Precision
- **Sharp Architectural Corners**: Use `rounded-none` (`0px`) or `rounded-[2px]` / `rounded-[3px]` strictly. Never use bubbly `rounded-xl` / `rounded-2xl` / `rounded-full` pills on cards or banners.
- **Balanced Grid Symmetry**: Always match grid columns to exact divisors of item counts (`lg:grid-cols-6` for 6 telemetry items, `lg:grid-cols-4` for 8 or 20 items, `lg:grid-cols-3` for 6 or 9 items) so zero orphan cards appear on desktop viewports.
- **Hairline Blueprint Grids**: Prefer `gap-px bg-[var(--border)] border border-[var(--border)]` over floating shadowed bubbles for feature matrices and telemetry strips.

## 3. Zero Emojis & Modern Web Primitives
- **Zero Emojis / Unicode Symbols**: Use crisp 1px/1.5px stroke SVG icons and typography exclusively.
- **Native `<dialog>`**: Use `<dialog closedby="any">` with `showModal()` and `overscroll-behavior: contain` for modals (search palette) with graceful light-dismiss fallback.
- **Accessible Tabs**: Use `role="tablist"`, `role="tab"`, `aria-selected`, border-based active underline (`::after`), and `role="tabpanel"`.
- **Scroll Progress**: Use CSS `animation-timeline: scroll()` inside `@supports` with `@media (prefers-reduced-motion: no-preference)` and a lightweight `transform: scaleX()` JS fallback.

## 4. Tailwind CSS v4 Build Pipeline
- Author styles in `documentation/css/input.css` using `@import "tailwindcss";` and `@source "../";`.
- Compile minified CSS into `documentation/css/tailwind.css` via:
  ```bash
  npx -y @tailwindcss/cli -i documentation/css/input.css -o documentation/css/tailwind.css --minify
  ```
- Never rely on runtime CDN scripts in production static containers.
