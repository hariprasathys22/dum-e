import { useState } from "react";
import { EmptyState } from "../components/EmptyState";
import { Icon } from "../components/Icon";
import { SearchField } from "../components/SearchField";
import { Segmented } from "../components/Segmented";
import { TaskDialog } from "../components/TaskDialog";
import { STATUS_LABELS, TaskItem } from "../components/TaskItem";
import { useAppData } from "../hooks/useAppData";
import type { Navigate, TaskFilter } from "../services/route";

const FILTERS: TaskFilter[] = ["all", "pending", "in_progress", "completed"];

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
  const visible = matching.filter((t) => filter === "all" || t.status === filter);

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
          options={FILTERS.map((value) => ({
            value,
            label: value === "all" ? "All" : STATUS_LABELS[value],
            count: value === "all" ? matching.length : matching.filter((t) => t.status === value).length,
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
