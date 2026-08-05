/** Override system: parameter values that differ from the base preset. */

export interface ParamOverride {
  paramKey: string;
  value: unknown;
  originalValue: unknown;
  createdAt: number;
}

export interface ImageOverrides {
  imageId: string;
  overrides: Record<string, ParamOverride>;
}

export interface OverrideState {
  /** All overrides keyed by (nodeId, imageId)（审计 F03 节点维度扩展） */
  images: Record<string, Record<string, ImageOverrides>>;
  /** Currently selected image ID for override editing */
  activeImageId: string | null;
  /** Whether override mode is enabled */
  enabled: boolean;
}

export interface OverrideDiff {
  paramKey: string;
  baseValue: unknown;
  overrideValue: unknown;
  isActive: boolean;
}
