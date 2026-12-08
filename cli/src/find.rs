use serde_json::{Value, json};

use crate::model::Model;

/// A piece of text this long is cut in half without asking: one request cannot hold it.
const TOO_LONG: usize = 12_000;

struct Hit {
    start: usize,
    end: usize,
    p: f64,
}

struct Search<'a> {
    model: &'a Model,
    lines: Vec<&'a str>,
    question: &'a str,
    min_lines: usize,
    max_calls: usize,
    hits: Vec<Hit>,
}

impl Search<'_> {
    fn text(&self, start: usize, end: usize) -> String {
        self.lines[start..end].join("\n")
    }

    /// None when the text is too long for the model's context: the caller cuts it in half instead.
    fn ask(&self, text: &str) -> Result<Option<f64>, String> {
        let asked = self.model.yes(
            "Is the answer to `inputs.question` stated in `inputs.text`?",
            "Yes: the text states the answer to the question.",
            "No: the text does not state the answer to the question.",
            "text, question",
            &rdm::inputs! { "text" => text, "question" => self.question },
        );
        match asked {
            Ok(p) => Ok(Some(p)),
            Err(e) if e.contains("context length") && text.lines().count() > 1 => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Returns whether this piece, or something inside it, answers the question.
    fn look(&mut self, start: usize, end: usize) -> Result<bool, String> {
        let text = self.text(start, end);
        if text.trim().is_empty() {
            return Ok(false);
        }
        let len = end - start;
        let mut p = None;
        if text.len() <= TOO_LONG || len == 1 {
            if self.model.calls() >= self.max_calls {
                return Err(format!("Stopped after {} model calls (--max-calls).", self.max_calls));
            }
            match self.ask(&text)? {
                Some(answer) if answer < 0.6 => return Ok(false),
                Some(answer) => p = Some(answer),
                None => {}
            }
        }
        if len > self.min_lines.max(1) {
            let middle = start + len / 2;
            let first = self.look(start, middle)?;
            let second = self.look(middle, end)?;
            if first || second {
                return Ok(true);
            }
        }
        // Nothing smaller answers it: this piece is the smallest that does.
        if let Some(p) = p {
            self.hits.push(Hit { start, end, p });
            return Ok(true);
        }
        Ok(false)
    }
}

pub fn run(model: &Model, text: &str, question: &str, min_lines: usize, max_calls: usize) -> Result<Value, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut search = Search { model, lines, question, min_lines, max_calls, hits: Vec::new() };
    let total = search.lines.len();
    search.look(0, total)?;
    let calls = model.calls();
    let mut hits = search.hits;
    hits.sort_by(|a, b| b.p.partial_cmp(&a.p).unwrap_or(std::cmp::Ordering::Equal).then((a.end - a.start).cmp(&(b.end - b.start))));
    let Some(best) = hits.first() else {
        eprintln!("No passage answers the question ({calls} model calls).");
        return Ok(json!({ "found": false, "passage": null, "start_line": null, "end_line": null, "calls": calls }));
    };
    let passage = search.lines[best.start..best.end].join("\n");
    eprintln!("Found lines {}-{} in {calls} model calls.", best.start + 1, best.end);
    let others: Vec<Value> = hits[1..]
        .iter()
        .map(|h| json!({ "start_line": h.start + 1, "end_line": h.end, "probability": (h.p * 1000.0).round() / 1000.0 }))
        .collect();
    Ok(json!({
        "found": true,
        "passage": passage,
        "start_line": best.start + 1,
        "end_line": best.end,
        "probability": (best.p * 1000.0).round() / 1000.0,
        "calls": calls,
        "other_matches": others,
    }))
}
