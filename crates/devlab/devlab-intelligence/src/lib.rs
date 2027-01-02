//! AI providers behind one interface. A provider proposes rulings and writes prose. It has no
//! access to the vault, the dice or game state.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use devlab_contracts::ModelCall;
use serde::Deserialize;
use serde_json::{Value, json};

pub struct Reply<T> {
    pub value: T,
    /// `None` when no model was involved.
    pub call: Option<ModelCall>,
}

/// Calls are stateless: each prompt carries all the model needs, which suits small local models.
/// An `Err` means the model gave nothing usable. It is never evidence about the ruleset.
pub trait Provider {
    fn name(&self) -> String;
    /// True for a GM that takes the engine's own finding as its ruling, so no model is asked.
    fn rules_only(&self) -> bool {
        false
    }
    fn decide(
        &mut self,
        system: &str,
        prompt: &str,
        schema: &Value,
    ) -> Result<Reply<Value>, String>;
    fn narrate(&mut self, system: &str, prompt: &str) -> Result<Reply<String>, String>;
}

/// Plays by the written rules alone, without any AI: the engine's finding is the ruling.
pub struct RulesOnly;

impl Provider for RulesOnly {
    fn name(&self) -> String {
        "written rules only (no AI)".into()
    }

    fn rules_only(&self) -> bool {
        true
    }

    fn decide(&mut self, _: &str, _: &str, _: &Value) -> Result<Reply<Value>, String> {
        Err("there is no model to ask".into())
    }

    fn narrate(&mut self, _: &str, _: &str) -> Result<Reply<String>, String> {
        Ok(Reply {
            value: String::new(),
            call: None,
        })
    }
}

/// Replays hand-written decisions. Used for the offline demo and tests; no AI is involved.
#[derive(Deserialize)]
pub struct Scripted {
    decisions: VecDeque<Value>,
}

impl Scripted {
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("cannot read the script: {e}"))
    }
}

impl Provider for Scripted {
    fn name(&self) -> String {
        "scripted (no AI)".into()
    }

    fn decide(&mut self, _: &str, _: &str, _: &Value) -> Result<Reply<Value>, String> {
        let value = self
            .decisions
            .pop_front()
            .ok_or("the script has no more decisions")?;
        Ok(Reply { value, call: None })
    }

    fn narrate(&mut self, _: &str, _: &str) -> Result<Reply<String>, String> {
        Ok(Reply {
            value: String::new(),
            call: None,
        }) // the host's plain summary is enough
    }
}

/// llama.cpp server, Ollama or LM Studio, through the chat API that all three offer.
pub struct LocalServer {
    agent: ureq::Agent,
    url: String,
    model: String,
}

const MAX_TOKENS: u32 = 1024;
const TIMEOUT: Duration = Duration::from_secs(600);

fn is_loopback(host: &str) -> bool {
    host == "localhost"
        || host == "[::1]"
        || host
            .parse::<std::net::Ipv4Addr>()
            .is_ok_and(|ip| ip.is_loopback())
}

/// What one look at a local model runtime found. Only this computer is asked, nothing is downloaded or started, and nothing is sent but the question "which models do you have".
#[derive(Debug, Clone, serde::Serialize)]
pub struct Found {
    pub runtime: String,
    /// The API root to put in the settings (ends in /v1).
    pub url: String,
    pub reachable: bool,
    pub models: Vec<FoundModel>,
    /// Why nothing was found and what to try, in plain words.
    pub help: String,
}
#[derive(Debug, Clone, serde::Serialize)]
pub struct FoundModel {
    pub name: String,
    /// What the runtime says about it (size, family), when it says anything.
    pub note: String,
}

fn probe_agent() -> ureq::Agent {
    ureq::Agent::config_builder().proxy(None).max_redirects(0).http_status_as_error(false).timeout_global(Some(Duration::from_secs(2))).build().into()
}

/// Look for the usual local runtimes (Ollama, llama.cpp, LM Studio) on this computer, and for the address the person has set. Reading only.
pub fn discover(configured: &str) -> Vec<Found> {
    let agent = probe_agent();
    let mut out = vec![];
    let get = |url: &str| -> Result<Value, String> {
        let mut r = agent.get(url).call().map_err(|e| e.to_string())?;
        if !r.status().is_success() {
            return Err(format!("HTTP {}", r.status()));
        }
        let t = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
        serde_json::from_str(&t).map_err(|e| format!("not JSON: {e}"))
    };
    // Ollama has its own list with details; the others answer the OpenAI-style list.
    {
        let (root, url) = ("http://127.0.0.1:11434", "http://127.0.0.1:11434/v1");
        match get(&format!("{root}/api/tags")) {
            Ok(v) => out.push(Found { runtime: "Ollama".into(), url: url.into(), reachable: true, models: v["models"].as_array().map(|a| a.iter().filter_map(|m| Some(FoundModel { name: m["name"].as_str()?.into(), note: [m["details"]["family"].as_str(), m["details"]["parameter_size"].as_str(), m["details"]["quantization_level"].as_str()].iter().flatten().copied().collect::<Vec<_>>().join(", ") })).collect()).unwrap_or_default(),
                help: if v["models"].as_array().is_some_and(|a| !a.is_empty()) { String::new() } else { "Ollama is running but has no models. Install one yourself, for example with `ollama pull <model>`; the Dev Lab never downloads one.".into() } }),
            Err(why) => out.push(Found { runtime: "Ollama".into(), url: url.into(), reachable: false, models: vec![], help: format!("Nothing answered on port 11434 ({why}). If you use Ollama, start it (`ollama serve`) and look again.") }),
        }
    }
    for (name, url, port) in [("llama.cpp server", "http://127.0.0.1:8080/v1", 8080), ("LM Studio", "http://127.0.0.1:1234/v1", 1234)] {
        match get(&format!("{url}/models")) {
            Ok(v) => out.push(Found { runtime: name.into(), url: url.into(), reachable: true, models: v["data"].as_array().map(|a| a.iter().filter_map(|m| Some(FoundModel { name: m["id"].as_str()?.into(), note: m["owned_by"].as_str().unwrap_or("").into() })).collect()).unwrap_or_default(),
                help: if v["data"].as_array().is_some_and(|a| !a.is_empty()) { String::new() } else { format!("{name} answered but listed no model. Load one in {name}.") } }),
            Err(why) => out.push(Found { runtime: name.into(), url: url.into(), reachable: false, models: vec![], help: format!("Nothing answered on port {port} ({why}). If you use {name}, start its local server and look again.") }),
        }
    }
    let known = ["http://127.0.0.1:11434/v1", "http://127.0.0.1:8080/v1", "http://127.0.0.1:1234/v1"];
    let c = configured.trim().trim_end_matches('/');
    if !c.is_empty() && !known.contains(&c) {
        // An address the person set. Only this computer is asked, unless they have allowed another (the caller checks that first).
        match get(&format!("{c}/models")) {
            Ok(v) => out.push(Found { runtime: "The address you set".into(), url: c.into(), reachable: true, models: v["data"].as_array().map(|a| a.iter().filter_map(|m| Some(FoundModel { name: m["id"].as_str()?.into(), note: String::new() })).collect()).unwrap_or_default(), help: String::new() }),
            Err(why) => out.push(Found { runtime: "The address you set".into(), url: c.into(), reachable: false, models: vec![], help: format!("Nothing useful answered there ({why}). Check the address, the port and that the server is running; it must end in /v1 and speak the OpenAI chat API.") }),
        }
    }
    out
}

impl LocalServer {
    /// `base` is the API root, such as `http://127.0.0.1:8080/v1`. Vault text goes to this address,
    /// so other machines are refused unless `allow_remote` is set.
    pub fn new(base: &str, model: &str, allow_remote: bool) -> Result<Self, String> {
        let rest = base
            .strip_prefix("http://")
            .ok_or("the server address must start with http://")?;
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        let host = match authority.rsplit_once(':') {
            Some((h, port)) if port.bytes().all(|b| b.is_ascii_digit()) => h,
            _ => authority,
        };
        if host.is_empty() || authority.contains(['@', '\\']) {
            return Err(format!("cannot read the server address '{base}'"));
        }
        if !allow_remote && !is_loopback(&host.to_ascii_lowercase()) {
            return Err(format!(
                "{host} is not this computer; add --allow-remote to send vault text there"
            ));
        }
        // No proxy and no redirects: requests go to the named address or nowhere.
        let config = ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(TIMEOUT))
            .build();
        Ok(Self {
            agent: config.into(),
            url: format!("{}/chat/completions", base.trim_end_matches('/')),
            model: model.into(),
        })
    }

    fn ask(
        &self,
        system: &str,
        prompt: &str,
        format: Option<&Value>,
    ) -> Result<Reply<String>, String> {
        let mut body = json!({
            "model": self.model, "max_tokens": MAX_TOKENS, "stream": false,
            "messages": [{"role": "system", "content": system}, {"role": "user", "content": prompt}],
        });
        if let Some(schema) = format {
            body["temperature"] = json!(0);
            body["response_format"] = json!({"type": "json_schema",
                "json_schema": {"name": "ruling", "strict": true, "schema": schema}});
        }
        let began = Instant::now();
        let mut response = self
            .agent
            .post(&self.url)
            .send_json(&body)
            .map_err(|e| format!("could not reach the model server at {}: {e}", self.url))?;
        let status = response.status();
        let text = response
            .body_mut()
            .read_to_string()
            .map_err(|e| format!("the model server's reply broke off: {e}"))?;
        if !status.is_success() {
            let short: String = text.chars().take(300).collect();
            return Err(format!("the model server returned HTTP {status}: {short}"));
        }
        let v: Value = serde_json::from_str(&text)
            .map_err(|e| format!("the model server sent invalid JSON: {e}"))?;
        let choice = &v["choices"][0];
        if let Some(why) = choice["finish_reason"].as_str().filter(|&w| w != "stop") {
            return Err(format!("the model stopped early: {why}"));
        }
        let content = choice["message"]["content"]
            .as_str()
            .ok_or("the model server sent no text")?;
        let tokens = |k: &str| v["usage"][k].as_u64().unwrap_or(0);
        Ok(Reply {
            value: content.trim().into(),
            call: Some(ModelCall {
                input_tokens: tokens("prompt_tokens"),
                output_tokens: tokens("completion_tokens"),
                seconds: (began.elapsed().as_secs_f64() * 100.0).round() / 100.0,
            }),
        })
    }
}

impl Provider for LocalServer {
    fn name(&self) -> String {
        format!("{} at {}", self.model, self.url)
    }

    fn decide(
        &mut self,
        system: &str,
        prompt: &str,
        schema: &Value,
    ) -> Result<Reply<Value>, String> {
        let r = self.ask(system, prompt, Some(schema))?;
        // Text that is not JSON goes back as a string; the host rejects it and may retry.
        let value = serde_json::from_str(&r.value).unwrap_or(Value::String(r.value));
        Ok(Reply {
            value,
            call: r.call,
        })
    }

    fn narrate(&mut self, system: &str, prompt: &str) -> Result<Reply<String>, String> {
        self.ask(system, prompt, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::thread;

    /// A stand-in server: answers each request with the next body and returns what it was sent.
    fn serve(replies: Vec<(&'static str, String)>) -> (String, thread::JoinHandle<Vec<Value>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/v1", listener.local_addr().unwrap());
        let handle = thread::spawn(move || {
            let mut seen = vec![];
            for (status, body) in replies {
                let (stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream);
                let (mut line, mut length) = (String::new(), 0);
                while reader.read_line(&mut line).unwrap() > 2 {
                    if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                        length = n.trim().parse().unwrap();
                    }
                    line.clear();
                }
                let mut sent = vec![0; length];
                reader.read_exact(&mut sent).unwrap();
                seen.push(serde_json::from_slice(&sent).unwrap());
                write!(
                    reader.get_mut(),
                    "HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
            seen
        });
        (url, handle)
    }

    fn chat(content: &str, finish: &str) -> String {
        json!({"choices": [{"message": {"content": content}, "finish_reason": finish}],
               "usage": {"prompt_tokens": 12, "completion_tokens": 3}})
        .to_string()
    }

    #[test]
    fn looking_for_models_reads_only_and_says_what_to_try() {
        let found = discover("");
        assert_eq!(found.iter().map(|f| f.runtime.as_str()).collect::<Vec<_>>(), ["Ollama", "llama.cpp server", "LM Studio"]);
        for f in found.iter().filter(|f| !f.reachable) {
            assert!(f.models.is_empty() && f.help.contains("Nothing answered") && f.help.contains("start"), "{f:?}");
        }
        let odd = discover("http://127.0.0.1:9/v1");
        assert_eq!(odd.last().unwrap().runtime, "The address you set");
        assert!(!odd.last().unwrap().reachable && odd.last().unwrap().help.contains("/v1"));
    }

    #[test]
    fn talks_to_a_local_server() {
        let (url, handle) = serve(vec![
            ("200 OK", chat("{\"a\": 1}", "stop")),
            ("200 OK", chat("not json", "stop")),
            ("200 OK", chat("cut o", "length")),
            ("500 Oops", "model not loaded".into()),
        ]);
        let mut p = LocalServer::new(&url, "lorekeeper", false).unwrap();
        let r = p
            .decide("sys", "prompt", &json!({"type": "object"}))
            .unwrap();
        assert_eq!(r.value, json!({"a": 1}));
        assert_eq!(r.call.unwrap().input_tokens, 12);
        assert_eq!(
            p.decide("s", "p", &json!({})).unwrap().value,
            json!("not json")
        );
        assert!(p.narrate("s", "p").err().unwrap().contains("length"));
        assert!(
            p.narrate("s", "p")
                .err()
                .unwrap()
                .contains("model not loaded")
        );
        let seen = handle.join().unwrap();
        assert_eq!(
            seen[0]["response_format"]["json_schema"]["schema"]["type"],
            "object"
        );
        assert_eq!(seen[0]["messages"][0]["content"], "sys");
        assert!(seen[2].get("response_format").is_none());
    }

    #[test]
    fn stays_on_this_computer_unless_told_otherwise() {
        for ok in [
            "http://localhost:11434/v1",
            "http://127.0.0.1:8080/v1",
            "http://[::1]:1234/v1",
            "http://LOCALHOST/v1",
        ] {
            assert!(LocalServer::new(ok, "m", false).is_ok(), "{ok}");
        }
        for bad in [
            "http://192.168.1.5:8080/v1",
            "http://localhost.evil.com/v1",
            "http://127.0.0.1@evil.com/v1",
            "http://127.0.0.1.evil.com",
            "https://api.example.com",
            "http://",
            "localhost:80",
        ] {
            assert!(LocalServer::new(bad, "m", false).is_err(), "{bad}");
        }
        assert!(LocalServer::new("http://192.168.1.5:8080/v1", "m", true).is_ok());
    }
}
