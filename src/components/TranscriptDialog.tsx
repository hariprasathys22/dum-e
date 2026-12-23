import { useState } from "react";
import { api } from "../services/api";
import type { Meeting } from "../services/types";
import { FormDialog } from "./FormDialog";

interface Props {
  meeting: Meeting;
  onClose: () => void;
  onSaved: () => Promise<void>;
}

/** Adds the original transcript, or a corrected copy once an original exists. */
export function TranscriptDialog({ meeting, onClose, onSaved }: Props) {
  const [text, setText] = useState(meeting.transcript_corrected ?? meeting.transcript ?? "");
  const correcting = meeting.transcript !== null;

  async function submit() {
    if (!text.trim()) throw new Error("Paste the transcript text.");
    if (correcting) await api.saveTranscriptCorrection(meeting.id, text);
    else await api.saveTranscript(meeting.id, text);
    await onSaved();
  }

  return (
    <FormDialog
      title={correcting ? "Correct transcript" : "Add transcript"}
      submitLabel={correcting ? "Save correction" : "Save transcript"}
      onSubmit={submit}
      onClose={onClose}
      wide
    >
      <label className="field">
        <span>Transcript text</span>
        <textarea rows={15} value={text} onChange={(e) => setText(e.target.value)} required autoFocus />
      </label>
      <p className="hint">
        {correcting
          ? "This saves a corrected copy. The original stays unchanged."
          : "This is kept as the original. You can add corrections later."}
      </p>
    </FormDialog>
  );
}
