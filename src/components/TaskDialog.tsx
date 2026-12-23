import { useState } from "react";
import { useAppData } from "../hooks/useAppData";
import { api } from "../services/api";
import { blankToNull, formatDate, toLocalTimes } from "../services/format";
import type { Todo } from "../services/types";
import { FormDialog } from "./FormDialog";

interface Props {
  /** The task to edit; omit to create one. */
  todo?: Todo;
  /** When set, the task belongs to this meeting and the picker is hidden. */
  meetingId?: number;
  onClose: () => void;
}

export function TaskDialog({ todo, meetingId, onClose }: Props) {
  const { meetings, reload, notify } = useAppData();
  const [meeting, setMeeting] = useState(meetingId ?? meetings[0]?.id);
  const [task, setTask] = useState(todo?.task ?? "");
  const [owner, setOwner] = useState(todo?.assigned_to ?? "");
  const [deadline, setDeadline] = useState(todo?.deadline ?? "");

  async function submit() {
    if (!task.trim()) throw new Error("Describe the task.");
    const input = {
      task: task.trim(),
      assigned_to: blankToNull(owner),
      deadline: blankToNull(deadline),
      deadline_text: todo?.deadline_text ?? null,
    };
    if (todo) {
      await api.updateTodo({ id: todo.id, ...input });
    } else {
      if (meeting === undefined) throw new Error("Choose a meeting.");
      await api.createTodo({ meeting_id: meeting, ...input });
    }
    await reload();
    notify(todo ? "Task updated" : "Task added");
    onClose();
  }

  return (
    <FormDialog
      title={todo ? "Edit task" : "New task"}
      submitLabel={todo ? "Save changes" : "Add task"}
      onSubmit={submit}
      onClose={onClose}
    >
      <label className="field">
        <span>Task</span>
        <textarea rows={3} value={task} onChange={(e) => setTask(e.target.value)} required autoFocus />
      </label>
      {!todo && meetingId === undefined && (
        <label className="field">
          <span>Meeting</span>
          <select value={meeting} onChange={(e) => setMeeting(Number(e.target.value))}>
            {meetings.map((m) => (
              <option key={m.id} value={m.id}>
                {m.title} ({formatDate(toLocalTimes(m).date)})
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
      {todo?.deadline_text && <p className="hint">Deadline as mentioned: “{todo.deadline_text}”</p>}
    </FormDialog>
  );
}
