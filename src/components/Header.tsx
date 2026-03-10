import React, { useState, useRef, useEffect } from "react";
import type { SchedulerStatus, JobWithStatus } from "../lib/types";

interface HeaderProps {
  status: SchedulerStatus | null;
  jobs: JobWithStatus[];
  onKillJob: (jobId: string) => void;
  onKillAll: () => void;
}

export const Header: React.FC<HeaderProps> = ({ status, jobs, onKillJob, onKillAll }) => {
  const [showRunning, setShowRunning] = useState(false);
  const popoverRef = useRef<HTMLDivElement>(null);

  const runningJobs = jobs.filter((j) => j.active_run_count > 0);

  // Close popover on outside click
  useEffect(() => {
    if (!showRunning) return;
    const handler = (e: MouseEvent) => {
      if (popoverRef.current && !popoverRef.current.contains(e.target as Node)) {
        setShowRunning(false);
      }
    };
    document.addEventListener("mousedown", handler);
    return () => document.removeEventListener("mousedown", handler);
  }, [showRunning]);

  return (
    <div data-tauri-drag-region style={{
      padding: "12px 16px",
      display: "flex",
      alignItems: "center",
      justifyContent: "space-between",
      borderBottom: "1px solid var(--border)",
      // @ts-expect-error Tauri window drag region
      WebkitAppRegion: "drag",
    }}>
      <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
        <span style={{ fontSize: 16, fontWeight: 700, letterSpacing: -0.5 }}>
          Cronde
        </span>
        {status && status.enabled_count > 0 && (
          <span style={{
            background: "var(--accent)",
            color: "#fff",
            fontSize: 10,
            fontWeight: 600,
            padding: "1px 6px",
            borderRadius: 10,
          }}>
            {status.enabled_count}
          </span>
        )}
      </div>
      {status && status.running_count > 0 && (
        <div ref={popoverRef} style={{ position: "relative" }}>
          <button
            onClick={() => setShowRunning(!showRunning)}
            style={{
              fontSize: 11,
              color: "var(--success)",
              display: "flex",
              alignItems: "center",
              gap: 4,
              background: "none",
              border: "none",
              cursor: "pointer",
              padding: "2px 6px",
              borderRadius: 6,
              // @ts-expect-error override drag region for button
              WebkitAppRegion: "no-drag",
            }}
          >
            <span style={{
              width: 6,
              height: 6,
              borderRadius: "50%",
              background: "var(--success)",
              animation: "pulse 2s infinite",
            }} />
            {status.running_count} running
          </button>
          {showRunning && (
            <div style={{
              position: "absolute",
              top: "100%",
              right: 0,
              marginTop: 4,
              background: "var(--bg-card)",
              border: "1px solid var(--border)",
              borderRadius: 8,
              padding: 8,
              minWidth: 200,
              zIndex: 100,
              boxShadow: "0 4px 12px rgba(0,0,0,0.3)",
            }}>
              <div style={{ fontSize: 11, color: "var(--text-muted)", marginBottom: 6, fontWeight: 600 }}>
                Running Jobs
              </div>
              {runningJobs.map((j) => (
                <div key={j.job.id} style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  padding: "4px 0",
                  gap: 8,
                }}>
                  <span style={{ fontSize: 11, color: "var(--text-primary)", flex: 1, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                    {j.job.name}
                  </span>
                  <button
                    onClick={() => { onKillJob(j.job.id); }}
                    style={{
                      padding: "2px 8px",
                      borderRadius: 4,
                      border: "none",
                      background: "var(--danger)",
                      color: "#fff",
                      fontSize: 10,
                      fontWeight: 600,
                      cursor: "pointer",
                      flexShrink: 0,
                    }}
                  >
                    Kill
                  </button>
                </div>
              ))}
              {runningJobs.length > 1 && (
                <button
                  onClick={() => { onKillAll(); setShowRunning(false); }}
                  style={{
                    marginTop: 6,
                    width: "100%",
                    padding: "4px 0",
                    borderRadius: 4,
                    border: "1px solid var(--danger)",
                    background: "transparent",
                    color: "var(--danger)",
                    fontSize: 11,
                    fontWeight: 600,
                    cursor: "pointer",
                  }}
                >
                  Kill All
                </button>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
};
