export type TodoStatus = "pending" | "in_progress" | "completed";

export interface Meeting {
  id: number;
  title: string;
  organizer: string | null;
  meeting_date: string | null;
  start_time: string | null;
  end_time: string | null;
  transcript: string | null;
  created_at: string | null;
}

export type CreateMeeting = Pick<
  Meeting,
  "title" | "organizer" | "meeting_date" | "start_time" | "end_time"
>;

export interface MeetingNotes {
  id: number;
  meeting_id: number;
  summary: string | null;
  key_points: string[];
  decisions: string[];
  created_at: string | null;
}

export type SaveMeetingNotes = Pick<
  MeetingNotes,
  "meeting_id" | "summary" | "key_points" | "decisions"
>;

export interface Todo {
  id: number;
  meeting_id: number;
  task: string;
  assigned_to: string | null;
  deadline: string | null;
  status: TodoStatus;
  created_at: string | null;
}

export type CreateTodo = Pick<Todo, "meeting_id" | "task" | "assigned_to" | "deadline">;
