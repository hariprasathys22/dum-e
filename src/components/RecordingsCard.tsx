import { useCallback, useEffect, useState } from "react";
import { useAppData } from "../hooks/useAppData";
import { useRecording } from "../hooks/useRecording";
import { useSpeech } from "../hooks/useSpeech";
import { api } from "../services/api";
import { formatDuration, formatGigabytes } from "../services/format";
import type { Recording } from "../services/types";
import { FormDialog } from "./FormDialog";
import { Icon } from "./Icon";

export function RecordingsCard({ meetingId }: { meetingId: number }) {
  const { meetings, notify } = useAppData();
  const { recording, revision } = useRecording();
  const speech = useSpeech();
  const [recordings, setRecordings] = useState<Recording[]>([]);
  const [failed, setFailed] = useState(false);
  const [deleting, setDeleting] = useState<Recording | null>(null);

  const load = useCallback(async () => {
    try {
      setRecordings(await api.getRecordings(meetingId));
      setFailed(false);
    } catch {
      setFailed(true);
    }
  }, [meetingId]);

  useEffect(() => {
    void load();
  }, [load, revision, speech.revision]);

  if (recordings.length === 0 && !failed) return null;

  const { status } = speech;
  const busy = Boolean(status?.job);
  const transcribing = Boolean(status?.job && status.job.meeting_id !== null);
  const canTranscribe =
    recordings.some((r) => r.status !== "recording") && !meetings.find((m) => m.id === meetingId)?.transcript;

  return (
    <section className="card">
      <header className="card-header">
        <h2>Recordings</h2>
      </header>
      {failed ? (
        <p className="quiet">Recordings could not be loaded.</p>
      ) : (
        <ul className="rows">
          {recordings.map((r) => (
            <li key={r.id} className="recording-row">
              <div>
                <p>
                  {new Date(r.started_at).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" })}
                </p>
                <p className="meta">
                  <span>
                    {r.status === "recording"
                      ? "Recording now"
                      : r.duration_seconds === null
                        ? "Unknown length"
                        : formatDuration(r.duration_seconds)}
                  </span>
                  <span>{r.has_microphone ? "Me and others" : "Others only"}</span>
                  {r.status === "interrupted" && <span className="overdue">Cut short</span>}
                </p>
              </div>
              {r.status !== "recording" && !transcribing && (
                <button
                  type="button"
                  className="icon-button"
                  aria-label="Delete recording"
                  title="Delete recording"
                  onClick={() => setDeleting(r)}
                >
                  <Icon name="trash" size={17} />
                </button>
              )}
            </li>
          ))}
        </ul>
      )}
      {canTranscribe && status?.ready && (
        <div className="card-action">
          <button
            type="button"
            className="button button-primary"
            disabled={busy || recording !== null}
            onClick={() => speech.transcribe(meetingId)}
          >
            {transcribing ? "Transcribing…" : "Create transcript"}
          </button>
          <p className="hint">
            The audio is deleted once the transcript is saved. Record everything first: a meeting has one transcript.
          </p>
        </div>
      )}
      {canTranscribe && status && !status.ready && (
        <div className="card-action">
          <button type="button" className="button button-primary" disabled={busy} onClick={speech.setUp}>
            {busy ? "Setting up…" : "Set up transcription"}
          </button>
          <p className="hint">
            Downloads {formatGigabytes(status.download_bytes)} once. After that, audio is turned into text on this
            computer, without the internet.
            {!status.has_gpu && " Without an NVIDIA graphics card this will be slow."}
          </p>
        </div>
      )}
      {deleting && (
        <FormDialog
          title="Delete this recording?"
          submitLabel="Delete recording"
          danger
          onClose={() => setDeleting(null)}
          onSubmit={async () => {
            await api.deleteRecording(deleting.id);
            setDeleting(null);
            await load();
            notify("Recording deleted");
          }}
        >
          <p className="confirm-text">The audio will be removed permanently. The meeting stays.</p>
        </FormDialog>
      )}
    </section>
  );
}
