import { create } from 'zustand';
import { subscribeWithSelector } from 'zustand/middleware';
import type { OpSchema, OpCategory } from '../types/schema';

export interface PluginState {
  categories: OpCategory[];
  setCategories: (categories: OpCategory[]) => void;

  allOperators: OpSchema[];
  setAllOperators: (ops: OpSchema[]) => void;

  searchQuery: string;
  setSearchQuery: (query: string) => void;
  filteredOperators: () => OpSchema[];

  selectedCategory: string | null;
  setSelectedCategory: (id: string | null) => void;

  isLoading: boolean;
  setIsLoading: (loading: boolean) => void;
}

export const usePluginStore = create<PluginState>()(
  subscribeWithSelector((set, get) => ({
    categories: [],
    setCategories: (categories) => set({ categories }),

    allOperators: [],
    setAllOperators: (ops) => set({ allOperators: ops }),

    searchQuery: '',
    setSearchQuery: (query) => set({ searchQuery: query }),

    filteredOperators: () => {
      const { allOperators, searchQuery, selectedCategory } = get();
      let result = allOperators;
      if (selectedCategory) {
        result = result.filter((op) => op.category === selectedCategory);
      }
      if (searchQuery) {
        const q = searchQuery.toLowerCase();
        result = result.filter(
          (op) =>
            op.name.toLowerCase().includes(q) ||
            op.description.toLowerCase().includes(q) ||
            op.op_id.toLowerCase().includes(q),
        );
      }
      return result;
    },

    selectedCategory: null,
    setSelectedCategory: (id) => set({ selectedCategory: id }),

    isLoading: false,
    setIsLoading: (loading) => set({ isLoading: loading }),
  })),
);
