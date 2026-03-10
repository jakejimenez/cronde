import React from "react";

interface FooterProps {
  onNewJob: () => void;
  onSettings: () => void;
}

export const Footer: React.FC<FooterProps> = ({ onNewJob, onSettings }) => {
  return (
    <div style={{
      padding: "10px 16px",
      display: "flex",
      justifyContent: "space-between",
      borderTop: "1px solid var(--border)",
    }}>
      <button
        onClick={onNewJob}
        style={{
          background: "var(--accent)",
          color: "#fff",
          padding: "6px 14px",
          borderRadius: "var(--radius)",
          fontWeight: 600,
          fontSize: 12,
        }}
      >
        + New Job
      </button>
      <button
        onClick={onSettings}
        style={{
          padding: "6px 10px",
          borderRadius: "var(--radius)",
          color: "var(--text-secondary)",
          fontSize: 26,
          lineHeight: 1,
        }}
        title="Settings"
      >
        &#9881;
      </button>
    </div>
  );
};
