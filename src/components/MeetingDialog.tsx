import { useState } from "react";
import { useAppData } from "../hooks/useAppData";
import { api } from "../services/api";
import { blankToNull, toIsoDate, toLocalTimes, toStoredTimes } from "../services/format";
import type { Meeting } from "../services/types";
import { FormDialog } from "./FormDialog";

interface Props {
  /** The meeting to edit; omit to create one. */
  meeting?: Meeting;
  onClose: () => void;
  onSaved: (id: number) => void;
}

export function MeetingDialog({ meeting, onClose, onSaved }: Props) {
  const { reload, notify } = useAppData();
  const [times] = useState(() => (meeting ? toLocalTimes(meeting) : null));
  const [title, setTitle] = useState(meeting?.title ?? "");
  const [organizer, setOrganizer] = useState(meeting?.organizer ?? "");
  const [date, setDate] = useState(times ? (times.date ?? "") : toIsoDate(new Date()));
  const [start, setStart] = useState(times?.start ?? "");
  const [end, setEnd] = useState(times?.end ?? "");

  async function submit() {
    if (!title.trim()) throw new Error("Enter a meeting title.");
    const unchanged =
      meeting && date === (times?.date ?? "") && start === (times?.start ?? "") && end === (times?.end ?? "");
    const { starts_at, ends_at, meeting_date, start_time, end_time } = unchanged
      ? meeting // keeps seconds and multi-day ends that the form cannot show
      : toStoredTimes(date, start, end);
    const input = {
      title: title.trim(),
      organizer: blankToNull(organizer),
      starts_at,
      ends_at,
      meeting_date,
      start_time,
      end_time,
    };
    let id: number;
    if (meeting) {
      id = meeting.id;
      await api.updateMeeting(id, input);
    } else {
      id = await api.createMeeting(input);
    }
    await reload();
    notify(meeting ? "Meeting updated" : "Meeting created");
    onSaved(id);
  }

  return (
    <FormDialog
      title={meeting ? "Edit meeting" : "New meeting"}
      submitLabel={meeting ? "Save changes" : "Create meeting"}
      onSubmit={submit}
      onClose={onClose}
    >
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
