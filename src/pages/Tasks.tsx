import { useState } from "react";
import { EmptyState } from "../components/EmptyState";
import { Icon } from "../components/Icon";
import { SearchField } from "../components/SearchField";
import { Segmented } from "../components/Segmented";
import { TaskDialog } from "../components/TaskDialog";
import { STATUS_LABELS, TaskItem } from "../components/TaskItem";
import { useAppData } from "../hooks/useAppData";
import type { Navigate, TaskFilter } from "../services/route";
import type { Todo } from "../services/types";

const FILTERS: TaskFilter[] = ["all", "review", "pending", "in_progress", "completed"];
const FILTER_LABELS: Record<TaskFilter, string> = { all: "All", review: "Needs review", ...STATUS_LABELS };

const passes = (todo: Todo, filter: TaskFilter) =>
  filter === "all" || (filter === "review" ? todo.needs_review : todo.status === filter);

export function Tasks({ initialFilter, navigate }: { initialFilter: TaskFilter; navigate: Navigate }) {
  const { meetings, todos } = useAppData();
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<TaskFilter>(initialFilter);
  const [adding, setAdding] = useState(false);

  const titles = new Map(meetings.map((m) => [m.id, m.title]));
  const needle = query.trim().toLowerCase();
  const matching = todos.filter((t) =>
    `${t.task} ${t.assigned_to ?? ""} ${titles.get(t.meeting_id) ?? ""}`.toLowerCase().includes(needle),
  );
  const visible = matching.filter((t) => passes(t, filter));

  return (
    <>
      <header className="page-header">
        <div>
          <h1>Tasks</h1>
          <p>Action items from all your meetings</p>
        </div>
        <button
          type="button"
          className="button button-primary"
          disabled={meetings.length === 0}
          onClick={() => setAdding(true)}
        >
          <Icon name="plus" /> New task
        </button>
      </header>

      <div className="toolbar">
        <SearchField label="Search tasks, owners or meetings" value={query} onChange={setQuery} />
        <Segmented
          label="Filter by status"
          value={filter}
          onChange={setFilter}
          options={FILTERS.filter(
            (value) => value !== "review" || filter === "review" || todos.some((t) => t.needs_review),
          ).map((value) => ({
            value,
            label: FILTER_LABELS[value],
            count: matching.filter((t) => passes(t, value)).length,
          }))}
        />
      </div>

      <section className="card">
        {visible.length === 0 ? (
          meetings.length === 0 ? (
            <EmptyState title="No tasks yet" text="Every task belongs to a meeting, so create a meeting first.">
              <button type="button" className="button" onClick={() => navigate({ page: "meetings" })}>
                Go to meetings
              </button>
            </EmptyState>
          ) : todos.length === 0 ? (
            <EmptyState title="No tasks yet" text="Add the commitments people made in your meetings." />
          ) : (
            <EmptyState title="No matching tasks" text="Try another search or status." />
          )
        ) : (
          <ul className="rows">
            {visible.map((todo) => (
              <TaskItem
                key={todo.id}
                todo={todo}
                meetingTitle={titles.get(todo.meeting_id)}
                onOpenMeeting={() => navigate({ page: "meeting", id: todo.meeting_id })}
              />
            ))}
          </ul>
        )}
      </section>

      {adding && <TaskDialog onClose={() => setAdding(false)} />}
    </>
  );
}
