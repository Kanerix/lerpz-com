// @ts-nocheck
import type { JobKind } from './jobKind';
import type { JobStatus } from './jobStatus';

export interface JobSummary {
  created_at: string;
  /** @nullable */
  error?: string | null;
  expires_at: string;
  /** @nullable */
  finished_at?: string | null;
  id: string;
  kind: JobKind;
  status: JobStatus;
  title: string;
}
