import { useState } from "react";
import { useAppData } from "../hooks/useAppData";
import { api } from "../services/api";
import { blankToNull, toIsoDate } from "../services/format";
import { FormDialog } from "./FormDialog";

interface Props {
  onClose: () => void;
  onCreated: (id: number) => void;
}

export function MeetingDialog({ onClose, onCreated }: Props) {
  const { reload, notify } = useAppData();
  const [title, setTitle] = useState("");
  const [organizer, setOrganizer] = useState("");
  const [date, setDate] = useState(() => toIsoDate(new Date()));
  const [start, setStart] = useState("");
  const [end, setEnd] = useState("");

  async function submit() {
    if (!title.trim()) throw new Error("Enter a meeting title.");
    const id = await api.createMeeting({
      title: title.trim(),
      organizer: blankToNull(organizer),
      meeting_date: blankToNull(date),
      start_time: blankToNull(start),
      end_time: blankToNull(end),
    });
    await reload();
    notify("Meeting created");
    onCreated(id);
  }

  return (
    <FormDialog title="New meeting" submitLabel="Create meeting" onSubmit={submit} onClose={onClose}>
      <label className="field">
        <span>Title</span>
        <input value={title} onChange={(e) => setTitle(e.target.value)} required autoFocus />
      </label>
      <label className="field">
        <span>
          Organizer <em>optional</em>
        </span>
        <input value={organizer} onChange={(e) => setOrganizer(e.target.value)} />
      </label>
      <div className="field-row">
        <label className="field">
          <span>Date</span>
          <input type="date" value={date} onChange={(e) => setDate(e.target.value)} />
        </label>
        <label className="field">
          <span>Start</span>
          <input type="time" value={start} onChange={(e) => setStart(e.target.value)} />
        </label>
        <label className="field">
          <span>End</span>
          <input type="time" value={end} onChange={(e) => setEnd(e.target.value)} />
        </label>
      </div>
    </FormDialog>
  );
}
