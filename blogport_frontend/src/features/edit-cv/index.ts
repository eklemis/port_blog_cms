// Public API of the edit-cv feature.
export { default as CollectionCard } from './ui/collection-card.svelte';
export { default as ExperienceList } from './ui/experience-list.svelte';
export { default as HighlightedProjectsCard } from './ui/highlighted-projects-card.svelte';
export { default as WrittenIn } from './ui/written-in.svelte';
export { patchCv, replaceExperiences, type CvChanges, type SaveResult } from './api/cv';
