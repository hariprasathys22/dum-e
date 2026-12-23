import { invoke } from "@tauri-apps/api/core";
import type {
  Meeting,
  MeetingInput,
  MeetingNotes,
  Recording,
  RecordingStatus,
  SaveMeetingNotes,
  SpeechStatus,
  Todo,
  TodoInput,
  TodoStatus,
} from "./types";

// Tauri maps camelCase argument names to snake_case Rust parameters.
// Fields inside the payload structs stay snake_case, as serde expects.
export const api = {
  getMeetings: () => invoke<Meeting[]>("get_meetings"),
  createMeeting: (meeting: MeetingInput) => invoke<number>("create_meeting", { meeting }),
  updateMeeting: (id: number, meeting: MeetingInput) =>
    invoke<void>("update_meeting", { id, meeting }),
  deleteMeeting: (id: number) => invoke<void>("delete_meeting", { id }),
  saveTranscript: (meetingId: number, transcript: string) =>
    invoke<void>("save_transcript", { meetingId, transcript }),
  /** Pass null to remove the correction. The original is never changed. */
  saveTranscriptCorrection: (meetingId: number, corrected: string | null) =>
    invoke<void>("save_transcript_correction", { meetingId, corrected }),

  getNotes: (meetingId: number) =>
    invoke<MeetingNotes | null>("get_meeting_notes", { meetingId }),
  saveNotes: (notes: SaveMeetingNotes) => invoke<void>("save_meeting_notes", { notes }),
  resolveSuggestedNotes: (meetingId: number, accept: boolean) =>
    invoke<void>("resolve_suggested_notes", { meetingId, accept }),

  startRecording: (meetingId: number, microphone: boolean) =>
    invoke<number>("start_recording", { meetingId, microphone }),
  stopRecording: () => invoke<number | null>("stop_recording"),
  getRecordingStatus: () => invoke<RecordingStatus | null>("get_recording_status"),
  getRecordings: (meetingId: number) => invoke<Recording[]>("get_recordings", { meetingId }),
  deleteRecording: (id: number) => invoke<void>("delete_recording", { id }),

  getSpeechStatus: () => invoke<SpeechStatus>("get_speech_status"),
  setUpSpeech: () => invoke<void>("set_up_speech"),
  transcribeMeeting: (meetingId: number) => invoke<void>("transcribe_meeting", { meetingId }),
  cancelSpeechJob: () => invoke<void>("cancel_speech_job"),

  getTodos: () => invoke<Todo[]>("get_all_todos"),
  createTodo: (todo: TodoInput & { meeting_id: number }) => invoke<number>("create_todo", { todo }),
  updateTodo: (todo: TodoInput & { id: number }) => invoke<void>("update_todo", { todo }),
  updateTodoStatus: (id: number, status: TodoStatus) =>
    invoke<void>("update_todo_status", { id, status }),
  confirmTodo: (id: number) => invoke<void>("confirm_todo", { id }),
  deleteTodo: (id: number) => invoke<void>("delete_todo", { id }),
};
