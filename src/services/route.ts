import type { TodoStatus } from "./types";

export type TaskFilter = "all" | "review" | TodoStatus;

export type Route =
  | { page: "dashboard" }
  | { page: "meetings" }
  | { page: "meeting"; id: number }
  | { page: "tasks"; filter?: TaskFilter };

export type Navigate = (route: Route) => void;
