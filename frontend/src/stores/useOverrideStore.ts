import { create } from 'zustand';
import { immer } from 'zustand/middleware/immer';
import type { ImageOverrides, OverrideDiff } from '../types/override';

export type OverrideLevel = 'all' | 'template' | 'group' | 'image';

export interface OverrideState {
  // --- V1 properties (kept for backward compatibility) ---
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

  // --- V2 properties (override level system) ---
  activeLevel: OverrideLevel;
  overrides: Record<OverrideLevel, Record<string, Record<string, unknown>>>;

  setLevel: (level: OverrideLevel) => void;
  setOverrideV2: (nodeId: string, key: string, value: unknown, level?: OverrideLevel) => void;
  clearOverrideV2: (nodeId: string, key: string, level?: OverrideLevel) => void;
  getEffectiveValueV2: (nodeId: string, key: string) => { value: unknown; source: OverrideLevel } | undefined;
  hasOverrideV2: (nodeId: string, key: string, level?: OverrideLevel) => boolean;
  getOverrideStatus: (nodeId: string, key: string) => 'inherited' | 'override';
}

const EMPTY_LEVELS: OverrideLevel[] = ['all', 'template', 'group', 'image'];

export const useOverrideStore = create<OverrideState>()(
  immer((set, get) => ({
    // --- V1 state & methods ---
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
    clearAllOverrides: () => set((s) => {
      s.images = {};
      s.overrides = { all: {}, template: {}, group: {}, image: {} };
    }),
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

    // --- V2 state & methods ---
    activeLevel: 'all',
    overrides: { all: {}, template: {}, group: {}, image: {} },

    setLevel: (level) => set((s) => { s.activeLevel = level; }),

    setOverrideV2: (nodeId, key, value, level) => {
      const targetLevel = level ?? get().activeLevel;
      set((s) => {
        if (!s.overrides[targetLevel][nodeId]) {
          s.overrides[targetLevel][nodeId] = {};
        }
        s.overrides[targetLevel][nodeId][key] = value;
      });
    },

    clearOverrideV2: (nodeId, key, level) => {
      const targetLevel = level ?? get().activeLevel;
      set((s) => {
        if (s.overrides[targetLevel][nodeId]) {
          delete s.overrides[targetLevel][nodeId][key];
        }
      });
    },

    getEffectiveValueV2: (nodeId, key) => {
      const state = get();
      const { overrides } = state;
      for (const lvl of ['image', 'group', 'template', 'all'] as OverrideLevel[]) {
        const val = overrides[lvl]?.[nodeId]?.[key];
        if (val !== undefined) return { value: val, source: lvl };
      }
      return undefined;
    },

    hasOverrideV2: (nodeId, key, level) => {
      const targetLevel = level ?? get().activeLevel;
      return get().overrides[targetLevel]?.[nodeId]?.[key] !== undefined;
    },

    getOverrideStatus: (nodeId, key) => {
      const state = get();
      const { overrides } = state;
      for (const lvl of EMPTY_LEVELS) {
        if (overrides[lvl]?.[nodeId]?.[key] !== undefined) return 'override';
      }
      return 'inherited';
    },
  })),
);
