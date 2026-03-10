import { useState, useEffect, useCallback } from "react";
import { Header } from "./components/Header";
import { Footer } from "./components/Footer";
import { JobList } from "./components/JobList";
import { JobForm } from "./components/JobForm";
import { RunLogViewer } from "./components/RunLogViewer";
import { SettingsPanel } from "./components/SettingsPanel";
import { useJobs } from "./hooks/useJobs";
import { useSchedulerEvents } from "./hooks/useSchedulerEvents";
import type { SchedulerStatus, Job, CreateJobRequest, Run } from "./lib/types";
import * as api from "./lib/invoke";

type View = "list" | "new-job" | "edit-job" | "settings";

function App() {
  const { jobs, refresh, create, update, remove, toggle, runNow } = useJobs();
  const [view, setView] = useState<View>("list");
  const [status, setStatus] = useState<SchedulerStatus | null>(null);
  const [viewingLog, setViewingLog] = useState<{ runId: string; isLive: boolean } | null>(null);
  const [editingJob, setEditingJob] = useState<Job | null>(null);
  const [formMode, setFormMode] = useState<"simple" | "advanced">("simple");

  const refreshAll = useCallback(async () => {
    await refresh();
    try {
      const s = await api.getSchedulerStatus();
      setStatus(s);
    } catch {
      // ignore
    }
  }, [refresh]);

  useSchedulerEvents(refreshAll);

  useEffect(() => {
    refreshAll();
    // Refresh status periodically
    const interval = setInterval(refreshAll, 15000);
    return () => clearInterval(interval);
  }, [refreshAll]);

  useEffect(() => {
    api.getSettings().then((s) => {
      setFormMode((s.form_mode as "simple" | "advanced") || "simple");
    }).catch(() => {});
  }, [view]);

  const handleCreateJob = async (req: CreateJobRequest) => {
    try {
      await create(req);
      setView("list");
    } catch (e) {
      alert(String(e));
    }
  };

  const handleEditJob = async (req: CreateJobRequest) => {
    if (!editingJob) return;
    try {
      await update(editingJob.id, req);
      setEditingJob(null);
      setView("list");
    } catch (e) {
      alert(String(e));
    }
  };

  const handleEdit = (id: string) => {
    const found = jobs.find((j) => j.job.id === id);
    if (found) {
      setEditingJob(found.job);
      setView("edit-job");
    }
  };

  const handleKillJob = async (jobId: string) => {
    try {
      const runs: Run[] = await api.getJobRuns(jobId, 10);
      for (const run of runs) {
        if (run.status === "running") {
          await api.cancelRun(run.id);
        }
      }
      await refreshAll();
    } catch {
      // ignore
    }
  };

  const handleKillAll = async () => {
    const runningJobs = jobs.filter((j) => j.active_run_count > 0);
    for (const j of runningJobs) {
      await handleKillJob(j.job.id);
    }
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100%" }}>
      <Header status={status} jobs={jobs} onKillJob={handleKillJob} onKillAll={handleKillAll} />

      {view === "list" && (
        <JobList
          jobs={jobs}
          onRunNow={runNow}
          onToggle={toggle}
          onDelete={remove}
          onViewLog={(runId, isLive) => setViewingLog({ runId, isLive: isLive ?? false })}
          onEdit={handleEdit}
        />
      )}

      {view === "new-job" && (
        <JobForm
          mode={formMode}
          onSubmit={handleCreateJob}
          onCancel={() => setView("list")}
        />
      )}

      {view === "edit-job" && editingJob && (
        <JobForm
          mode={formMode}
          editJob={editingJob}
          onSubmit={handleEditJob}
          onCancel={() => {
            setEditingJob(null);
            setView("list");
          }}
        />
      )}

      {view === "settings" && (
        <SettingsPanel onClose={() => setView("list")} />
      )}

      {view === "list" && (
        <Footer
          onNewJob={() => setView("new-job")}
          onSettings={() => setView("settings")}
        />
      )}

      {viewingLog && (
        <RunLogViewer
          runId={viewingLog.runId}
          isLive={viewingLog.isLive}
          onClose={() => setViewingLog(null)}
        />
      )}
    </div>
  );
}

export default App;
