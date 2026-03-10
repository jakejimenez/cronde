import React from "react";
import type { Run } from "../lib/types";

interface RunHistoryProps {
  runs: Run[];
}

export const RunHistory: React.FC<RunHistoryProps> = ({ runs }) => {
  const last20 = runs.slice(0, 20).reverse();

  if (last20.length === 0) {
    return (
      <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
        No runs yet
      </span>
    );
  }

  return (
    <div style={{ display: "flex", gap: 2, alignItems: "flex-end", height: 16 }}>
      {last20.map((run) => {
        const color =
          run.status === "completed"
            ? "var(--success)"
            : run.status === "running"
            ? "var(--accent)"
            : run.status === "timeout"
            ? "var(--warning)"
            : "var(--danger)";

        return (
          <div
            key={run.id}
            title={`${run.status} - ${run.started_at}`}
            style={{
              width: 6,
              height: run.status === "running" ? 12 : run.status === "completed" ? 14 : 8,
              borderRadius: 1,
              background: color,
              opacity: 0.9,
            }}
          />
        );
      })}
    </div>
  );
};
