import { useAppData } from "../hooks/useAppData";
import type { Navigate, Route } from "../services/route";
import { RecordingPanel } from "./RecordingPanel";
import { SpeechPanel } from "./SpeechPanel";
import { Icon, type IconName } from "./Icon";

const items: { page: "dashboard" | "meetings" | "tasks"; label: string; icon: IconName }[] = [
  { page: "dashboard", label: "Dashboard", icon: "dashboard" },
  { page: "meetings", label: "Meetings", icon: "meetings" },
  { page: "tasks", label: "Tasks", icon: "tasks" },
];

export function Sidebar({ route, navigate }: { route: Route; navigate: Navigate }) {
  const { todos } = useAppData();
  const open = todos.filter((t) => t.status !== "completed").length;
  const active = route.page === "meeting" ? "meetings" : route.page;

  return (
    <aside className="sidebar">
      <div className="brand">
        <svg width="34" height="34" viewBox="0 0 34 34" aria-hidden="true">
          <rect width="34" height="34" rx="9" fill="#1bb0d7" />
          <path
            d="M9 10.5h16a1.5 1.5 0 0 1 1.5 1.5v9a1.5 1.5 0 0 1-1.5 1.5H16l-4.5 4v-4H9A1.5 1.5 0 0 1 7.5 21v-9A1.5 1.5 0 0 1 9 10.5z"
            fill="#fff"
          />
          <path
            d="M13 16.7l2.8 2.8 5.2-5.5"
            fill="none"
            stroke="#0b6d89"
            strokeWidth="2.2"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        </svg>
        <span>
          Meeting
          <br />
          Intelligence
        </span>
      </div>
      <nav aria-label="Main">
        {items.map((item) => (
          <button
            key={item.page}
            type="button"
            className="nav-item"
            aria-current={active === item.page ? "page" : undefined}
            onClick={() => navigate({ page: item.page })}
          >
            <Icon name={item.icon} size={19} />
            {item.label}
            {item.page === "tasks" && open > 0 && (
              <span className="nav-count" aria-label={`${open} open`}>
                {open}
              </span>
            )}
          </button>
        ))}
      </nav>
      <div className="activity">
        <SpeechPanel navigate={navigate} />
        <RecordingPanel navigate={navigate} />
      </div>
      <p className="sidebar-note">Your meetings are stored on this computer.</p>
    </aside>
  );
}
