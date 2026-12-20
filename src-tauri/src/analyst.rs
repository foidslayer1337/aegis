//! An explicit request to a local Ollama process. All context is typed and bounded.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub cpu_percent: Option<u8>,
    pub ram_percent: Option<u8>,
    pub established_tcp: Option<u32>,
    pub checks_met: u8,
    pub checks_review: u8,
    pub checks_missing: u8,
}

impl Evidence {
    fn valid(&self) -> bool {
        self.cpu_percent.is_none_or(|v| v <= 100)
            && self.ram_percent.is_none_or(|v| v <= 100)
            && self.established_tcp.is_none_or(|v| v <= 131_072)
            && (u16::from(self.checks_met) + u16::from(self.checks_review)
                + u16::from(self.checks_missing)) <= 32
    }
}

fn model_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 96
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_.:".contains(&c))
        && !name.to_ascii_lowercase().contains("cloud")
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(85))
        .build().map_err(|_| "ollama-client".into())
}

const BASE: &str = "http://127.0.0.1:11434";
async fn receive(request: reqwest::RequestBuilder, max_bytes: usize) -> Result<Value, String> {
    let mut response = request.send().await.map_err(|e| {
        if e.is_timeout() { "ollama-timeout" } else { "ollama-unavailable" }
    })?;
    if !response.status().is_success() {
        return Err(format!("Ollama HTTP {}", response.status().as_u16()));
    }
    let mut data = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "ollama-read")? {
        if chunk.len() > max_bytes - data.len() { return Err("ollama-too-large".into()); }
        data.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&data).map_err(|_| "ollama-response".into())
}

fn installed_models(response: &Value) -> Result<Vec<String>, String> {
    let list = response["models"].as_array().ok_or("ollama-response")?;
    let mut models: Vec<_> = list.iter().filter_map(|entry| {
        let name = entry["model"].as_str().or_else(|| entry["name"].as_str())?;
        (model_name(name)
            && entry["size"].as_u64().unwrap_or_default() > 0
            && entry["details"]["format"] == "gguf"
            && entry["remote_model"].is_null()
            && entry["remote_host"].is_null()).then(|| name.to_owned())
    }).take(256).collect();
    models.sort_unstable();
    models.dedup();
    Ok(models)
}

pub async fn models() -> Result<Vec<String>, String> {
    installed_models(&receive(client()?.get(format!("{BASE}/api/tags")), 512 * 1024).await?)
}

fn prompt(e: &Evidence, topic: &str, english: bool) -> Result<Value, String> {
    if !e.valid() { return Err("invalid-evidence".into()); }
    let task = match topic {
        "resources" => "Explain this system resource snapshot and its limits.",
        "audit" => "Explain how to read the counts from a limited local settings audit. Unknown means missing evidence.",
        "tcp" => "Explain what a count of established TCP sockets describes and what evidence is missing.",
        _ => return Err("invalid-topic".into()),
    };
    let language = if english { "English" } else { "Polish" };
    Ok(json!([
        {"role":"system","content":format!("Write in {language}. Offer a concise educational explanation in plain text. Use only the supplied counts, and explain missing information. Do not infer a specific attacker, diagnose malware, classify an address or claim that this computer is safe. Give no commands, scripts, exploit steps or system changes. Mention that a snapshot can miss changes between measurements.")},
        {"role":"user","content":format!("{task}\nObservation: {}", json!(e))}
    ]))
}

pub async fn explain(model: String, e: Evidence, topic: String, english: bool) -> Result<String, String> {
    let messages = prompt(&e, &topic, english)?;
    if !model_name(&model) || !models().await?.contains(&model) {
        return Err("ollama-local-model".into());
    }
    let body = json!({
        "model": model, "messages": messages, "stream": false, "keep_alive": 0,
        "options": {"num_predict": 420, "num_ctx": 2048, "temperature": 0.25}
    });
    let r = receive(client()?.post(format!("{BASE}/api/chat")).json(&body), 128 * 1024).await?;
    if r["done"] != true || r["message"]["tool_calls"].as_array().is_some_and(|x| !x.is_empty()) {
        return Err("ollama-response".into());
    }
    r["message"]["content"].as_str().map(str::trim).filter(|s| !s.is_empty())
        .map(|s| s.chars().take(6_000).collect()).ok_or("ollama-empty".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mock_response(response: &'static str) -> (String,std::thread::JoinHandle<()>) {
        use std::{io::{Read,Write},net::TcpListener};
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let host = format!("http://{}",listener.local_addr().unwrap());
        let thread = std::thread::spawn(move || {
            let (mut client,_) = listener.accept().unwrap();
            client.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut request = Vec::new();
            for _ in 0..1024 {
                let mut next = [0u8;1];
                client.read_exact(&mut next).unwrap();
                request.push(next[0]);
                if request.ends_with(b"\r\n\r\n") { break; }
            }
            assert!(request.starts_with(b"GET /api/tags "));
            client.write_all(response.as_bytes()).unwrap();
        });
        (host,thread)
    }

    #[test]
    fn local_api_requires_success_and_respects_response_bound() {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
            let (base,task) = mock_response("HTTP/1.1 200 OK\r\nContent-Length: 13\r\nConnection: close\r\n\r\n{\"models\":[]}");
            assert!(installed_models(&receive(client().unwrap().get(base+"/api/tags"),64).await.unwrap()).unwrap().is_empty());
            task.join().unwrap();
            let (base,task) = mock_response("HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:9/\r\nContent-Length: 0\r\n\r\n");
            let error = receive(client().unwrap().get(base+"/api/tags"),64).await.unwrap_err();
            assert_eq!(error,"Ollama HTTP 302");
            task.join().unwrap();
            let (base,task) = mock_response("HTTP/1.1 200 OK\r\nContent-Length: 13\r\nConnection: close\r\n\r\n{\"models\":[]}");
            let error = receive(client().unwrap().get(base+"/api/tags"),5).await.unwrap_err();
            assert_eq!(error,"ollama-too-large");
            task.join().unwrap();
        });
    }

    #[test]
    fn only_listed_local_weights_and_bounded_topics() {
        let entry = |name| json!({"model":name,"size":1000,"details":{"format":"gguf"}});
        assert_eq!(installed_models(&json!({"models":[entry("test:3b"),entry("test:cloud"),entry("x/y"),entry("unexpected test"),{"model":"remote","size":100,"remote_model":"other","details":{"format":"gguf"}}]})).unwrap(), vec!["test:3b"]);
        let e = Evidence { cpu_percent: None, ram_percent: Some(53), established_tcp: Some(7),
            checks_met: 2, checks_review: 0, checks_missing: 3 };
        assert!(prompt(&e, "other topic", true).is_err());
        assert!(prompt(&e,"tcp",false).unwrap().to_string().contains("Polish"));
        assert!(!Evidence {ram_percent: Some(255), ..e}.valid());
    }
}
