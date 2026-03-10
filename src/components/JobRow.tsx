import React from "react";
import type { JobWithStatus } from "../lib/types";

interface JobRowProps {
  job: JobWithStatus;
  selected: boolean;
  onClick: () => void;
}

function formatRelativeTime(iso: string | null): string {
  if (!iso) return "—";
  const date = new Date(iso);
  const now = new Date();
  const diff = date.getTime() - now.getTime();
  const absDiff = Math.abs(diff);

  if (absDiff < 60000) return diff > 0 ? "in <1m" : "<1m ago";
  if (absDiff < 3600000) {
    const mins = Math.round(absDiff / 60000);
    return diff > 0 ? `in ${mins}m` : `${mins}m ago`;
  }
  if (absDiff < 86400000) {
    const hrs = Math.round(absDiff / 3600000);
    return diff > 0 ? `in ${hrs}h` : `${hrs}h ago`;
  }
  const days = Math.round(absDiff / 86400000);
  return diff > 0 ? `in ${days}d` : `${days}d ago`;
}

export const JobRow: React.FC<JobRowProps> = ({ job, selected, onClick }) => {
  const statusColor =
    job.active_run_count > 0
      ? "var(--accent)"
      : job.last_run_status === "completed"
      ? "var(--success)"
      : job.last_run_status === "failed"
      ? "var(--danger)"
      : "var(--text-muted)";

  return (
    <div
      onClick={onClick}
      style={{
        padding: "10px 16px",
        cursor: "pointer",
        background: selected ? "var(--bg-hover)" : "transparent",
        borderLeft: selected ? "2px solid var(--accent)" : "2px solid transparent",
        transition: "background 0.15s",
      }}
      onMouseEnter={(e) => {
        if (!selected) e.currentTarget.style.background = "var(--bg-hover)";
      }}
      onMouseLeave={(e) => {
        if (!selected) e.currentTarget.style.background = "transparent";
      }}
    >
      <div style={{
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
      }}>
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <span
            style={{
              width: 7,
              height: 7,
              borderRadius: "50%",
              background: job.job.enabled ? statusColor : "var(--text-muted)",
              flexShrink: 0,
            }}
          />
          <span style={{
            fontWeight: 500,
            opacity: job.job.enabled ? 1 : 0.5,
            fontSize: 13,
          }}>
            {job.job.name}
          </span>
        </div>
        <span style={{ fontSize: 11, color: "var(--text-secondary)" }}>
          {job.job.cron_expression}
        </span>
      </div>
      <div style={{
        display: "flex",
        justifyContent: "space-between",
        marginTop: 4,
        fontSize: 11,
        color: "var(--text-muted)",
      }}>
        <span>
          {job.active_run_count > 0
            ? "Running..."
            : job.last_run_status
            ? `Last: ${job.last_run_status}`
            : "Never run"}
        </span>
        <span>
          {job.job.enabled
            ? `Next: ${formatRelativeTime(job.next_fire_time)}`
            : "Paused"}
        </span>
      </div>
    </div>
  );
};
