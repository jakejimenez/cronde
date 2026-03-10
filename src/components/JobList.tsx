import React, { useState } from "react";
import type { JobWithStatus } from "../lib/types";
import { JobRow } from "./JobRow";
import { JobDetail } from "./JobDetail";

interface JobListProps {
  jobs: JobWithStatus[];
  onRunNow: (id: string) => void;
  onToggle: (id: string, enabled: boolean) => void;
  onDelete: (id: string) => void;
  onViewLog: (runId: string, isLive?: boolean) => void;
  onEdit: (id: string) => void;
}

export const JobList: React.FC<JobListProps> = ({
  jobs,
  onRunNow,
  onToggle,
  onDelete,
  onViewLog,
  onEdit,
}) => {
  const [selectedId, setSelectedId] = useState<string | null>(null);

  if (jobs.length === 0) {
    return (
      <div style={{
        flex: 1,
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        color: "var(--text-muted)",
        fontSize: 13,
      }}>
        No jobs yet. Click "+ New Job" to create one.
      </div>
    );
  }

  return (
    <div style={{ flex: 1, overflowY: "auto" }}>
      {jobs.map((job) => (
        <div key={job.job.id}>
          <JobRow
            job={job}
            selected={selectedId === job.job.id}
            onClick={() =>
              setSelectedId(selectedId === job.job.id ? null : job.job.id)
            }
          />
          {selectedId === job.job.id && (
            <JobDetail
              job={job}
              onRunNow={onRunNow}
              onToggle={onToggle}
              onDelete={(id) => {
                onDelete(id);
                setSelectedId(null);
              }}
              onViewLog={onViewLog}
              onEdit={onEdit}
            />
          )}
        </div>
      ))}
    </div>
  );
};
