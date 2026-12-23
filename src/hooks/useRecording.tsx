import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { api } from "../services/api";
import type { RecordingStatus } from "../services/types";
import { useAppData } from "./useAppData";

interface RecordingState {
  /** The running recording, or null. */
  recording: RecordingStatus | null;
  /** Changes whenever a recording starts or ends, so lists know to reload. */
  revision: number;
  start: (meetingId: number, microphone: boolean) => Promise<void>;
  stop: () => Promise<void>;
}

const RecordingContext = createContext<RecordingState | null>(null);

export function RecordingProvider({ children }: { children: ReactNode }) {
  const { notify, reload } = useAppData();
  const [recording, setRecording] = useState<RecordingStatus | null>(null);
  const [revision, setRevision] = useState(0);
  const running = recording !== null;

  const refresh = useCallback(async () => setRecording(await api.getRecordingStatus()), []);

  // The first call picks up a recording that was already running when the page loaded.
  useEffect(() => {
    refresh().catch(() => undefined);
    if (!running) return;
    const timer = window.setInterval(() => refresh().catch(() => undefined), 500);
    return () => window.clearInterval(timer);
  }, [running, refresh]);

  const start = useCallback(
    async (meetingId: number, microphone: boolean) => {
      await api.startRecording(meetingId, microphone);
      await refresh();
      setRevision((n) => n + 1);
    },
    [refresh],
  );

  const stop = useCallback(async () => {
    try {
      await api.stopRecording();
      notify("Recording saved");
    } catch (e) {
      notify(`The recording ended with a problem. ${e}`, "error");
    }
    setRecording(null);
    setRevision((n) => n + 1);
    await reload(); // the meeting may have gained an end time
  }, [notify, reload]);

  const value = useMemo(() => ({ recording, revision, start, stop }), [recording, revision, start, stop]);
  return <RecordingContext.Provider value={value}>{children}</RecordingContext.Provider>;
}

export function useRecording(): RecordingState {
  const context = useContext(RecordingContext);
  if (!context) throw new Error("useRecording must be used inside RecordingProvider");
  return context;
}
