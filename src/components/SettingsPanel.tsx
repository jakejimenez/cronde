import React, { useState, useEffect } from "react";
import * as api from "../lib/invoke";

interface SettingsPanelProps {
  onClose: () => void;
}

export const SettingsPanel: React.FC<SettingsPanelProps> = ({ onClose }) => {
  const [defaultModel, setDefaultModel] = useState("sonnet");
  const [formMode, setFormMode] = useState("simple");
  const [maxConcurrency, setMaxConcurrency] = useState("3");
  const [retentionDays, setRetentionDays] = useState("30");
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api.getSettings().then((s) => {
      setDefaultModel(s.default_model || "sonnet");
      setFormMode(s.form_mode || "simple");
      setMaxConcurrency(s.max_concurrency || "3");
      setRetentionDays(s.log_retention_days || "30");
      setLoading(false);
    }).catch(() => setLoading(false));
  }, []);

  const save = async () => {
    await api.updateSettings({
      default_model: defaultModel,
      form_mode: formMode,
      max_concurrency: maxConcurrency,
      log_retention_days: retentionDays,
    });
    onClose();
  };

  if (loading) return null;

  const labelStyle: React.CSSProperties = {
    fontSize: 11,
    color: "var(--text-muted)",
    display: "block",
    marginBottom: 3,
  };

  return (
    <div style={{ flex: 1, overflowY: "auto", padding: 16 }}>
      <div style={{ fontSize: 15, fontWeight: 600, marginBottom: 12 }}>
        Settings
      </div>

      <div style={{ marginBottom: 10 }}>
        <label style={labelStyle}>Default Model</label>
        <select value={defaultModel} onChange={(e) => setDefaultModel(e.target.value)}>
          <option value="sonnet">Sonnet</option>
          <option value="opus">Opus</option>
          <option value="haiku">Haiku</option>
        </select>
      </div>

      <div style={{ marginBottom: 10 }}>
        <label style={labelStyle}>Job Form Mode</label>
        <select value={formMode} onChange={(e) => setFormMode(e.target.value)}>
          <option value="simple">Simple (guided)</option>
          <option value="advanced">Advanced (power user)</option>
        </select>
      </div>

      <div style={{ marginBottom: 10 }}>
        <label style={labelStyle}>Max Concurrency</label>
        <input
          type="number"
          min="1"
          max="10"
          value={maxConcurrency}
          onChange={(e) => setMaxConcurrency(e.target.value)}
        />
      </div>

      <div style={{ marginBottom: 10 }}>
        <label style={labelStyle}>Log Retention (days)</label>
        <input
          type="number"
          min="1"
          value={retentionDays}
          onChange={(e) => setRetentionDays(e.target.value)}
        />
      </div>

      <div style={{ display: "flex", gap: 8, marginTop: 16 }}>
        <button
          onClick={save}
          style={{
            flex: 1,
            background: "var(--accent)",
            color: "#fff",
            padding: "8px 0",
            borderRadius: "var(--radius)",
            fontWeight: 600,
          }}
        >
          Save
        </button>
        <button
          onClick={onClose}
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
