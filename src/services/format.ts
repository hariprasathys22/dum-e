import type { Meeting, Todo } from "./types";

/** Parses YYYY-MM-DD as a local date. Returns null for free text such as "next Friday". */
export function parseDate(value: string | null): Date | null {
  const match = value?.match(/^(\d{4})-(\d{2})-(\d{2})/);
  if (!match) return null;
  return new Date(Number(match[1]), Number(match[2]) - 1, Number(match[3]));
}

export function toIsoDate(date: Date): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

export function daysFromToday(date: Date): number {
  const now = new Date();
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  return Math.round((date.getTime() - today.getTime()) / 86_400_000);
}

export function formatDate(value: string | null): string {
  const date = parseDate(value);
  if (!date) return value ?? "No date";
  return date.toLocaleDateString(undefined, { day: "numeric", month: "short", year: "numeric" });
}

export function formatTimeRange({ start_time, end_time }: Meeting): string | null {
  if (start_time && end_time) return `${start_time} – ${end_time}`;
  return start_time ?? end_time;
}

export function describeDeadline(todo: Todo): { label: string; overdue: boolean } | null {
  if (!todo.deadline) return null;
  const date = parseDate(todo.deadline);
  if (!date) return { label: todo.deadline, overdue: false };
  const label = formatDate(todo.deadline);
  if (todo.status === "completed") return { label, overdue: false };
  const days = daysFromToday(date);
  if (days < 0) return { label: `Overdue, ${label}`, overdue: true };
  if (days === 0) return { label: "Due today", overdue: false };
  if (days === 1) return { label: "Due tomorrow", overdue: false };
  return { label: `Due ${label}`, overdue: false };
}

/** Newest meeting first; undated meetings go last. */
export function byMeetingDate(a: Meeting, b: Meeting): number {
  const key = (m: Meeting) => `${m.meeting_date ?? ""} ${m.start_time ?? ""}`;
  return key(b).localeCompare(key(a)) || b.id - a.id;
}

export function plural(count: number, noun: string): string {
  return `${count} ${noun}${count === 1 ? "" : "s"}`;
}

export function blankToNull(value: string): string | null {
  return value.trim() || null;
}
