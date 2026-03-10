import { invoke } from "@tauri-apps/api/core";
import type {
  JobWithStatus,
  Job,
  Run,
  RunOutput,
  CreateJobRequest,
  UpdateJobRequest,
  SchedulerStatus,
} from "./types";

export async function listJobs(): Promise<JobWithStatus[]> {
  return invoke("list_jobs");
}

export async function createJob(request: CreateJobRequest): Promise<Job> {
  return invoke("create_job", { request });
}

export async function updateJob(
  id: string,
  request: UpdateJobRequest
): Promise<Job> {
  return invoke("update_job", { id, request });
}

export async function deleteJob(id: string): Promise<void> {
  return invoke("delete_job", { id });
}

export async function toggleJob(id: string, enabled: boolean): Promise<Job> {
  return invoke("toggle_job", { id, enabled });
}

export async function getJobRuns(
  jobId: string,
  limit?: number
): Promise<Run[]> {
  return invoke("get_job_runs", { jobId, limit });
}

export async function getRunOutput(runId: string): Promise<RunOutput> {
  return invoke("get_run_output", { runId });
}

export async function runJobNow(jobId: string): Promise<string> {
  return invoke("run_job_now", { jobId });
}

export async function getSchedulerStatus(): Promise<SchedulerStatus> {
  return invoke("get_scheduler_status");
}

export async function cancelRun(runId: string): Promise<void> {
  return invoke("cancel_run", { runId });
}

export async function getSettings(): Promise<Record<string, string>> {
  return invoke("get_settings");
}

export async function updateSettings(
  settings: Record<string, string>
): Promise<void> {
  return invoke("update_settings", { settings });
}
