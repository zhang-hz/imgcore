import { create } from 'zustand';
import { immer } from 'zustand/middleware/immer';
import type { ImageOverrides, OverrideDiff } from '../types/override';

export interface OverrideState {
  // 覆盖键含节点维度：(nodeId, imageId, paramKey)（审计 F03——同一参数
  // key 跨节点/跨图片不得串值）。两层 Record：nodeId → imageId → 覆盖集。
  images: Record<string, Record<string, ImageOverrides>>;
  activeImageId: string | null;
  enabled: boolean;

  setActiveImage: (id: string | null) => void;
  setEnabled: (enabled: boolean) => void;
  setOverride: (nodeId: string, imageId: string, paramKey: string, value: unknown, originalValue: unknown) => void;
  removeOverride: (nodeId: string, imageId: string, paramKey: string) => void;
  clearOverrides: (nodeId: string, imageId: string) => void;
  clearAllOverrides: () => void;
  getOverrideDiff: (nodeId: string, imageId: string, baseParams: Record<string, unknown>) => OverrideDiff[];
  hasOverride: (nodeId: string, imageId: string, paramKey: string) => boolean;
  getEffectiveValue: (nodeId: string, imageId: string, paramKey: string, baseValue: unknown) => unknown;
}

export const useOverrideStore = create<OverrideState>()(
  immer((set, get) => ({
    // --- V1 state & methods ---
    images: {},
    activeImageId: null,
    enabled: false,

    setActiveImage: (id) => set((s) => { s.activeImageId = id; }),
    setEnabled: (enabled) => set((s) => { s.enabled = enabled; }),
    setOverride: (nodeId, imageId, paramKey, value, originalValue) =>
      set((s) => {
        if (!s.images[nodeId]) {
          s.images[nodeId] = {};
        }
        if (!s.images[nodeId][imageId]) {
          s.images[nodeId][imageId] = { imageId, overrides: {} };
        }
        s.images[nodeId][imageId].overrides[paramKey] = {
          paramKey,
          value,
          originalValue,
          createdAt: Date.now(),
        };
      }),
    removeOverride: (nodeId, imageId, paramKey) =>
      set((s) => {
        if (s.images[nodeId]?.[imageId]) {
          delete s.images[nodeId][imageId].overrides[paramKey];
        }
      }),
    clearOverrides: (nodeId, imageId) =>
      set((s) => {
        if (s.images[nodeId]?.[imageId]) {
          s.images[nodeId][imageId].overrides = {};
        }
      }),
    clearAllOverrides: () => set((s) => {
      s.images = {};
    }),
    getOverrideDiff: (nodeId, imageId, baseParams) => {
      const state = get();
      const imageOverrides = state.images[nodeId]?.[imageId];
      if (!imageOverrides) return [];
      return Object.entries(baseParams).map(([key, baseValue]) => {
        const override = imageOverrides.overrides[key];
        return {
          paramKey: key,
          baseValue,
          overrideValue: override?.value,
          isActive: override !== undefined,
        };
      });
    },
    hasOverride: (nodeId, imageId, paramKey) => {
      const state = get();
      return !!state.images[nodeId]?.[imageId]?.overrides[paramKey];
    },
    getEffectiveValue: (nodeId, imageId, paramKey, baseValue) => {
      const state = get();
      return state.images[nodeId]?.[imageId]?.overrides[paramKey]?.value ?? baseValue;
    },
  })),
);
