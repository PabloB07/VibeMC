export function addProjectToHistory(projects, project) {
  return [
    project,
    ...projects.filter((existingProject) => existingProject.projectId !== project.projectId),
  ];
}
