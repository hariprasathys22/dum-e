import { useCallback, useEffect, useState } from "react";
import { EmptyState } from "../components/EmptyState";
import { Icon } from "../components/Icon";
import { NotesDialog } from "../components/NotesDialog";
import { Segmented } from "../components/Segmented";
import { TaskDialog } from "../components/TaskDialog";
import { TaskItem } from "../components/TaskItem";
import { TranscriptDialog } from "../components/TranscriptDialog";
import { useAppData } from "../hooks/useAppData";
import { api } from "../services/api";
import { formatDate, formatTimeRange } from "../services/format";
import type { Navigate } from "../services/route";
import type { MeetingNotes } from "../services/types";

type Dialog = "notes" | "transcript" | "task" | null;

export function MeetingDetails({ id, navigate }: { id: number; navigate: Navigate }) {
  const { meetings, todos, reload, notify } = useAppData();
  const [notes, setNotes] = useState<MeetingNotes | null>(null);
  const [notesState, setNotesState] = useState<"loading" | "ready" | "failed">("loading");
  const [view, setView] = useState<"notes" | "transcript">("notes");
  const [dialog, setDialog] = useState<Dialog>(null);
  const meeting = meetings.find((m) => m.id === id);

  const loadNotes = useCallback(async () => {
    try {
      setNotes(await api.getNotes(id));
      setNotesState("ready");
    } catch {
      setNotesState("failed");
    }
  }, [id]);

  useEffect(() => {
    void loadNotes();
  }, [loadNotes]);

  const back = (
    <button type="button" className="link back" onClick={() => navigate({ page: "meetings" })}>
      <Icon name="back" size={16} /> Meetings
    </button>
  );

  if (!meeting) {
    return (
      <>
        {back}
        <EmptyState title="Meeting not found" text="It may no longer be in the database." />
      </>
    );
  }

  const tasks = todos.filter((t) => t.meeting_id === id);
  const hasNotes = notes && (notes.summary || notes.key_points.length || notes.decisions.length);
  const details = [
    formatDate(meeting.meeting_date),
    formatTimeRange(meeting),
    meeting.organizer && `Organized by ${meeting.organizer}`,
  ].filter(Boolean);

  return (
    <>
      {back}
      <header className="page-header">
        <div>
          <h1>{meeting.title}</h1>
          <p className="meta">
            {details.map((detail) => (
              <span key={detail}>{detail}</span>
            ))}
          </p>
        </div>
      </header>

      <div className="split">
        <section className="card">
          <header className="card-header">
            <Segmented
              label="Meeting content"
              value={view}
              onChange={setView}
              options={[
                { value: "notes", label: "Notes" },
                { value: "transcript", label: "Transcript" },
              ]}
            />
            {view === "notes" && hasNotes && (
              <button type="button" className="button button-small" onClick={() => setDialog("notes")}>
                <Icon name="edit" size={15} /> Edit notes
              </button>
            )}
            {view === "transcript" && meeting.transcript && (
              <button type="button" className="button button-small" onClick={() => setDialog("transcript")}>
                <Icon name="edit" size={15} /> Edit transcript
              </button>
            )}
          </header>

          {view === "notes" && notesState === "loading" && <p className="quiet">Loading notes…</p>}
          {view === "notes" && notesState === "failed" && (
            <EmptyState title="Notes could not be loaded" text="The saved notes were not changed.">
              <button type="button" className="button" onClick={loadNotes}>
                Try again
              </button>
            </EmptyState>
          )}
          {view === "notes" && notesState === "ready" && !hasNotes && (
            <EmptyState title="No notes yet" text="Record the summary, key points and decisions from this meeting.">
              <button type="button" className="button" onClick={() => setDialog("notes")}>
                Write notes
              </button>
            </EmptyState>
          )}
          {view === "notes" && notesState === "ready" && hasNotes && (
            <div className="notes">
              <h3>Summary</h3>
              <p className={notes.summary ? "summary" : "none"}>{notes.summary ?? "No summary recorded."}</p>
              <h3>Key points</h3>
              <NoteList items={notes.key_points} none="No key points recorded." />
              <h3>Decisions</h3>
              <NoteList items={notes.decisions} none="No decisions recorded." decisions />
            </div>
          )}

          {view === "transcript" &&
            (meeting.transcript ? (
              <div className="transcript" tabIndex={0} role="region" aria-label="Transcript">
                {meeting.transcript}
              </div>
            ) : (
              <EmptyState title="No transcript yet" text="Paste the transcript from Teams to keep it with this meeting.">
                <button type="button" className="button" onClick={() => setDialog("transcript")}>
                  Add transcript
                </button>
              </EmptyState>
            ))}
        </section>

        <section className="card compact-tasks">
          <header className="card-header">
            <h2>Action items</h2>
            <button type="button" className="button button-small" onClick={() => setDialog("task")}>
              <Icon name="plus" size={15} /> Add task
            </button>
          </header>
          {tasks.length === 0 ? (
            <p className="quiet">No tasks from this meeting.</p>
          ) : (
            <ul className="rows">
              {tasks.map((todo) => (
                <TaskItem key={todo.id} todo={todo} />
              ))}
            </ul>
          )}
        </section>
      </div>

      {dialog === "task" && <TaskDialog meetingId={id} onClose={() => setDialog(null)} />}
      {dialog === "notes" && (
        <NotesDialog
          meetingId={id}
          notes={notes}
          onClose={() => setDialog(null)}
          onSaved={async () => {
            await loadNotes();
            setDialog(null);
            notify("Notes saved");
          }}
        />
      )}
      {dialog === "transcript" && (
        <TranscriptDialog
          meetingId={id}
          transcript={meeting.transcript}
          onClose={() => setDialog(null)}
          onSaved={async () => {
            await reload();
            setDialog(null);
            notify("Transcript saved");
          }}
        />
      )}
    </>
  );
}

function NoteList({ items, none, decisions }: { items: string[]; none: string; decisions?: boolean }) {
  if (items.length === 0) return <p className="none">{none}</p>;
  return (
    <ul className={decisions ? "note-list decisions" : "note-list"}>
      {items.map((item, index) => (
        <li key={index}>
          {decisions && <Icon name="check" size={16} />}
          {item}
        </li>
      ))}
    </ul>
  );
}
