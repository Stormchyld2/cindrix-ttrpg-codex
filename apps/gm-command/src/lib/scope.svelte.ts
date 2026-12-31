/** Which campaign folder the table records belong to. Empty: the records kept outside any folder. */
class Scope { project = $state(""); }
export const scope = new Scope();
export const scopedTo = (key: string, project: string) => (project ? `${key}@${project}` : key);
export const scoped = (key: string) => scopedTo(key, scope.project);
