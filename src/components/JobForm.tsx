import React, { useState, useEffect } from "react";
import type { CreateJobRequest, Job } from "../lib/types";

interface JobFormProps {
  mode: "simple" | "advanced";
  editJob?: Job | null;
  onSubmit: (req: CreateJobRequest) => void;
  onCancel: () => void;
}

const INTERVAL_PRESETS = [
  { label: "Every 5 minutes", cron: "*/5 * * * *" },
  { label: "Every 15 minutes", cron: "*/15 * * * *" },
  { label: "Every 30 minutes", cron: "*/30 * * * *" },
  { label: "Every hour", cron: "0 * * * *" },
  { label: "Every 6 hours", cron: "0 */6 * * *" },
  { label: "Daily at midnight", cron: "0 0 * * *" },
  { label: "Daily at 9am", cron: "0 9 * * *" },
  { label: "Weekly (Mon 9am)", cron: "0 9 * * 1" },
];

export const JobForm: React.FC<JobFormProps> = ({
  mode,
  editJob,
  onSubmit,
  onCancel,
}) => {
  const [name, setName] = useState(editJob?.name ?? "");
  const [prompt, setPrompt] = useState(editJob?.prompt ?? "");
  const [cronExpression, setCronExpression] = useState(
    editJob?.cron_expression ?? "*/30 * * * *"
  );
  const [workingDirectory, setWorkingDirectory] = useState(
    editJob?.working_directory ?? ""
  );
  const [catchUpOnWake, setCatchUpOnWake] = useState(
    editJob?.catch_up_on_wake ?? true
  );
  const [notifyOnFail, setNotifyOnFail] = useState(
    editJob?.notify_on_fail ?? true
  );
  const [allowParallel, setAllowParallel] = useState(
    editJob?.allow_parallel ?? false
  );
  const [maxTimeoutSecs, setMaxTimeoutSecs] = useState<string>(
    editJob?.max_timeout_secs?.toString() ?? ""
  );
  const [claudeFlags, setClaudeFlags] = useState(
    editJob?.claude_flags ?? ""
  );
  const [selectedPreset, setSelectedPreset] = useState(-1);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const idx = INTERVAL_PRESETS.findIndex((p) => p.cron === cronExpression);
    setSelectedPreset(idx);
  }, [cronExpression]);

  const handleSubmit = () => {
    if (!name.trim()) { setError("Name is required"); return; }
    if (!prompt.trim()) { setError("Prompt is required"); return; }
    if (!cronExpression.trim()) { setError("Schedule is required"); return; }
    if (!workingDirectory.trim()) { setError("Working directory is required"); return; }
    setError(null);

    onSubmit({
      name: name.trim(),
      prompt: prompt.trim(),
      cron_expression: cronExpression.trim(),
      working_directory: workingDirectory.trim(),
      catch_up_on_wake: catchUpOnWake,
      notify_on_fail: notifyOnFail,
      allow_parallel: allowParallel,
      max_timeout_secs: maxTimeoutSecs ? parseInt(maxTimeoutSecs) : null,
      claude_flags: claudeFlags.trim() || null,
    });
  };

  const inputStyle: React.CSSProperties = { marginBottom: 8 };
  const labelStyle: React.CSSProperties = {
    fontSize: 11,
    color: "var(--text-muted)",
    display: "block",
    marginBottom: 3,
  };

  return (
    <div style={{
      flex: 1,
      overflowY: "auto",
      padding: 16,
    }}>
      <div style={{
        fontSize: 15,
        fontWeight: 600,
        marginBottom: 12,
      }}>
        {editJob ? "Edit Job" : "New Job"}
      </div>

      {error && (
        <div style={{
          background: "var(--danger)22",
          color: "var(--danger)",
          padding: "6px 10px",
          borderRadius: "var(--radius)",
          fontSize: 12,
          marginBottom: 8,
        }}>
          {error}
        </div>
      )}

      <div style={inputStyle}>
        <label style={labelStyle}>Name</label>
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="Daily code review"
        />
      </div>

      <div style={inputStyle}>
        <label style={labelStyle}>Prompt</label>
        <textarea
          value={prompt}
          onChange={(e) => setPrompt(e.target.value)}
          placeholder="Review the latest changes and create a summary..."
          rows={3}
        />
      </div>

      {mode === "simple" ? (
        <div style={inputStyle}>
          <label style={labelStyle}>Schedule</label>
          <select
            value={selectedPreset}
            onChange={(e) => {
              const idx = parseInt(e.target.value);
              setSelectedPreset(idx);
              if (idx >= 0) setCronExpression(INTERVAL_PRESETS[idx].cron);
            }}
          >
            <option value={-1}>Custom...</option>
            {INTERVAL_PRESETS.map((p, i) => (
              <option key={i} value={i}>{p.label}</option>
            ))}
          </select>
          {selectedPreset === -1 && (
            <input
              value={cronExpression}
              onChange={(e) => setCronExpression(e.target.value)}
              placeholder="*/30 * * * *"
              style={{ marginTop: 4 }}
            />
          )}
          <div style={{ fontSize: 10, color: "var(--text-muted)", marginTop: 2 }}>
            Cron: {cronExpression}
          </div>
        </div>
      ) : (
        <div style={inputStyle}>
          <label style={labelStyle}>Cron Expression (5-field)</label>
          <input
            value={cronExpression}
            onChange={(e) => setCronExpression(e.target.value)}
            placeholder="*/30 * * * *"
          />
          <div style={{ fontSize: 10, color: "var(--text-muted)", marginTop: 2 }}>
            min hour dom month dow
          </div>
        </div>
      )}

      <div style={inputStyle}>
        <label style={labelStyle}>Working Directory</label>
        <input
          value={workingDirectory}
          onChange={(e) => setWorkingDirectory(e.target.value)}
          placeholder="/Users/you/project"
        />
      </div>

      <div style={{ ...inputStyle, display: "flex", gap: 12 }}>
        <Checkbox
          label="Catch-up on wake"
          checked={catchUpOnWake}
          onChange={setCatchUpOnWake}
        />
        <Checkbox
          label="Notify on fail"
          checked={notifyOnFail}
          onChange={setNotifyOnFail}
        />
      </div>

      {mode === "advanced" && (
        <>
          <div style={{ ...inputStyle, display: "flex", gap: 12 }}>
            <Checkbox
              label="Allow parallel"
              checked={allowParallel}
              onChange={setAllowParallel}
            />
          </div>

          <div style={inputStyle}>
            <label style={labelStyle}>Timeout (seconds)</label>
            <input
              type="number"
              value={maxTimeoutSecs}
              onChange={(e) => setMaxTimeoutSecs(e.target.value)}
              placeholder="No timeout"
            />
          </div>

          <div style={inputStyle}>
            <label style={labelStyle}>Claude CLI Flags</label>
            <input
              value={claudeFlags}
              onChange={(e) => setClaudeFlags(e.target.value)}
              placeholder="--model sonnet --allowedTools Read,Write"
            />
          </div>
        </>
      )}

      <div style={{ display: "flex", gap: 8, marginTop: 12 }}>
        <button
          onClick={handleSubmit}
          style={{
            flex: 1,
            background: "var(--accent)",
            color: "#fff",
            padding: "8px 0",
            borderRadius: "var(--radius)",
            fontWeight: 600,
          }}
        >
          {editJob ? "Save Changes" : "Create Job"}
        </button>
        <button
          onClick={onCancel}
          style={{
            padding: "8px 16px",
            borderRadius: "var(--radius)",
            border: "1px solid var(--border)",
            color: "var(--text-secondary)",
          }}
        >
          Cancel
        </button>
      </div>
    </div>
  );
};

function Checkbox({
  label,
  checked,
  onChange,
}: {
  label: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <label style={{
      display: "flex",
      alignItems: "center",
      gap: 4,
      fontSize: 12,
      color: "var(--text-secondary)",
      cursor: "pointer",
    }}>
      <input
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        style={{ width: "auto", accentColor: "var(--accent)" }}
      />
      {label}
    </label>
  );
}
