use rusqlite::Connection;

use super::{analysis, connection::prepare, meetings, notes, todos};
use crate::models::analysis::{AnalysisTodo, MeetingAnalysis};
use crate::models::meeting::{ImportTeamsMeeting, MeetingInput};
use crate::models::notes::{NotesContent, SaveMeetingNotes};
use crate::models::todo::{CreateTodo, UpdateTodo};

fn db() -> Connection {
    let mut conn = Connection::open_in_memory().unwrap();
    prepare(&mut conn).unwrap();
    conn
}

fn meeting(title: &str) -> MeetingInput {
    MeetingInput {
        title: title.into(),
        organizer: None,
        meeting_date: None,
        start_time: None,
        end_time: None,
        starts_at: None,
        ends_at: None,
    }
}

fn ai_task(task: &str) -> AnalysisTodo {
    AnalysisTodo {
        task: task.into(),
        assigned_to: None,
        deadline: None,
        deadline_text: None,
        needs_review: true,
        source_quote: Some("I'll do it".into()),
    }
}

fn result(meeting_id: i64, summary: &str, todos: Vec<AnalysisTodo>) -> MeetingAnalysis {
    MeetingAnalysis {
        meeting_id,
        model: "test".into(),
        notes: NotesContent {
            summary: Some(summary.into()),
            key_points: vec!["point".into()],
            decisions: vec![],
        },
        todos,
    }
}

fn user_notes(meeting_id: i64, summary: &str) -> SaveMeetingNotes {
    SaveMeetingNotes {
        meeting_id,
        summary: Some(summary.into()),
        key_points: vec![],
        decisions: vec![],
    }
}

fn tasks(conn: &Connection, id: i64) -> Vec<String> {
    let mut list: Vec<_> = todos::by_meeting(conn, id)
        .unwrap()
        .into_iter()
        .map(|t| t.task)
        .collect();
    list.sort();
    list
}

#[test]
fn upgrades_a_database_made_before_versioning() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE TABLE meetings (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL,
            organizer TEXT, meeting_date TEXT, start_time TEXT, end_time TEXT, transcript TEXT,
            created_at TEXT DEFAULT CURRENT_TIMESTAMP);
         CREATE TABLE meeting_notes (id INTEGER PRIMARY KEY AUTOINCREMENT,
            meeting_id INTEGER NOT NULL UNIQUE, summary TEXT, key_points TEXT DEFAULT '[]',
            decisions TEXT DEFAULT '[]', created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (meeting_id) REFERENCES meetings(id) ON DELETE CASCADE);
         CREATE TABLE todos (id INTEGER PRIMARY KEY AUTOINCREMENT, meeting_id INTEGER NOT NULL,
            task TEXT NOT NULL, assigned_to TEXT, deadline TEXT, status TEXT DEFAULT 'pending',
            created_at TEXT DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (meeting_id) REFERENCES meetings(id) ON DELETE CASCADE);
         INSERT INTO meetings (title, meeting_date, start_time) VALUES ('Old', '2026-12-22', '10:00');
         INSERT INTO meeting_notes (meeting_id, summary) VALUES (1, 'typed');
         INSERT INTO todos (meeting_id, task, deadline, status) VALUES
            (1, 'a', '2026-12-25', 'completed'), (1, 'b', 'next Friday', NULL);",
    )
    .unwrap();
    prepare(&mut conn).unwrap();
    prepare(&mut conn).unwrap(); // a second launch changes nothing

    let old = meetings::by_id(&conn, 1).unwrap().unwrap();
    assert_eq!(old.meeting_date.as_deref(), Some("2026-12-22"));
    assert_eq!(old.processing_status, "not_processed");
    assert!(notes::get(&conn, 1).unwrap().unwrap().edited);
    let list = todos::all(&conn).unwrap();
    assert_eq!((list[0].deadline.as_deref(), list[0].deadline_text.as_deref()), (None, Some("next Friday")));
    assert_eq!(list[0].status, "pending");
    assert_eq!(list[1].deadline.as_deref(), Some("2026-12-25"));
    assert_eq!(list[1].status, "completed");
}

#[test]
fn refuses_a_newer_database_and_closes_interrupted_runs() {
    let mut conn = db();
    let id = meetings::create(&conn, meeting("m")).unwrap();
    meetings::set_processing(&conn, id, "processing", None).unwrap();
    assert!(meetings::set_processing(&conn, id, "processing", None).is_err());
    assert!(meetings::set_processing(&conn, id, "completed", None).is_err());
    prepare(&mut conn).unwrap();
    assert_eq!(meetings::by_id(&conn, id).unwrap().unwrap().processing_status, "failed");

    conn.pragma_update(None, "user_version", 99).unwrap();
    assert!(prepare(&mut conn).is_err());
}

#[test]
fn original_transcript_is_never_overwritten() {
    let conn = db();
    let id = meetings::create(&conn, meeting("m")).unwrap();
    assert!(meetings::save_correction(&conn, id, Some("x".into())).is_err());
    meetings::save_transcript(&conn, id, "original").unwrap();
    assert!(meetings::save_transcript(&conn, id, "other").is_err());
    meetings::save_correction(&conn, id, Some("fixed".into())).unwrap();
    let m = meetings::by_id(&conn, id).unwrap().unwrap();
    assert_eq!(m.transcript.as_deref(), Some("original"));
    assert_eq!(m.transcript_corrected.as_deref(), Some("fixed"));
    meetings::save_correction(&conn, id, None).unwrap();
    assert!(meetings::by_id(&conn, id).unwrap().unwrap().transcript_corrected.is_none());
}

#[test]
fn ai_notes_never_replace_user_edits_silently() {
    let mut conn = db();
    let id = meetings::create(&conn, meeting("m")).unwrap();
    analysis::save(&mut conn, result(id, "ai 1", vec![])).unwrap();
    analysis::save(&mut conn, result(id, "ai 2", vec![])).unwrap();
    let n = notes::get(&conn, id).unwrap().unwrap();
    assert_eq!((n.summary.as_deref(), n.edited, n.suggested.is_none()), (Some("ai 2"), false, true));

    notes::save_by_user(&conn, user_notes(id, "mine")).unwrap();
    analysis::save(&mut conn, result(id, "ai 3", vec![])).unwrap();
    let n = notes::get(&conn, id).unwrap().unwrap();
    assert_eq!(n.summary.as_deref(), Some("mine"));
    assert_eq!(n.suggested.unwrap().summary.as_deref(), Some("ai 3"));

    notes::resolve_suggestion(&conn, id, false).unwrap();
    assert_eq!(notes::get(&conn, id).unwrap().unwrap().summary.as_deref(), Some("mine"));
    analysis::save(&mut conn, result(id, "ai 4", vec![])).unwrap();
    notes::resolve_suggestion(&conn, id, true).unwrap();
    let n = notes::get(&conn, id).unwrap().unwrap();
    assert_eq!((n.summary.as_deref(), n.edited, n.suggested.is_none()), (Some("ai 4"), false, true));
}

#[test]
fn rerunning_analysis_does_not_duplicate_or_lose_tasks() {
    let mut conn = db();
    let id = meetings::create(&conn, meeting("m")).unwrap();
    let run = |conn: &mut Connection, names: &[&str]| {
        analysis::save(conn, result(id, "s", names.iter().map(|n| ai_task(n)).collect())).unwrap()
    };
    todos::create(&conn, CreateTodo {
        meeting_id: id, task: "Manual".into(), assigned_to: None, deadline: None, deadline_text: None,
    }).unwrap();
    run(&mut conn, &["Send report", "Untouched", "send  REPORT", " "]);
    assert_eq!(tasks(&conn, id), ["Manual", "Send report", "Untouched"]);

    let sent = todos::all(&conn).unwrap().into_iter().find(|t| t.task == "Send report").unwrap();
    assert!(sent.needs_review);
    todos::update(&conn, UpdateTodo {
        id: sent.id, task: "Send Q3 report".into(), assigned_to: None, deadline: None, deadline_text: None,
    }).unwrap();
    run(&mut conn, &["Send report", "Replacement", "manual"]);
    assert_eq!(tasks(&conn, id), ["Manual", "Replacement", "Send Q3 report"]);
    let edited = todos::all(&conn).unwrap().into_iter().find(|t| t.id == sent.id).unwrap();
    assert!(!edited.needs_review);
}

#[test]
fn a_failed_analysis_saves_nothing() {
    let mut conn = db();
    let id = meetings::create(&conn, meeting("m")).unwrap();
    conn.execute_batch(
        "CREATE TRIGGER boom BEFORE INSERT ON todos WHEN NEW.task = 'bad'
         BEGIN SELECT RAISE(ABORT, 'boom'); END;",
    )
    .unwrap();
    assert!(analysis::save(&mut conn, result(id, "s", vec![ai_task("good"), ai_task("bad")])).is_err());
    assert!(tasks(&conn, id).is_empty());
    assert!(notes::get(&conn, id).unwrap().is_none());
    assert_eq!(meetings::by_id(&conn, id).unwrap().unwrap().processing_status, "not_processed");
}

#[test]
fn deadlines_keep_wording_apart_from_dates() {
    let mut conn = db();
    let id = meetings::create(&conn, meeting("m")).unwrap();
    let mut vague = ai_task("vague");
    vague.deadline = Some("next Friday".into());
    let mut clear = ai_task("clear");
    clear.deadline = Some("2026-12-25".into());
    clear.deadline_text = Some("by Christmas".into());
    analysis::save(&mut conn, result(id, "s", vec![vague, clear])).unwrap();
    let list = todos::all(&conn).unwrap();
    assert_eq!((list[1].deadline.as_deref(), list[1].deadline_text.as_deref()), (None, Some("next Friday")));
    assert_eq!((list[0].deadline.as_deref(), list[0].deadline_text.as_deref()), (Some("2026-12-25"), Some("by Christmas")));
    let bad = CreateTodo {
        meeting_id: id, task: "t".into(), assigned_to: None, deadline: Some("2026-02-31".into()), deadline_text: None,
    };
    assert!(todos::create(&conn, bad).is_err());
}

#[test]
fn times_are_stored_in_utc() {
    let conn = db();
    let mut input = meeting("m");
    input.meeting_date = Some("2026-12-23".into());
    input.starts_at = Some("2026-12-23T01:00:00.0000000+05:30".into());
    let id = meetings::create(&conn, input).unwrap();
    let m = meetings::by_id(&conn, id).unwrap().unwrap();
    assert_eq!(m.starts_at.as_deref(), Some("2026-12-22T19:30:00Z"));
    assert!(m.meeting_date.is_none());
    for bad in ["2026-12-23T10:00:00", "2026-12-23", "garbageTZ"] {
        let mut input = meeting("m");
        input.starts_at = Some(bad.into());
        assert!(meetings::create(&conn, input).is_err(), "{bad}");
    }
}

#[test]
fn teams_transcripts_import_once() {
    let mut conn = db();
    let import = |meeting_id: &str, transcript_id: &str, transcript: &str| ImportTeamsMeeting {
        meeting: meeting("Series"),
        teams_meeting_id: meeting_id.into(),
        teams_transcript_id: transcript_id.into(),
        transcript: transcript.into(),
    };
    let first = meetings::import_teams(&mut conn, import("m", "t1", "a")).unwrap();
    let again = meetings::import_teams(&mut conn, import("m", "t1", "a")).unwrap();
    let next = meetings::import_teams(&mut conn, import("m", "t2", "b")).unwrap();
    assert!(first.created && !again.created && next.created);
    assert_eq!(first.id, again.id);
    assert!(meetings::import_teams(&mut conn, import("m", "t3", " ")).is_err());
    assert_eq!(meetings::all(&conn).unwrap().len(), 2);
}

#[test]
fn deleting_a_meeting_removes_its_notes_and_tasks() {
    let mut conn = db();
    let id = meetings::create(&conn, meeting("m")).unwrap();
    analysis::save(&mut conn, result(id, "s", vec![ai_task("t")])).unwrap();
    meetings::update(&conn, id, meeting("renamed")).unwrap();
    assert_eq!(meetings::by_id(&conn, id).unwrap().unwrap().title, "renamed");
    meetings::delete(&conn, id).unwrap();
    assert!(notes::get(&conn, id).unwrap().is_none());
    assert!(todos::all(&conn).unwrap().is_empty());
    assert!(meetings::delete(&conn, id).is_err());
}
