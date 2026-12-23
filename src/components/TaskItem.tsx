import { useState } from "react";
import { useAppData } from "../hooks/useAppData";
import { describeDeadline } from "../services/format";
import type { Todo, TodoStatus } from "../services/types";
import { FormDialog } from "./FormDialog";
import { Icon } from "./Icon";
import { TaskDialog } from "./TaskDialog";

export const STATUS_LABELS: Record<TodoStatus, string> = {
  pending: "Pending",
  in_progress: "In progress",
  completed: "Completed",
};

interface Props {
  todo: Todo;
  /** Shown as a link to the related meeting; omit on the meeting's own page. */
  meetingTitle?: string;
  onOpenMeeting?: () => void;
}

export function TaskItem({ todo, meetingTitle, onOpenMeeting }: Props) {
  const { setTodoStatus, confirmTodo, removeTodo } = useAppData();
  const [dialog, setDialog] = useState<"edit" | "delete" | null>(null);
  const deadline = describeDeadline(todo);
  const done = todo.status === "completed";

  return (
    <li className={done ? "task task-done" : "task"}>
      <button
        type="button"
        role="checkbox"
        aria-checked={done}
        aria-label={`Completed: ${todo.task}`}
        className="task-check"
        onClick={() => setTodoStatus(todo.id, done ? "pending" : "completed")}
      >
        {done && <Icon name="check" size={14} />}
      </button>

      <div className="task-main">
        <p className="task-text">{todo.task}</p>
        <div className="meta">
          {meetingTitle && (
            <button type="button" className="link" title={meetingTitle} onClick={onOpenMeeting}>
              {meetingTitle}
            </button>
          )}
          <span>{todo.assigned_to ?? "No owner"}</span>
          {deadline && (
            <span className={deadline.overdue ? "overdue" : undefined}>{deadline.label}</span>
          )}
          {todo.source === "ai" && <span>Found by AI</span>}
        </div>
        {todo.needs_review && (
          <div className="review">
            {todo.source_quote && <q>{todo.source_quote}</q>}
            <p>
              <strong>Needs review</strong>
              <button type="button" className="link" onClick={() => confirmTodo(todo.id)}>
                Looks right
              </button>
            </p>
          </div>
        )}
      </div>

      <div className="task-actions">
        <select
          className={`status status-${todo.status}`}
          aria-label={`Status of ${todo.task}`}
          value={todo.status}
          onChange={(e) => setTodoStatus(todo.id, e.target.value as TodoStatus)}
        >
          {Object.entries(STATUS_LABELS).map(([value, label]) => (
            <option key={value} value={value}>
              {label}
            </option>
          ))}
        </select>
        <span className="task-buttons">
          <button
            type="button"
            className="icon-button"
            aria-label={`Edit ${todo.task}`}
            title="Edit task"
            onClick={() => setDialog("edit")}
          >
            <Icon name="edit" size={17} />
          </button>
          <button
            type="button"
            className="icon-button"
            aria-label={`Delete ${todo.task}`}
            title="Delete task"
            onClick={() => setDialog("delete")}
          >
            <Icon name="trash" size={17} />
          </button>
        </span>
      </div>

      {dialog === "edit" && <TaskDialog todo={todo} onClose={() => setDialog(null)} />}
      {dialog === "delete" && (
        <FormDialog
          title="Delete this task?"
          submitLabel="Delete task"
          danger
          onSubmit={() => removeTodo(todo.id)}
          onClose={() => setDialog(null)}
        >
          <p className="confirm-text">“{todo.task}” will be removed permanently.</p>
        </FormDialog>
      )}
    </li>
  );
}
