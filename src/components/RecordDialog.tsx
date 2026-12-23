import { useState } from "react";
import { useAppData } from "../hooks/useAppData";
import { useRecording } from "../hooks/useRecording";
import { api } from "../services/api";
import type { Meeting } from "../services/types";
import { FormDialog } from "./FormDialog";

interface Props {
  /** The meeting to record; omit to create one that starts now. */
  meeting?: Meeting;
  onClose: () => void;
  onStarted: (meetingId: number) => void;
}

function defaultTitle(): string {
  const now = new Date();
  const day = now.toLocaleDateString(undefined, { day: "numeric", month: "short" });
  const time = now.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
  return `Meeting, ${day} ${time}`;
}

export function RecordDialog({ meeting, onClose, onStarted }: Props) {
  const { reload } = useAppData();
  const { start } = useRecording();
  const [title, setTitle] = useState(defaultTitle);
  const [microphone, setMicrophone] = useState(true);

  async function submit() {
    if (meeting) {
      await start(meeting.id, microphone);
      onStarted(meeting.id);
      return;
    }
    if (!title.trim()) throw new Error("Enter a meeting title.");
    const id = await api.createMeeting({
      title: title.trim(),
      organizer: null,
      starts_at: new Date().toISOString(),
      ends_at: null,
      meeting_date: null,
      start_time: null,
      end_time: null,
    });
    try {
      await start(id, microphone);
    } catch (e) {
      await api.deleteMeeting(id); // do not leave an empty meeting behind
      throw e;
    }
    await reload();
    onStarted(id);
  }

  return (
    <FormDialog
      title={meeting ? "Record this meeting" : "Record a meeting"}
      submitLabel="Start recording"
      onSubmit={submit}
      onClose={onClose}
    >
      {!meeting && (
        <label className="field">
          <span>Title</span>
          <input value={title} onChange={(e) => setTitle(e.target.value)} required autoFocus />
        </label>
      )}
      <label className="check">
        <input type="checkbox" checked={microphone} onChange={(e) => setMicrophone(e.target.checked)} />
        <span>
          Include my microphone
          <small>Headphones keep other people’s voices out of it.</small>
        </span>
      </label>
      <p className="hint">
        Everything this computer plays is recorded, including notification sounds. Tell the other people in the
        meeting before you start.
      </p>
    </FormDialog>
  );
}
