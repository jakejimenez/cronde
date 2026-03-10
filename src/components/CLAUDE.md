# components — React UI Components

## Component Hierarchy
```
App.tsx
├── Header          — App title + active count badge + running indicator
├── JobList         — Scrollable list, manages selected job state
│   ├── JobRow      — Collapsed: name, status dot, cron, next fire time
│   └── JobDetail   — Expanded: scrollable prompt, metadata badges, RunHistory, action buttons
│       └── RunHistory — Sparkline bar of last 20 runs (pass/fail/timeout)
├── JobForm         — Create/edit form with simple + advanced modes
├── RunLogViewer    — Modal overlay showing stdout/stderr tabs
├── SettingsPanel   — Form mode, concurrency, retention settings
└── Footer          — "+ New Job" button + "Settings" button
```

## Component Patterns
- **Props-driven**: All components receive data and callbacks via props, no direct Tauri calls
- **Exception**: `JobDetail` uses `useRuns` hook directly to fetch run history for the selected job
- **Exception**: `SettingsPanel` and `RunLogViewer` call `lib/invoke` directly (self-contained panels)

## JobForm Modes
- **Simple**: Name, prompt, schedule preset dropdown (with custom fallback), working directory, catch-up toggle
- **Advanced**: All of simple + raw cron input, timeout, parallel execution, Claude CLI flags
- Mode is read from settings (`form_mode` key) and toggled in SettingsPanel

## Status Indicators
- Green dot: last run completed
- Blue dot: currently running
- Red dot: last run failed
- Gray dot: never run or disabled
- RunHistory sparkline: green=completed, blue=running, yellow=timeout, red=failed

## Styling
- All inline styles using CSS variables from `globals.css`
- `ActionButton` helper in `JobDetail.tsx` — filled (accent/warning/danger bg) or outlined variants
- `Badge` helper in `JobDetail.tsx` — pill-shaped metadata badges (bg-secondary, border, rounded)
- `Checkbox` helper in `JobForm.tsx` for consistent toggle styling
