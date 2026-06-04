use anyhow::Result;
use reqwest::Client;
use serde_json::{json, Value};

const OLLAMA_URL: &str = "http://localhost:11434/api/generate";
const MODEL: &str = "llama3.2:1b";

pub struct LlmClient {
    client: Client,
}

impl LlmClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .unwrap(),
        }
    }

    pub async fn explain(&self, prompt: &str) -> Result<String> {
        let body = json!({
            "model": MODEL,
            "prompt": prompt,
            "stream": false,
            "options": {
                "temperature": 0.3,
                "num_predict": 120
            }
        });

        let resp = self.client
            .post(OLLAMA_URL)
            .json(&body)
            .send()
            .await?;

        let json: Value = resp.json().await?;
        let text = json["response"]
            .as_str()
            .unwrap_or("No explanation available.")
            .trim()
            .to_string();

        Ok(text)
    }

    pub async fn explain_directory(&self, name: &str, size_gb: f64) -> (String, String) {
        let prompt = format!(
            "In 2 sentences max, explain what the macOS folder '{}' ({:.1} GB) typically contains. \
             Then in 1 sentence, give a practical cleanup recommendation. \
             Be concise and direct. No markdown.",
            name, size_gb
        );

        let explanation = self.explain(&prompt).await.unwrap_or_else(|_| {
            format!("macOS folder '{}' ({:.1} GB).", name, size_gb)
        });

        // Split explanation from recommendation heuristically
        let sentences: Vec<&str> = explanation.split(". ").collect();
        let (expl, rec) = if sentences.len() >= 3 {
            let e = sentences[..2].join(". ") + ".";
            let r = sentences[2..].join(". ");
            (e, r)
        } else if sentences.len() == 2 {
            (sentences[0].to_string() + ".", sentences[1].to_string())
        } else {
            (explanation.clone(), String::from("Review contents periodically."))
        };

        (expl, rec)
    }

    pub async fn explain_process(&self, name: &str, memory_mb: f64, command: &str) -> String {
        let cmd_snippet = &command[..command.len().min(80)];
        let prompt = format!(
            "In 2 sentences max, explain what the macOS process '{}' does. \
             It is using {:.0} MB of memory. Command: {}. \
             Be direct and plain. No markdown. No bullet points.",
            name, memory_mb, cmd_snippet
        );

        self.explain(&prompt).await.unwrap_or_else(|_| {
            format!("Process '{}' using {:.0} MB of memory.", name, memory_mb)
        })
    }

    pub async fn is_available(&self) -> bool {
        let body = json!({
            "model": MODEL,
            "prompt": "hi",
            "stream": false,
            "options": { "num_predict": 1 }
        });
        self.client
            .post(OLLAMA_URL)
            .json(&body)
            .send()
            .await
            .is_ok()
    }
}
