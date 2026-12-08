use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use indexmap::IndexMap;
use one_system::{Client, Retry};
use rdm::systemone::{DecisionModel, Request, Response};
use rdm::{Inputs, Opt, Output, Rdm, Signature};

struct Counted {
    client: Client,
    calls: AtomicUsize,
}

impl DecisionModel for Counted {
    fn decide(&self, request: &Request) -> Result<Response, rdm::systemone::Error> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        self.client.decide(request)
    }

    fn name(&self) -> String {
        self.client.name()
    }
}

pub struct Model {
    shared: Arc<Counted>,
    pub url: String,
    pub name: String,
}

impl Model {
    pub fn from_env() -> Self {
        let url = std::env::var("OFFLOAD_MODEL_URL")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "http://127.0.0.1:11434".to_string());
        let name = std::env::var("OFFLOAD_MODEL")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "laya".to_string());
        let client = Client::local(url.as_str())
            .model(name.as_str())
            .retry(Retry::default())
            .timeout(Duration::from_secs(120));
        Model { shared: Arc::new(Counted { client, calls: AtomicUsize::new(0) }), url, name }
    }

    pub fn calls(&self) -> usize {
        self.shared.calls.load(Ordering::Relaxed)
    }

    /// One request: how likely each option of a choice is, in the order the options were declared.
    pub fn choose(&self, signature: Signature, inputs: Inputs, output: &str) -> Result<IndexMap<String, f64>, String> {
        let asked = Rdm::new(signature)
            .model(self.shared.clone())
            .call(inputs)
            .map_err(|error| self.explain(&error.to_string()))?;
        asked
            .choice(output)
            .map(|choice| choice.probabilities.clone())
            .ok_or_else(|| "The model gave no answer to the question.".to_string())
    }

    /// A yes/no question as a two-option choice with neutral keys a and b. Returns how likely a yes is.
    /// The question is put twice, with the yes under a and then under b, and the two are averaged:
    /// a small model leans toward one key, and this cancels the lean.
    pub fn yes(&self, question: &str, yes: &str, no: &str, input_names: &str, inputs: &Inputs) -> Result<f64, String> {
        let first = self.one_way(question, [("a", yes), ("b", no)], input_names, inputs.clone())?;
        let second = self.one_way(question, [("a", no), ("b", yes)], input_names, inputs.clone())?;
        let p = (first + (1.0 - second)) / 2.0;
        if std::env::var("OFFLOAD_DEBUG").is_ok() {
            eprintln!("  yes under a: {first:.2}, yes under b: {:.2}", 1.0 - second);
        }
        Ok(p)
    }

    fn one_way(&self, question: &str, options: [(&str, &str); 2], input_names: &str, inputs: Inputs) -> Result<f64, String> {
        let signature = Signature::parse(&format!("{input_names} -> verdict"))
            .map_err(|e| e.to_string())?
            .with_output("verdict", Output::choice(question, options.iter().map(|(k, d)| Opt::new(*k, *d))));
        let odds = self.choose(signature, inputs, "verdict")?;
        let a = odds.get("a").copied().unwrap_or(0.0);
        let b = odds.get("b").copied().unwrap_or(0.0);
        Ok(if a + b > 0.0 { a / (a + b) } else { 0.5 })
    }

    fn explain(&self, detail: &str) -> String {
        let lower = detail.to_lowercase();
        let down = ["refused", "connect", "dns", "unreachable", "timed out", "timeout", "transport", "network", "error sending"]
            .iter()
            .any(|word| lower.contains(word));
        if down {
            format!(
                "Ollama is not answering at {}. Start Ollama (open the Ollama app, or run `ollama serve` in a terminal), then run this command again. To use a different address, set OFFLOAD_MODEL_URL. Detail: {}",
                self.url, detail
            )
        } else if lower.contains("404") || lower.contains("not found") {
            format!(
                "The server at {} answered, but not with the model \"{}\" on /v1/systemone. Check that the model is installed (`ollama list`) or set OFFLOAD_MODEL. Detail: {}",
                self.url, self.name, detail
            )
        } else {
            format!("The decision model at {} (model \"{}\") failed: {}", self.url, self.name, detail)
        }
    }
}
