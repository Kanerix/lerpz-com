// @ts-nocheck
import type { ModelSettings } from './modelSettings';

/**
 * Parameters for updating an existing model.
 *
 * Every field is optional; omitted fields are left unchanged.
 */
export interface UpdateModelRequest {
  /**
     * Model alias sent unchanged to the gateway.
     * @nullable
     */
  deployment_name?: string | null;
  /**
     * Longer description of the model.
     * @nullable
     */
  description?: string | null;
  /**
     * Human-readable name shown in UIs.
     * @nullable
     */
  display_name?: string | null;
  /**
     * Input/output modalities the model supports (e.g. `text`, `image`).
     * @nullable
     */
  modalities?: string[] | null;
  /**
     * Upstream provider recorded as catalogue metadata.
     * @nullable
     */
  provider?: string | null;
  settings?: null | ModelSettings;
}
