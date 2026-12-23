import { useEffect, useState } from "react";
import { EmptyState } from "../components/EmptyState";
import { Icon } from "../components/Icon";
import { STATUS_LABELS } from "../components/TaskItem";
import { useAppData } from "../hooks/useAppData";
import { useRecording } from "../hooks/useRecording";
import { useSpeech } from "../hooks/useSpeech";
import { api } from "../services/api";
import { daysFromToday, describeDeadline, formatDate, parseDate, toLocalTimes } from "../services/format";
import type { Navigate } from "../services/route";
import type { TodoStatus } from "../services/types";

const STATUSES: TodoStatus[] = ["completed", "in_progress", "pending"];

interface Props {
  navigate: Navigate;
  onNewMeeting: () => void;
  onRecord: () => void;
}

export function Dashboard({ navigate, onNewMeeting, onRecord }: Props) {
  const { recording } = useRecording();
  const speech = useSpeech();
  const transcribing = Boolean(speech.status?.job && speech.status.job.meeting_id !== null);
  const { meetings, todos } = useAppData();
  const [summaries, setSummaries] = useState<Record<number, string | null>>({});

  const recent = meetings.slice(0, 4);
  const recentIds = recent.map((m) => m.id).join(",");

  useEffect(() => {
    if (!recentIds) return;
    let cancelled = false;
    const ids = recentIds.split(",").map(Number);
    Promise.all(ids.map(async (id) => [id, (await api.getNotes(id))?.summary ?? null] as const))
      .then((entries) => !cancelled && setSummaries(Object.fromEntries(entries)))
      // Summaries are a preview here; the meeting page reports load errors.
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [recentIds]);

  const count = (status: TodoStatus) => todos.filter((t) => t.status === status).length;
  const upcoming = todos
    .flatMap((todo) => {
      const date = parseDate(todo.deadline);
      return date && todo.status !== "completed" ? [{ todo, days: daysFromToday(date) }] : [];
    })
    .sort((a, b) => a.days - b.days);
  const titles = new Map(meetings.map((m) => [m.id, m.title]));

  const stats = [
    { label: "Meetings", value: meetings.length, go: () => navigate({ page: "meetings" }) },
    ...(["pending", "in_progress", "completed"] as const).map((status) => ({
      label: `${STATUS_LABELS[status]} tasks`,
      value: count(status),
      go: () => navigate({ page: "tasks", filter: status }),
    })),
  ];

  return (
    <>
      <header className="page-header">
        <div>
          <h1>Dashboard</h1>
          <p>
            {new Date().toLocaleDateString(undefined, { weekday: "long", day: "numeric", month: "long" })}
          </p>
        </div>
        <div className="header-actions">
          <button type="button" className="button" onClick={onNewMeeting}>
            <Icon name="plus" /> New meeting
          </button>
          <button
            type="button"
            className="button button-primary"
            disabled={recording !== null || transcribing}
            onClick={onRecord}
          >
            <Icon name="record" /> Record meeting
          </button>
        </div>
      </header>

      <section className="card stats" aria-label="Overview">
        {stats.map((stat) => (
          <button key={stat.label} type="button" className="stat" onClick={stat.go}>
            <span className="stat-label">{stat.label}</span>
            <span className="stat-value">{stat.value}</span>
          </button>
        ))}
      </section>

      <div className="split">
        <section className="card">
          <header className="card-header">
            <h2>Recent meetings</h2>
            {meetings.length > 0 && (
              <button type="button" className="link" onClick={() => navigate({ page: "meetings" })}>
                View all
              </button>
            )}
          </header>
          {recent.length === 0 ? (
            <EmptyState title="No meetings yet" text="Create a meeting to keep its transcript, notes and tasks together.">
              <button type="button" className="button" onClick={onNewMeeting}>
                New meeting
              </button>
            </EmptyState>
          ) : (
            <ul className="rows">
              {recent.map((meeting) => (
                <li key={meeting.id}>
                  <button
                    type="button"
                    className="recent"
                    onClick={() => navigate({ page: "meeting", id: meeting.id })}
                  >
                    <span className="recent-top">
                      <span className="row-title">{meeting.title}</span>
                      <span className="row-date">{formatDate(toLocalTimes(meeting).date)}</span>
                    </span>
                    <span className="recent-summary">{summaries[meeting.id] ?? "No summary yet"}</span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </section>

        <div className="stack">
          <section className="card">
            <header className="card-header">
              <h2>Task progress</h2>
            </header>
            {todos.length === 0 ? (
              <p className="quiet">Progress appears once you add tasks.</p>
            ) : (
              <div className="progress">
                <p className="progress-figure">
                  <strong>{Math.round((count("completed") / todos.length) * 100)}%</strong> completed
                </p>
                <div className="progress-bar" aria-hidden="true">
                  {STATUSES.filter((s) => count(s) > 0).map((status) => (
                    <span key={status} className={`fill-${status}`} style={{ flexGrow: count(status) }} />
                  ))}
                </div>
                <ul className="legend">
                  {STATUSES.map((status) => (
                    <li key={status}>
                      <i className={`fill-${status}`} />
                      {STATUS_LABELS[status]}
                      <b>{count(status)}</b>
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </section>

          <section className="card">
            <header className="card-header">
              <h2>Upcoming deadlines</h2>
            </header>
            {upcoming.length === 0 ? (
              <p className="quiet">No open tasks have a deadline.</p>
            ) : (
              <ul className="rows">
                {upcoming.slice(0, 4).map(({ todo }) => {
                  const deadline = describeDeadline(todo);
                  return (
                    <li key={todo.id}>
                      <button
                        type="button"
                        className="deadline"
                        onClick={() => navigate({ page: "meeting", id: todo.meeting_id })}
                      >
                        <span className="deadline-task">{todo.task}</span>
                        <span className="meta">
                          <span className={deadline?.overdue ? "overdue" : undefined}>{deadline?.label}</span>
                          <span className="ellipsis">{titles.get(todo.meeting_id)}</span>
                        </span>
                      </button>
                    </li>
                  );
                })}
              </ul>
            )}
          </section>
        </div>
      </div>
    </>
  );
}
