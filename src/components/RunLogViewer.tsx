import React, { useState, useEffect, useRef } from "react";
import type { RunOutput } from "../lib/types";
import { listen } from "@tauri-apps/api/event";
import * as api from "../lib/invoke";

const MAX_LIVE_LINES = 1000;

interface RunLogViewerProps {
  runId: string;
  isLive?: boolean;
  onClose: () => void;
}

export const RunLogViewer: React.FC<RunLogViewerProps> = ({ runId, isLive, onClose }) => {
  const [data, setData] = useState<RunOutput | null>(null);
  const [tab, setTab] = useState<"stdout" | "stderr">("stdout");
  const [loading, setLoading] = useState(true);
  const [liveOutput, setLiveOutput] = useState<string[]>([]);
  const [completed, setCompleted] = useState(!isLive);
  const outputRef = useRef<HTMLDivElement>(null);

  // Load initial output (partial for live, full for completed)
  useEffect(() => {
    setLoading(true);
    api.getRunOutput(runId).then((d) => {
      setData(d);
      setLoading(false);
    }).catch(() => setLoading(false));
  }, [runId]);

  // Subscribe to live events
  useEffect(() => {
    if (!isLive || completed) return;

    const unlistenOutput = listen<{ run_id: string; job_id: string; line: string }>(
      "run-output",
      (event) => {
        if (event.payload.run_id === runId) {
          setLiveOutput((prev) => {
            const next = [...prev, event.payload.line];
            return next.length > MAX_LIVE_LINES ? next.slice(-MAX_LIVE_LINES) : next;
          });
        }
      },
    );

    const unlistenCompleted = listen("job-completed", (event) => {
      const payload = event.payload as { run_id?: string };
      if (payload.run_id === runId) {
        setCompleted(true);
      }
    });

    const unlistenFailed = listen("job-failed", (event) => {
      const payload = event.payload as { run_id?: string };
      if (payload.run_id === runId) {
        setCompleted(true);
      }
    });

    return () => {
      unlistenOutput.then((f) => f());
      unlistenCompleted.then((f) => f());
      unlistenFailed.then((f) => f());
    };
  }, [runId, isLive, completed]);

  // Reload full output when run completes
  useEffect(() => {
    if (isLive && completed) {
      api.getRunOutput(runId).then((d) => {
        setData(d);
      }).catch(() => {});
    }
  }, [runId, isLive, completed]);

  // Auto-scroll on new live output
  useEffect(() => {
    if (outputRef.current && isLive && !completed) {
      outputRef.current.scrollTop = outputRef.current.scrollHeight;
    }
  }, [liveOutput, isLive, completed]);

  const showLive = isLive && !completed;

  // Build display content for stdout tab
  const getStdoutContent = () => {
    if (showLive) {
      // Show any already-written partial output + live lines
      const partial = data?.stdout || "";
      const live = liveOutput.join("\n");
      const combined = partial ? `${partial}\n${live}` : live;
      return combined || "(waiting for output...)";
    }
    return data?.stdout || "(empty)";
  };

  return (
    <div style={{
      position: "fixed",
      top: 0,
      left: 0,
      right: 0,
      bottom: 0,
      background: "rgba(0,0,0,0.6)",
      display: "flex",
      alignItems: "center",
      justifyContent: "center",
      zIndex: 100,
    }}
    onClick={onClose}
    >
      <div
        style={{
          background: "var(--bg-secondary)",
          borderRadius: 10,
          width: 350,
          maxHeight: 440,
          display: "flex",
          flexDirection: "column",
          border: "1px solid var(--border)",
        }}
        onClick={(e) => e.stopPropagation()}
      >
        <div style={{
          padding: "10px 14px",
          display: "flex",
          justifyContent: "space-between",
          alignItems: "center",
          borderBottom: "1px solid var(--border)",
        }}>
          <div>
            <div style={{ fontWeight: 600, fontSize: 13, display: "flex", alignItems: "center", gap: 6 }}>
              Run Log
              {showLive && (
                <span style={{ display: "flex", alignItems: "center", gap: 4, fontSize: 11, color: "var(--success)", fontWeight: 500 }}>
                  <span style={{
                    width: 6,
                    height: 6,
                    borderRadius: "50%",
                    background: "var(--success)",
                    animation: "pulse 2s infinite",
                  }} />
                  Live
                </span>
              )}
            </div>
            {data && (
              <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 2 }}>
                Status: {showLive ? "running" : data.run.status} | Exit: {data.run.exit_code ?? "—"}
              </div>
            )}
          </div>
          <button
            onClick={onClose}
            style={{ fontSize: 16, color: "var(--text-muted)", padding: 4 }}
          >
            ×
          </button>
        </div>

        <div style={{ display: "flex", borderBottom: "1px solid var(--border)" }}>
          <TabButton label="stdout" active={tab === "stdout"} onClick={() => setTab("stdout")} />
          <TabButton label="stderr" active={tab === "stderr"} onClick={() => setTab("stderr")} />
        </div>

        <div
          ref={outputRef}
          style={{
            flex: 1,
            overflowY: "auto",
            padding: 12,
            fontSize: 11,
            fontFamily: "SF Mono, Menlo, monospace",
            whiteSpace: "pre-wrap",
            wordBreak: "break-all",
            color: "var(--text-secondary)",
            lineHeight: 1.5,
            maxHeight: 320,
          }}
        >
          {loading && !showLive
            ? "Loading..."
            : tab === "stdout"
            ? getStdoutContent()
            : data?.stderr || "(empty)"}
        </div>
      </div>
    </div>
  );
};

function TabButton({
  label,
  active,
  onClick,
}: {
  label: string;
  active: boolean;
  onClick: () => void;
}) {
  return (
    <button
      onClick={onClick}
      style={{
        flex: 1,
        padding: "8px 0",
        fontSize: 12,
        fontWeight: active ? 600 : 400,
        color: active ? "var(--accent)" : "var(--text-muted)",
        borderBottom: active ? "2px solid var(--accent)" : "2px solid transparent",
      }}
    >
      {label}
    </button>
  );
}
