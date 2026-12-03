import { create } from 'zustand';
import { createJSONStorage, persist } from 'zustand/middleware';
import { defaultValues } from './lib/projectConfig';

export const useProjectStore = create(persist(
  (set) => ({
    config: defaultValues,
    setConfig: (config) => set({ config }),
  }),
  {
    name: 'vibemc-project-draft',
    storage: createJSONStorage(() => localStorage),
  },
));
