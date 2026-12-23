import type { NotesContent } from "../services/types";
import { Icon } from "./Icon";

export function NotesView({ notes }: { notes: NotesContent }) {
  return (
    <div className="notes">
      <h3>Summary</h3>
      <p className={notes.summary ? "summary" : "none"}>{notes.summary ?? "No summary recorded."}</p>
      <h3>Key points</h3>
      <NoteList items={notes.key_points} none="No key points recorded." />
      <h3>Decisions</h3>
      <NoteList items={notes.decisions} none="No decisions recorded." decisions />
    </div>
  );
}

function NoteList({ items, none, decisions }: { items: string[]; none: string; decisions?: boolean }) {
  if (items.length === 0) return <p className="none">{none}</p>;
  return (
    <ul className={decisions ? "note-list decisions" : "note-list"}>
      {items.map((item, index) => (
        <li key={index}>
          {decisions && <Icon name="check" size={16} />}
          {item}
        </li>
      ))}
    </ul>
  );
}
