export type TodoStatus = "pending" | "in_progress" | "completed";
export type Source = "manual" | "ai";

/** Local date and times. Used only when the UTC start is unknown. */
interface LocalTimes {
  meeting_date: string | null;
  start_time: string | null;
  end_time: string | null;
}

export interface MeetingTimes extends LocalTimes {
  /** UTC, as YYYY-MM-DDTHH:MM:SSZ. */
  starts_at: string | null;
  ends_at: string | null;
}

export interface MeetingInput extends MeetingTimes {
  title: string;
  organizer: string | null;
}

export interface Meeting extends MeetingInput {
  id: number;
  /** The original, never changed after it is saved. */
  transcript: string | null;
  transcript_corrected: string | null;
  processing_status: "not_processed" | "processing" | "completed" | "failed";
  processing_error: string | null;
  processed_model: string | null;
  processed_at: string | null;
  teams_meeting_id: string | null;
  teams_transcript_id: string | null;
  created_at: string | null;
}

export interface NotesContent {
  summary: string | null;
  key_points: string[];
  decisions: string[];
}

export interface MeetingNotes extends NotesContent {
  id: number;
  meeting_id: number;
  source: Source;
  edited: boolean;
  /** Newer AI notes held back because the user has edited the current ones. */
  suggested: NotesContent | null;
  created_at: string | null;
}

export interface SaveMeetingNotes extends NotesContent {
  meeting_id: number;
}

export interface TodoInput {
  task: string;
  assigned_to: string | null;
  /** YYYY-MM-DD, only when the date is clear. */
  deadline: string | null;
  /** The original wording, such as "next Friday". */
  deadline_text: string | null;
}

export interface Todo extends TodoInput {
  id: number;
  meeting_id: number;
  status: TodoStatus;
  source: Source;
  needs_review: boolean;
  source_quote: string | null;
  created_at: string | null;
}

export interface Recording {
  id: number;
  meeting_id: number;
  has_microphone: boolean;
  started_at: string;
  duration_seconds: number | null;
  status: "recording" | "recorded" | "interrupted";
}

export interface RecordingStatus {
  recording_id: number;
  meeting_id: number;
  elapsed_seconds: number;
  /** Peaks from 0 to 1. */
  system_level: number;
  microphone_level: number | null;
  problem: string | null;
}

export interface SpeechStatus {
  /** The speech program and its models are installed. */
  ready: boolean;
  download_bytes: number;
  has_gpu: boolean;
  /** meeting_id is null while the speech program is being downloaded. */
  job: { meeting_id: number | null; done: number; total: number } | null;
  outcome: { serial: number; meeting_id: number | null; error: string | null } | null;
}
