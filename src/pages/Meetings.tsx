import { useState } from "react";
import { EmptyState } from "../components/EmptyState";
import { Icon } from "../components/Icon";
import { SearchField } from "../components/SearchField";
import { Segmented } from "../components/Segmented";
import { useAppData } from "../hooks/useAppData";
import { formatDate, formatTimeRange, plural, toLocalTimes } from "../services/format";
import type { Navigate } from "../services/route";

type Filter = "all" | "with" | "without";

export function Meetings({ navigate, onNewMeeting }: { navigate: Navigate; onNewMeeting: () => void }) {
  const { meetings, todos } = useAppData();
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<Filter>("all");

  const needle = query.trim().toLowerCase();
  const visible = meetings.filter(
    (m) =>
      (filter === "all" || (filter === "with") === Boolean(m.transcript)) &&
      `${m.title} ${m.organizer ?? ""}`.toLowerCase().includes(needle),
  );

  return (
    <>
      <header className="page-header">
        <div>
          <h1>Meetings</h1>
          <p>{plural(meetings.length, "saved meeting")}</p>
        </div>
        <button type="button" className="button button-primary" onClick={onNewMeeting}>
          <Icon name="plus" /> New meeting
        </button>
      </header>

      <div className="toolbar">
        <SearchField label="Search by title or organizer" value={query} onChange={setQuery} />
        <Segmented
          label="Filter by transcript"
          value={filter}
          onChange={setFilter}
          options={[
            { value: "all", label: "All" },
            { value: "with", label: "With transcript" },
            { value: "without", label: "No transcript" },
          ]}
        />
      </div>

      <section className="card">
        {visible.length === 0 ? (
          meetings.length === 0 ? (
            <EmptyState title="No meetings yet" text="Create a meeting to keep its transcript, notes and tasks together." />
          ) : (
            <EmptyState title="No matching meetings" text="Try another search or filter." />
          )
        ) : (
          <ul className="rows">
            {visible.map((meeting) => {
              const open = todos.filter(
                (t) => t.meeting_id === meeting.id && t.status !== "completed",
              ).length;
              const time = formatTimeRange(meeting);
              return (
                <li key={meeting.id}>
                  <button
                    type="button"
                    className="meeting-row"
                    onClick={() => navigate({ page: "meeting", id: meeting.id })}
                  >
                    <span className="meeting-name">
                      <span className="row-title">{meeting.title}</span>
                      <span className="meta">
                        <span className="ellipsis">{meeting.organizer ?? "No organizer"}</span>
                      </span>
                    </span>
                    <span className="meeting-when">
                      {formatDate(toLocalTimes(meeting).date)}
                      {time && <small>{time}</small>}
                    </span>
                    <span className="meeting-state">{meeting.transcript ? "Transcript saved" : "No transcript"}</span>
                    <span className="meeting-state">{plural(open, "open task")}</span>
                    <Icon name="chevron" size={17} />
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </section>
    </>
  );
}
