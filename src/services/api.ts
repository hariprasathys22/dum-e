import { invoke } from "@tauri-apps/api/core";
import type {
  CreateMeeting,
  CreateTodo,
  Meeting,
  MeetingNotes,
  SaveMeetingNotes,
  Todo,
  TodoStatus,
} from "./types";

// Tauri maps camelCase argument names to snake_case Rust parameters.
// Fields inside the payload structs stay snake_case, as serde expects.
export const api = {
  getMeetings: () => invoke<Meeting[]>("get_meetings"),
  createMeeting: (meeting: CreateMeeting) => invoke<number>("create_meeting", { meeting }),
  saveTranscript: (meetingId: number, transcript: string) =>
    invoke<void>("save_transcript", { meetingId, transcript }),

  getNotes: (meetingId: number) =>
    invoke<MeetingNotes | null>("get_meeting_notes", { meetingId }),
  saveNotes: (notes: SaveMeetingNotes) => invoke<void>("save_meeting_notes", { notes }),

  getTodos: () => invoke<Todo[]>("get_all_todos"),
  createTodo: (todo: CreateTodo) => invoke<number>("create_todo", { todo }),
  updateTodoStatus: (id: number, status: TodoStatus) =>
    invoke<void>("update_todo_status", { id, status }),
  deleteTodo: (id: number) => invoke<void>("delete_todo", { id }),
};
