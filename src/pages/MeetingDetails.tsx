import { useCallback, useEffect, useState } from "react";
import { EmptyState } from "../components/EmptyState";
import { Icon } from "../components/Icon";
import { FormDialog } from "../components/FormDialog";
import { MeetingDialog } from "../components/MeetingDialog";
import { Modal } from "../components/Modal";
import { NotesDialog } from "../components/NotesDialog";
import { NotesView } from "../components/NotesView";
import { RecordDialog } from "../components/RecordDialog";
import { RecordingsCard } from "../components/RecordingsCard";
import { Segmented } from "../components/Segmented";
import { TaskDialog } from "../components/TaskDialog";
import { TaskItem } from "../components/TaskItem";
import { TranscriptDialog } from "../components/TranscriptDialog";
import { useAppData } from "../hooks/useAppData";
import { useRecording } from "../hooks/useRecording";
import { useSpeech } from "../hooks/useSpeech";
import { api } from "../services/api";
import { formatDate, formatTimeRange, plural, toIsoDate, toLocalTimes } from "../services/format";
import type { Navigate } from "../services/route";
import type { Meeting, MeetingNotes } from "../services/types";

type Dialog = "notes" | "suggestion" | "transcript" | "task" | "edit" | "delete" | "discard" | "record" | null;

export function MeetingDetails({ id, navigate }: { id: number; navigate: Navigate }) {
  const { meetings, todos, reload, notify } = useAppData();
  const { recording } = useRecording();
  const speech = useSpeech();
  const transcribing = Boolean(speech.status?.job && speech.status.job.meeting_id !== null);
  const [notes, setNotes] = useState<MeetingNotes | null>(null);
  const [notesState, setNotesState] = useState<"loading" | "ready" | "failed">("loading");
  const [view, setView] = useState<"notes" | "transcript">("notes");
  const [showOriginal, setShowOriginal] = useState(false);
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

  async function resolveSuggestion(accept: boolean) {
    try {
      await api.resolveSuggestedNotes(id, accept);
      await loadNotes();
      notify(accept ? "Notes replaced with the AI version" : "Kept your notes");
    } catch (e) {
      notify(`Could not update the notes. ${e}`, "error");
    }
    setDialog(null);
  }

  async function discardCorrection() {
    await api.saveTranscriptCorrection(id, null);
    await reload();
    setShowOriginal(false);
    setDialog(null);
    notify("Correction discarded");
  }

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
    formatDate(toLocalTimes(meeting).date),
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
          <ProcessingLine meeting={meeting} />
        </div>
        <div className="header-actions">
          <button type="button" className="button" onClick={() => setDialog("edit")}>
            <Icon name="edit" size={16} /> Edit
          </button>
          <button type="button" className="button" onClick={() => setDialog("delete")}>
            <Icon name="trash" size={16} /> Delete
          </button>
          {!meeting.transcript && (
            <button
              type="button"
              className="button button-primary"
              disabled={recording !== null || transcribing}
              onClick={() => setDialog("record")}
            >
              <Icon name="record" size={16} /> Record
            </button>
          )}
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
                <Icon name="edit" size={15} /> Correct transcript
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
            <EmptyState title="No notes yet" text="Write down the summary, key points and decisions from this meeting.">
              <button type="button" className="button" onClick={() => setDialog("notes")}>
                Write notes
              </button>
            </EmptyState>
          )}
          {view === "notes" && notesState === "ready" && hasNotes && (
            <>
              {notes.suggested && (
                <div className="notice">
                  <p>AI wrote newer notes. Yours were kept.</p>
                  <button type="button" className="button button-small" onClick={() => setDialog("suggestion")}>
                    Review AI notes
                  </button>
                </div>
              )}
              <NotesView notes={notes} />
              {notes.source === "ai" && (
                <p className="provenance">{notes.edited ? "Written by AI, edited by you" : "Written by AI"}</p>
              )}
            </>
          )}

          {view === "transcript" &&
            (meeting.transcript ? (
              <>
                {meeting.transcript_corrected && (
                  <div className="notice">
                    <p>{showOriginal ? "Showing the original transcript." : "Showing your corrected copy."}</p>
                    <button type="button" className="link" onClick={() => setShowOriginal(!showOriginal)}>
                      {showOriginal ? "Show corrected" : "Show original"}
                    </button>
                    <button type="button" className="link" onClick={() => setDialog("discard")}>
                      Discard correction
                    </button>
                  </div>
                )}
                <div className="transcript" tabIndex={0} role="region" aria-label="Transcript">
                  {showOriginal ? meeting.transcript : (meeting.transcript_corrected ?? meeting.transcript)}
                </div>
              </>
            ) : (
              <EmptyState title="No transcript yet" text="Record the meeting and create a transcript from it, or paste one from Teams.">
                <button type="button" className="button" onClick={() => setDialog("transcript")}>
                  Add transcript
                </button>
              </EmptyState>
            ))}
        </section>

        <div className="stack">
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
          <RecordingsCard meetingId={id} />
        </div>
      </div>

      {dialog === "record" && (
        <RecordDialog meeting={meeting} onClose={() => setDialog(null)} onStarted={() => setDialog(null)} />
      )}
      {dialog === "edit" && (
        <MeetingDialog meeting={meeting} onClose={() => setDialog(null)} onSaved={() => setDialog(null)} />
      )}
      {dialog === "delete" && (
        <FormDialog
          title="Delete this meeting?"
          submitLabel="Delete meeting"
          danger
          onClose={() => setDialog(null)}
          onSubmit={async () => {
            await api.deleteMeeting(id);
            navigate({ page: "meetings" });
            await reload();
            notify("Meeting deleted");
          }}
        >
          <p className="confirm-text">
            “{meeting.title}” will be removed permanently, with its transcript, notes, recordings and{" "}
            {plural(tasks.length, "task")}.
          </p>
        </FormDialog>
      )}
      {dialog === "discard" && (
        <FormDialog
          title="Discard your correction?"
          submitLabel="Discard correction"
          danger
          onClose={() => setDialog(null)}
          onSubmit={discardCorrection}
        >
          <p className="confirm-text">Your corrected copy will be removed. The original stays.</p>
        </FormDialog>
      )}
      {dialog === "suggestion" && notes?.suggested && (
        <Modal title="Newer AI notes" onClose={() => setDialog(null)} wide>
          <div className="modal-scroll">
            <NotesView notes={notes.suggested} />
          </div>
          <footer className="modal-footer">
            <button type="button" className="button" onClick={() => resolveSuggestion(false)}>
              Keep my notes
            </button>
            <button type="button" className="button button-primary" onClick={() => resolveSuggestion(true)}>
              Replace my notes
            </button>
          </footer>
        </Modal>
      )}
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
          meeting={meeting}
          onClose={() => setDialog(null)}
          onSaved={async () => {
            await reload();
            setDialog(null);
            setShowOriginal(false);
            notify("Transcript saved");
          }}
        />
      )}
    </>
  );
}

function ProcessingLine({ meeting }: { meeting: Meeting }) {
  switch (meeting.processing_status) {
    case "not_processed":
      return null;
    case "processing":
      return <p>Analysing the transcript…</p>;
    case "failed":
      return <p className="overdue">Analysis failed. {meeting.processing_error}</p>;
    case "completed":
      return (
        <p>
          Analysed
          {meeting.processed_at && ` on ${formatDate(toIsoDate(new Date(meeting.processed_at)))}`}
          {meeting.processed_model && ` with ${meeting.processed_model}`}
        </p>
      );
  }
}
