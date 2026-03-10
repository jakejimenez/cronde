import React, { useState, useEffect } from "react";
import type { JobWithStatus } from "../lib/types";
import { useRuns } from "../hooks/useRuns";
import { RunHistory } from "./RunHistory";

interface JobDetailProps {
  job: JobWithStatus;
  onRunNow: (id: string) => void;
  onToggle: (id: string, enabled: boolean) => void;
  onDelete: (id: string) => void;
  onViewLog: (runId: string, isLive?: boolean) => void;
  onEdit: (id: string) => void;
}

export const JobDetail: React.FC<JobDetailProps> = ({
  job,
  onRunNow,
  onToggle,
  onDelete,
  onViewLog,
  onEdit,
}) => {
  const { runs, refresh } = useRuns(job.job.id);
  const [confirmingDelete, setConfirmingDelete] = useState(false);

  useEffect(() => {
    refresh();
  }, [refresh, job]);

  // Reset delete confirmation on job change
  useEffect(() => {
    setConfirmingDelete(false);
  }, [job.job.id]);

  return (
    <div style={{
      padding: "12px 16px",
      background: "var(--bg-card)",
      borderTop: "1px solid var(--border)",
    }}>
      <div style={{ marginBottom: 8 }}>
        <div style={{ fontSize: 11, color: "var(--text-muted)", marginBottom: 2 }}>
          Prompt
        </div>
        <div style={{
          fontSize: 12,
          color: "var(--text-secondary)",
          maxHeight: 60,
          overflowY: "auto",
          background: "var(--bg-secondary)",
          padding: "6px 8px",
          borderRadius: 6,
          lineHeight: 1.4,
        }}>
          {job.job.prompt}
        </div>
      </div>

      <div style={{
        display: "flex",
        flexWrap: "wrap",
        gap: 4,
        marginBottom: 8,
      }}>
        <Badge label="Dir" value={job.job.working_directory.split("/").pop() || ""} />
        <Badge label="Source" value={job.job.source} />
        <Badge label="Catch-up" value={job.job.catch_up_on_wake ? "Yes" : "No"} />
        <Badge label="Timeout" value={job.job.max_timeout_secs ? `${job.job.max_timeout_secs}s` : "None"} />
      </div>

      <div style={{ marginBottom: 10 }}>
        <div style={{ fontSize: 11, color: "var(--text-muted)", marginBottom: 4 }}>
          Run History
        </div>
        <RunHistory runs={runs} />
      </div>

      <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
        <ActionButton
          label="Test"
          variant="filled"
          color="var(--success)"
          textColor="#fff"
          onClick={() => onRunNow(job.job.id)}
        />
        <ActionButton
          label={job.job.enabled ? "Stop" : "Resume"}
          variant="filled"
          color={job.job.enabled ? "var(--danger)" : "var(--success)"}
          textColor="#fff"
          onClick={() => onToggle(job.job.id, !job.job.enabled)}
        />
        {confirmingDelete ? (
          <>
            <ActionButton
              label="Confirm"
              variant="filled"
              color="var(--danger)"
              textColor="#fff"
              onClick={() => {
                onDelete(job.job.id);
                setConfirmingDelete(false);
              }}
            />
            <ActionButton
              label="Cancel"
              variant="outlined"
              color="var(--text-muted)"
              onClick={() => setConfirmingDelete(false)}
            />
          </>
        ) : (
          <ActionButton
            label="Delete"
            variant="filled"
            color="var(--danger)"
            textColor="#fff"
            onClick={() => setConfirmingDelete(true)}
          />
        )}
        <ActionButton
          label="Edit"
          variant="outlined"
          color="var(--text-secondary)"
          onClick={() => onEdit(job.job.id)}
        />
        {runs.length > 0 && (
          <ActionButton
            label="Log"
            variant="outlined"
            color="var(--text-secondary)"
            onClick={() => onViewLog(runs[0].id, runs[0].status === "running")}
          />
        )}
      </div>
    </div>
  );
};

function Badge({ label, value }: { label: string; value: string }) {
  return (
    <span style={{
      display: "inline-flex",
      alignItems: "center",
      gap: 4,
      background: "var(--bg-secondary)",
      border: "1px solid var(--border)",
      borderRadius: 12,
      padding: "2px 8px",
      fontSize: 11,
      color: "var(--text-secondary)",
    }}>
      <span style={{ color: "var(--text-muted)" }}>{label}:</span>
      {value}
    </span>
  );
}

function ActionButton({
  label,
  variant,
  color,
  textColor,
  onClick,
}: {
  label: string;
  variant: "filled" | "outlined";
  color: string;
  textColor?: string;
  onClick: () => void;
}) {
  const isFilled = variant === "filled";
  return (
    <button
      onClick={onClick}
      style={{
        padding: "5px 10px",
        borderRadius: 6,
        border: isFilled ? "none" : `1px solid ${color}`,
        background: isFilled ? color : "transparent",
        color: isFilled ? (textColor || "#fff") : color,
        fontSize: 11,
        fontWeight: 600,
        cursor: "pointer",
        transition: "opacity 0.15s",
      }}
      onMouseEnter={(e) => {
        e.currentTarget.style.opacity = "0.85";
      }}
      onMouseLeave={(e) => {
        e.currentTarget.style.opacity = "1";
      }}
    >
      {label}
    </button>
  );
}
