use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct SpeechStatus {
    /// The speech program and its models are installed.
    pub ready: bool,
    pub download_bytes: u64,
    pub has_gpu: bool,
    pub job: Option<JobStatus>,
    pub outcome: Option<Outcome>,
}

#[derive(Debug, Serialize)]
pub struct JobStatus {
    /// None while the speech program is being downloaded.
    pub meeting_id: Option<i64>,
    /// Bytes for a download, pieces of speech for a transcription.
    pub done: u64,
    /// Zero until the amount of work is known.
    pub total: u64,
}

/// How the last job ended.
#[derive(Debug, Clone, Serialize)]
pub struct Outcome {
    /// Goes up with every finished job, so a repeat can be told from old news.
    pub serial: u64,
    pub meeting_id: Option<i64>,
    pub error: Option<String>,
}
