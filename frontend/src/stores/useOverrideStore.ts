import { create } from 'zustand';
import { immer } from 'zustand/middleware/immer';
import type { ImageOverrides, OverrideDiff } from '../types/override';

export interface OverrideState {
  images: Record<string, ImageOverrides>;
  activeImageId: string | null;
  enabled: boolean;

  setActiveImage: (id: string | null) => void;
  setEnabled: (enabled: boolean) => void;
  setOverride: (imageId: string, paramKey: string, value: unknown, originalValue: unknown) => void;
  removeOverride: (imageId: string, paramKey: string) => void;
  clearOverrides: (imageId: string) => void;
  clearAllOverrides: () => void;
  getOverrideDiff: (imageId: string, baseParams: Record<string, unknown>) => OverrideDiff[];
  hasOverride: (imageId: string, paramKey: string) => boolean;
  getEffectiveValue: (imageId: string, paramKey: string, baseValue: unknown) => unknown;
}

export const useOverrideStore = create<OverrideState>()(
  immer((set, get) => ({
    images: {},
    activeImageId: null,
    enabled: false,

    setActiveImage: (id) => set((s) => { s.activeImageId = id; }),
    setEnabled: (enabled) => set((s) => { s.enabled = enabled; }),
    setOverride: (imageId, paramKey, value, originalValue) =>
      set((s) => {
        if (!s.images[imageId]) {
          s.images[imageId] = { imageId, overrides: {} };
        }
        s.images[imageId].overrides[paramKey] = {
          paramKey,
          value,
          originalValue,
          createdAt: Date.now(),
        };
      }),
    removeOverride: (imageId, paramKey) =>
      set((s) => {
        if (s.images[imageId]) {
          delete s.images[imageId].overrides[paramKey];
        }
      }),
    clearOverrides: (imageId) =>
      set((s) => {
        if (s.images[imageId]) {
          s.images[imageId].overrides = {};
        }
      }),
    clearAllOverrides: () => set((s) => { s.images = {}; }),
    getOverrideDiff: (imageId, baseParams) => {
      const state = get();
      const imageOverrides = state.images[imageId];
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
    hasOverride: (imageId, paramKey) => {
      const state = get();
      return !!state.images[imageId]?.overrides[paramKey];
    },
    getEffectiveValue: (imageId, paramKey, baseValue) => {
      const state = get();
      return state.images[imageId]?.overrides[paramKey]?.value ?? baseValue;
    },
  })),
);
