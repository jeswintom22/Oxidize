import { topics } from "./topics";

const storageKey = "oxidise.completed";

export function readCompletedTopics(fallback: string[] = []): string[] {
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(storageKey) ?? "[]");
    return Array.isArray(saved) ? topics.filter(topic => saved.includes(topic.id)).map(topic => topic.id) : [];
  } catch {
    return fallback;
  }
}

export function saveTopicCompletion(id: string, complete: boolean, fallback: string[]): string[] {
  const current = new Set(readCompletedTopics(fallback));
  if (complete) current.add(id);
  else current.delete(id);
  const next = [...current];
  try {
    localStorage.setItem(storageKey, JSON.stringify(next));
  } catch {
    // Completion still works within the open lesson when storage is unavailable.
  }
  return next;
}
