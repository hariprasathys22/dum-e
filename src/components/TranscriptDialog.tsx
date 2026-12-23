import { useState } from "react";
import { api } from "../services/api";
import { FormDialog } from "./FormDialog";

interface Props {
  meetingId: number;
  transcript: string | null;
  onClose: () => void;
  onSaved: () => Promise<void>;
}

export function TranscriptDialog({ meetingId, transcript, onClose, onSaved }: Props) {
  const [text, setText] = useState(transcript ?? "");

  async function submit() {
    if (!text.trim()) throw new Error("Paste the transcript text.");
    await api.saveTranscript(meetingId, text);
    await onSaved();
  }

  return (
    <FormDialog
      title={transcript ? "Edit transcript" : "Add transcript"}
      submitLabel="Save transcript"
      onSubmit={submit}
      onClose={onClose}
      wide
    >
      <label className="field">
        <span>Transcript text</span>
        <textarea rows={16} value={text} onChange={(e) => setText(e.target.value)} required autoFocus />
      </label>
    </FormDialog>
  );
}
