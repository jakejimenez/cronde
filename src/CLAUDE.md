# src — React Frontend

## Overview
React 19 + TypeScript frontend for the Cronde menubar popover. Fixed size (380x520), dark theme, no external UI libraries.

## Architecture
- `App.tsx` — Root component, manages view state (list / new-job / edit-job / settings), wires all hooks
- `components/` — UI components (no business logic, props-driven)
- `hooks/` — Tauri invoke wrappers and event listeners
- `lib/types.ts` — TypeScript interfaces matching Rust structs exactly
- `lib/invoke.ts` — Typed wrappers around `@tauri-apps/api/core` invoke calls
- `styles/globals.css` — CSS variables, dark theme, scrollbar styling

## State Management
No external state library. App-level state via `useState` in `App.tsx`, passed down as props. Data fetching via custom hooks (`useJobs`, `useRuns`). Real-time updates via `useSchedulerEvents` listening to Tauri backend events.

## Views
The app has 4 views controlled by `App.tsx`:
1. **list** — JobList + Header + Footer (default)
2. **new-job** — JobForm in create mode
3. **edit-job** — JobForm in edit mode
4. **settings** — SettingsPanel

## Styling Approach
- Inline styles throughout (no CSS modules, no Tailwind)
- CSS variables defined in `globals.css` for theming consistency
- Key variables: `--bg-primary`, `--bg-card`, `--accent`, `--success`, `--danger`, `--text-primary`, `--text-secondary`, `--text-muted`
- Hover effects via `onMouseEnter`/`onMouseLeave` handlers

## Adding New Components
- Place in `components/`, use inline styles with CSS variables
- Accept data via props, call action callbacks for mutations
- Keep components presentational — business logic belongs in hooks or App.tsx
