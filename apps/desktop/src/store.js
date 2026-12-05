import { create } from 'zustand';
import { createJSONStorage, persist } from 'zustand/middleware';
import { defaultValues } from './lib/projectConfig';
import { addProjectToHistory } from './lib/projectHistory';

export const useProjectStore = create(persist(
  (set) => ({
    config: defaultValues,
    createdProjects: [],
    setConfig: (config) => set({ config }),
    addCreatedProject: (project) => set((state) => ({
      createdProjects: addProjectToHistory(state.createdProjects, project),
    })),
    updateCreatedProjectDirectory: (projectId, projectDirectory) => set((state) => ({
      createdProjects: state.createdProjects.map((project) => (
        project.projectId === projectId ? { ...project, projectDirectory } : project
      )),
    })),
  }),
  {
    name: 'vibemc-project-draft',
    version: 1,
    storage: createJSONStorage(() => localStorage),
    migrate: (persistedState) => {
      if (persistedState?.config?.platform !== 'pufferfish') return persistedState;
      return {
        ...persistedState,
        config: { ...persistedState.config, platform: 'paper' },
      };
    },
  },
));
