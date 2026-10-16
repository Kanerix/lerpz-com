// @ts-nocheck
import type { ModelSettings } from './modelSettings';

/**
 * An AI model available through the LiteLLM proxy.
 */
export interface ModelResponse {
  /** Timestamp of when the model was created. */
  created_at: string;
  /** LiteLLM model alias sent unchanged to the proxy. */
  deployment_name: string;
  /**
     * Optional longer description of the model.
     * @nullable
     */
  description?: string | null;
  /** Human-readable name shown in UIs. */
  display_name: string;
  /** Unique model identifier. */
  id: string;
  /** Input/output modalities the model supports. */
  modalities: string[];
  /** Upstream provider recorded as catalogue metadata. */
  provider: string;
  /** Provider/runtime settings as a JSON object. */
  settings: ModelSettings;
  /** Timestamp of the last update. */
  updated_at: string;
}
