// @ts-nocheck
import type { ModelSettings } from './modelSettings';

/**
 * Parameters for creating a new model.
 */
export interface CreateModelRequest {
  /** Model alias sent unchanged to the gateway. */
  deployment_name: string;
  /**
     * Optional longer description of the model.
     * @nullable
     */
  description?: string | null;
  /** Human-readable name shown in UIs (e.g. `GPT-4o`). */
  display_name: string;
  /** Input/output modalities the model supports (e.g. `text`, `image`). Defaults to `[]`. */
  modalities?: string[];
  /** Upstream provider recorded as catalogue metadata. */
  provider: string;
  settings?: null | ModelSettings;
}
