import { useState } from "react";
import { api } from "../services/api";
import { blankToNull } from "../services/format";
import type { MeetingNotes } from "../services/types";
import { FormDialog } from "./FormDialog";

interface Props {
  meetingId: number;
  notes: MeetingNotes | null;
  onClose: () => void;
  onSaved: () => Promise<void>;
}

const toLines = (text: string) =>
  text
    .split("\n")
    .map((line) => line.trim())
    .filter(Boolean);

export function NotesDialog({ meetingId, notes, onClose, onSaved }: Props) {
  const [summary, setSummary] = useState(notes?.summary ?? "");
  const [keyPoints, setKeyPoints] = useState(notes?.key_points.join("\n") ?? "");
  const [decisions, setDecisions] = useState(notes?.decisions.join("\n") ?? "");

  async function submit() {
    await api.saveNotes({
      meeting_id: meetingId,
      summary: blankToNull(summary),
      key_points: toLines(keyPoints),
      decisions: toLines(decisions),
    });
    await onSaved();
  }

  return (
    <FormDialog title="Meeting notes" submitLabel="Save notes" onSubmit={submit} onClose={onClose} wide>
      <label className="field">
        <span>Summary</span>
        <textarea rows={4} value={summary} onChange={(e) => setSummary(e.target.value)} autoFocus />
      </label>
      <label className="field">
        <span>
          Key points <em>one per line</em>
        </span>
        <textarea rows={5} value={keyPoints} onChange={(e) => setKeyPoints(e.target.value)} />
      </label>
      <label className="field">
        <span>
          Decisions <em>one per line</em>
        </span>
        <textarea rows={4} value={decisions} onChange={(e) => setDecisions(e.target.value)} />
      </label>
    </FormDialog>
  );
}
