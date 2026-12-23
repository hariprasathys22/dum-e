/// Something one side of the call said.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub start: f64,
    pub end: f64,
    pub speaker: &'static str,
    pub text: String,
}

/// Whisper describes sounds it cannot transcribe, as in "[Music]" or "(silence)".
fn is_speech(text: &str) -> bool {
    let mut depth = 0;
    text.chars().any(|c| {
        match c {
            '[' | '(' => depth += 1,
            ']' | ')' => depth -= 1,
            _ => return depth == 0 && c.is_alphanumeric(),
        }
        false
    })
}

fn clock(seconds: f64) -> String {
    let s = seconds as u64;
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

/// Puts both sides of the call in order, one paragraph per turn.
pub fn format(mut lines: Vec<Line>) -> String {
    lines.retain(|line| is_speech(&line.text));
    lines.sort_by(|a, b| a.start.total_cmp(&b.start));
    let mut turns: Vec<Line> = Vec::new();
    for line in lines {
        let text = line.text.split_whitespace().collect::<Vec<_>>().join(" ");
        match turns.last_mut() {
            Some(last)
                if last.speaker == line.speaker
                    && line.start - last.end < 3.0
                    && line.end - last.start < 60.0 =>
            {
                last.text.push(' ');
                last.text.push_str(&text);
                last.end = line.end;
            }
            _ => turns.push(Line { text, ..line }),
        }
    }
    turns
        .iter()
        .map(|t| format!("[{}] {}: {}", clock(t.start), t.speaker, t.text))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_are_ordered_joined_and_cleaned() {
        let line = |start, end, speaker, text: &str| Line { start, end, speaker, text: text.into() };
        let text = format(vec![
            line(3700.0, 3701.0, "Me", " Bye."),
            line(0.0, 5.0, "Others", " வணக்கம், "),
            line(6.0, 9.0, "Others", " let's start."),
            line(9.5, 10.0, "Me", "[Music]"),
            line(9.6, 11.0, "Me", " Okay (laughs)"),
        ]);
        assert_eq!(
            text,
            "[0:00] Others: வணக்கம், let's start.\n[0:09] Me: Okay (laughs)\n[1:01:40] Me: Bye."
        );
        assert_eq!(format(vec![line(0.0, 1.0, "Me", " ... ")]), "");
    }
}
