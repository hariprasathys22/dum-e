import { useEffect, useRef, useState } from "react";
import { EmptyState } from "./components/EmptyState";
import { MeetingDialog } from "./components/MeetingDialog";
import { RecordDialog } from "./components/RecordDialog";
import { Sidebar } from "./components/Sidebar";
import { AppDataProvider, useAppData } from "./hooks/useAppData";
import { RecordingProvider } from "./hooks/useRecording";
import { SpeechProvider } from "./hooks/useSpeech";
import { Dashboard } from "./pages/Dashboard";
import { MeetingDetails } from "./pages/MeetingDetails";
import { Meetings } from "./pages/Meetings";
import { Tasks } from "./pages/Tasks";
import type { Route } from "./services/route";
import "./App.css";

function Shell() {
  const { loading, error, reload } = useAppData();
  const [route, navigate] = useState<Route>({ page: "dashboard" });
  const [creating, setCreating] = useState(false);
  const [recording, setRecording] = useState(false);
  const main = useRef<HTMLElement>(null);

  useEffect(() => {
    main.current?.scrollTo(0, 0);
  }, [route]);

  function page() {
    if (loading) return <p className="quiet">Loading your meetings…</p>;
    if (error) {
      return (
        <EmptyState title="Your data could not be loaded" text={error}>
          <button type="button" className="button" onClick={reload}>
            Try again
          </button>
        </EmptyState>
      );
    }
    const onNewMeeting = () => setCreating(true);
    switch (route.page) {
      case "dashboard":
        return <Dashboard navigate={navigate} onNewMeeting={onNewMeeting} onRecord={() => setRecording(true)} />;
      case "meetings":
        return <Meetings navigate={navigate} onNewMeeting={onNewMeeting} />;
      case "meeting":
        return <MeetingDetails key={route.id} id={route.id} navigate={navigate} />;
      case "tasks":
        return <Tasks key={route.filter} initialFilter={route.filter ?? "all"} navigate={navigate} />;
    }
  }

  return (
    <div className="app">
      <Sidebar route={route} navigate={navigate} />
      <main ref={main}>
        <div className="page">{page()}</div>
      </main>
      {recording && (
        <RecordDialog
          onClose={() => setRecording(false)}
          onStarted={(id) => {
            setRecording(false);
            navigate({ page: "meeting", id });
          }}
        />
      )}
      {creating && (
        <MeetingDialog
          onClose={() => setCreating(false)}
          onSaved={(id) => {
            setCreating(false);
            navigate({ page: "meeting", id });
          }}
        />
      )}
    </div>
  );
}

export default function App() {
  return (
    <AppDataProvider>
      <RecordingProvider>
        <SpeechProvider>
          <Shell />
        </SpeechProvider>
      </RecordingProvider>
    </AppDataProvider>
  );
}
