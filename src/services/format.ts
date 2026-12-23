import type { Meeting, MeetingTimes, Todo } from "./types";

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

/** A meeting's date and times on this computer's clock, whichever way they are stored. */
export function toLocalTimes(times: MeetingTimes): {
  date: string | null;
  start: string | null;
  end: string | null;
} {
  if (!times.starts_at) {
    return { date: times.meeting_date, start: times.start_time, end: times.end_time };
  }
  const start = new Date(times.starts_at);
  return {
    date: toIsoDate(start),
    start: clock(start),
    end: times.ends_at ? clock(new Date(times.ends_at)) : null,
  };
}

/** Stores UTC when the start is known; otherwise keeps whatever was entered. */
export function toStoredTimes(date: string, start: string, end: string): MeetingTimes {
  if (!date || !start) {
    return {
      starts_at: null,
      ends_at: null,
      meeting_date: blankToNull(date),
      start_time: blankToNull(start),
      end_time: blankToNull(end),
    };
  }
  const startsAt = new Date(`${date}T${start}`);
  const endsAt = end ? new Date(`${date}T${end}`) : null;
  // An end earlier than the start means the meeting ran past midnight.
  if (endsAt && endsAt < startsAt) endsAt.setDate(endsAt.getDate() + 1);
  return {
    starts_at: startsAt.toISOString(),
    ends_at: endsAt?.toISOString() ?? null,
    meeting_date: null,
    start_time: null,
    end_time: null,
  };
}

function clock(date: Date): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

export function formatTimeRange(meeting: MeetingTimes): string | null {
  const { start, end } = toLocalTimes(meeting);
  if (start && end) return `${start} – ${end}`;
  return start ?? end;
}

export function describeDeadline(todo: Todo): { label: string; overdue: boolean } | null {
  const date = parseDate(todo.deadline);
  if (!date) return todo.deadline_text ? { label: todo.deadline_text, overdue: false } : null;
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
  const key = (m: Meeting) => {
    const { date, start } = toLocalTimes(m);
    return `${date ?? ""} ${start ?? ""}`;
  };
  return key(b).localeCompare(key(a)) || b.id - a.id;
}

/** 65 becomes "1:05", 3725 becomes "1:02:05". */
export function formatDuration(seconds: number): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  return `${hours ? `${hours}:${pad(minutes)}` : minutes}:${pad(seconds % 60)}`;
}

export function formatGigabytes(bytes: number): string {
  return `${(bytes / 1e9).toFixed(1)} GB`;
}

export function plural(count: number, noun: string): string {
  return `${count} ${noun}${count === 1 ? "" : "s"}`;
}

export function blankToNull(value: string): string | null {
  return value.trim() || null;
}
