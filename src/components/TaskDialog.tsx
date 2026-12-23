import { useState } from "react";
import { useAppData } from "../hooks/useAppData";
import { api } from "../services/api";
import { blankToNull, formatDate } from "../services/format";
import { FormDialog } from "./FormDialog";

interface Props {
  /** When set, the task belongs to this meeting and the picker is hidden. */
  meetingId?: number;
  onClose: () => void;
}

export function TaskDialog({ meetingId, onClose }: Props) {
  const { meetings, reload, notify } = useAppData();
  const [meeting, setMeeting] = useState(meetingId ?? meetings[0]?.id);
  const [task, setTask] = useState("");
  const [owner, setOwner] = useState("");
  const [deadline, setDeadline] = useState("");

  async function submit() {
    if (!task.trim()) throw new Error("Describe the task.");
    if (meeting === undefined) throw new Error("Choose a meeting.");
    await api.createTodo({
      meeting_id: meeting,
      task: task.trim(),
      assigned_to: blankToNull(owner),
      deadline: blankToNull(deadline),
    });
    await reload();
    notify("Task added");
    onClose();
  }

  return (
    <FormDialog title="New task" submitLabel="Add task" onSubmit={submit} onClose={onClose}>
      <label className="field">
        <span>Task</span>
        <textarea rows={3} value={task} onChange={(e) => setTask(e.target.value)} required autoFocus />
      </label>
      {meetingId === undefined && (
        <label className="field">
          <span>Meeting</span>
          <select value={meeting} onChange={(e) => setMeeting(Number(e.target.value))}>
            {meetings.map((m) => (
              <option key={m.id} value={m.id}>
                {m.title} ({formatDate(m.meeting_date)})
              </option>
            ))}
          </select>
        </label>
      )}
      <div className="field-row field-row-2">
        <label className="field">
          <span>
            Owner <em>optional</em>
          </span>
          <input value={owner} onChange={(e) => setOwner(e.target.value)} />
        </label>
        <label className="field">
          <span>
            Deadline <em>optional</em>
          </span>
          <input type="date" value={deadline} onChange={(e) => setDeadline(e.target.value)} />
        </label>
      </div>
    </FormDialog>
  );
}
