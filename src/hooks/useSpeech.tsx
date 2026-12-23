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
import type { SpeechStatus } from "../services/types";
import { useAppData } from "./useAppData";

interface SpeechState {
  status: SpeechStatus | null;
  /** Goes up whenever a job ends, so lists know to reload. */
  revision: number;
  setUp: () => Promise<void>;
  transcribe: (meetingId: number) => Promise<void>;
  cancel: () => Promise<void>;
}

const SpeechContext = createContext<SpeechState | null>(null);

export function SpeechProvider({ children }: { children: ReactNode }) {
  const { notify, reload } = useAppData();
  const [status, setStatus] = useState<SpeechStatus | null>(null);
  const seen = useRef<number | null>(null);
  const running = Boolean(status?.job);
  const revision = status?.outcome?.serial ?? 0;

  const refresh = useCallback(async () => {
    const next = await api.getSpeechStatus();
    const serial = next.outcome?.serial ?? 0;
    const finished = seen.current !== null && serial > seen.current;
    seen.current = serial; // the first answer may describe an old job, so it is not announced
    if (finished && next.outcome) {
      const { error, meeting_id } = next.outcome;
      await reload(); // before the new status, so the page switches in one step
      if (error === "Cancelled") notify("Cancelled");
      else if (error) notify(error, "error");
      else notify(meeting_id === null ? "Transcription is ready to use" : "Transcript saved");
    }
    setStatus(next);
  }, [notify, reload]);

  useEffect(() => {
    refresh().catch(() => undefined);
    if (!running) return;
    const timer = window.setInterval(() => refresh().catch(() => undefined), 1000);
    return () => window.clearInterval(timer);
  }, [running, refresh]);

  const act = useCallback(
    async (action: () => Promise<void>) => {
      try {
        await action();
        await refresh();
      } catch (e) {
        notify(String(e), "error");
      }
    },
    [notify, refresh],
  );

  const value = useMemo(
    () => ({
      status,
      revision,
      setUp: () => act(api.setUpSpeech),
      transcribe: (meetingId: number) => act(() => api.transcribeMeeting(meetingId)),
      cancel: () => act(api.cancelSpeechJob),
    }),
    [status, revision, act],
  );
  return <SpeechContext.Provider value={value}>{children}</SpeechContext.Provider>;
}

export function useSpeech(): SpeechState {
  const context = useContext(SpeechContext);
  if (!context) throw new Error("useSpeech must be used inside SpeechProvider");
  return context;
}
