import { useState } from "react";
import { useAppData } from "../hooks/useAppData";
import { useRecording } from "../hooks/useRecording";
import { formatDuration } from "../services/format";
import type { Navigate } from "../services/route";

/** Stays visible on every page while recording. */
export function RecordingPanel({ navigate }: { navigate: Navigate }) {
  const { meetings } = useAppData();
  const { recording, stop } = useRecording();
  const [stopping, setStopping] = useState(false);
  if (!recording) return null;

  const title = meetings.find((m) => m.id === recording.meeting_id)?.title ?? "Meeting";
  return (
    <section className="recording" aria-label="Recording">
      <p className="recording-time">
        <i /> Recording <span>{formatDuration(recording.elapsed_seconds)}</span>
      </p>
      <button
        type="button"
        className="link ellipsis"
        title={title}
        onClick={() => navigate({ page: "meeting", id: recording.meeting_id })}
      >
        {title}
      </button>
      <Level label="Others" value={recording.system_level} />
      {recording.microphone_level !== null && <Level label="Me" value={recording.microphone_level} />}
      {recording.problem && (
        <p className="recording-problem" role="alert">
          {recording.problem}
        </p>
      )}
      <button
        type="button"
        className="button button-small button-danger"
        disabled={stopping}
        onClick={async () => {
          setStopping(true);
          await stop();
          setStopping(false);
        }}
      >
        Stop recording
      </button>
    </section>
  );
}

function Level({ label, value }: { label: string; value: number }) {
  // Speech peaks are small numbers; the square root makes them visible.
  return (
    <div className="level" aria-hidden="true">
      <span>{label}</span>
      <div>
        <i style={{ transform: `scaleX(${Math.min(1, Math.sqrt(value))})` }} />
      </div>
    </div>
  );
}
