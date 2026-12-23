import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { api } from "../services/api";
import { byMeetingDate } from "../services/format";
import type { Meeting, Todo, TodoStatus } from "../services/types";

interface AppData {
  meetings: Meeting[];
  todos: Todo[];
  loading: boolean;
  error: string | null;
  reload: () => Promise<void>;
  setTodoStatus: (id: number, status: TodoStatus) => Promise<void>;
  confirmTodo: (id: number) => Promise<void>;
  removeTodo: (id: number) => Promise<void>;
  notify: (message: string, kind?: "success" | "error") => void;
}

const AppDataContext = createContext<AppData | null>(null);

export function AppDataProvider({ children }: { children: ReactNode }) {
  const [meetings, setMeetings] = useState<Meeting[]>([]);
  const [todos, setTodos] = useState<Todo[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [toast, setToast] = useState<{ message: string; kind: "success" | "error" } | null>(null);
  const toastTimer = useRef<number | undefined>(undefined);

  const notify = useCallback((message: string, kind: "success" | "error" = "success") => {
    window.clearTimeout(toastTimer.current);
    setToast({ message, kind });
    toastTimer.current = window.setTimeout(() => setToast(null), kind === "error" ? 6000 : 3000);
  }, []);

  const reload = useCallback(async () => {
    try {
      const [nextMeetings, nextTodos] = await Promise.all([api.getMeetings(), api.getTodos()]);
      setMeetings(nextMeetings.sort(byMeetingDate));
      setTodos(nextTodos);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void reload();
  }, [reload]);

  const setTodoStatus = useCallback(
    async (id: number, status: TodoStatus) => {
      try {
        await api.updateTodoStatus(id, status);
        setTodos((list) => list.map((t) => (t.id === id ? { ...t, status, needs_review: false } : t)));
      } catch (e) {
        notify(`Could not update the task. ${e}`, "error");
      }
    },
    [notify],
  );

  const confirmTodo = useCallback(
    async (id: number) => {
      try {
        await api.confirmTodo(id);
        setTodos((list) => list.map((t) => (t.id === id ? { ...t, needs_review: false } : t)));
      } catch (e) {
        notify(`Could not confirm the task. ${e}`, "error");
      }
    },
    [notify],
  );

  // Rejects on failure so the confirmation dialog can show the reason.
  const removeTodo = useCallback(
    async (id: number) => {
      await api.deleteTodo(id);
      setTodos((list) => list.filter((t) => t.id !== id));
      notify("Task deleted");
    },
    [notify],
  );

  const value = useMemo(
    () => ({
      meetings,
      todos,
      loading,
      error,
      reload,
      setTodoStatus,
      confirmTodo,
      removeTodo,
      notify,
    }),
    [meetings, todos, loading, error, reload, setTodoStatus, confirmTodo, removeTodo, notify],
  );

  return (
    <AppDataContext.Provider value={value}>
      {children}
      <div className="toast-region" role="status">
        {toast && <div className={`toast toast-${toast.kind}`}>{toast.message}</div>}
      </div>
    </AppDataContext.Provider>
  );
}

export function useAppData(): AppData {
  const context = useContext(AppDataContext);
  if (!context) throw new Error("useAppData must be used inside AppDataProvider");
  return context;
}
