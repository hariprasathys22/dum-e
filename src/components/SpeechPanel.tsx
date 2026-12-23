import { useAppData } from "../hooks/useAppData";
import { useSpeech } from "../hooks/useSpeech";
import { formatGigabytes } from "../services/format";
import type { Navigate } from "../services/route";

/** Shows the running download or transcription on every page. */
export function SpeechPanel({ navigate }: { navigate: Navigate }) {
  const { meetings } = useAppData();
  const { status, cancel } = useSpeech();
  const job = status?.job;
  if (!job) return null;

  const meetingId = job.meeting_id;
  const title = meetings.find((m) => m.id === meetingId)?.title;
  const finishing = job.total > 0 && job.done >= job.total;
  const detail =
    meetingId === null
      ? `${formatGigabytes(job.done)} of ${formatGigabytes(job.total)}`
      : job.total === 0
        ? "Finding speech…"
        : finishing
          ? "Finishing…"
          : `Part ${job.done + 1} of ${job.total}`;

  return (
    <section className="recording" aria-label={meetingId === null ? "Setting up" : "Transcribing"}>
      <p className="recording-time">{meetingId === null ? "Setting up transcription" : "Transcribing"}</p>
      {meetingId !== null && title && (
        <button
          type="button"
          className="link ellipsis"
          title={title}
          onClick={() => navigate({ page: "meeting", id: meetingId })}
        >
          {title}
        </button>
      )}
      <progress max={job.total || 1} value={job.total ? job.done : undefined} aria-label="Progress" />
      <p className="hint">{detail}</p>
      <button type="button" className="button button-small" onClick={cancel}>
        Cancel
      </button>
    </section>
  );
}
