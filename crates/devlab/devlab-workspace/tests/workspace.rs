//! The workspace as the application uses it. Set `FOUNDATION_VAULT` to test on the real Foundation as well.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use devlab_workspace::{Lab, View};
use serde_json::{Value, json};
use tempfile::TempDir;

struct Desk {
    lab: Lab,
    shown: Receiver<View>,
    data: TempDir,
}

fn lab(data: &Path) -> (Lab, Receiver<View>) {
    let (tx, shown) = channel();
    let tx = Mutex::new(tx);
    let tell = move |v: &View| {
        tx.lock().unwrap().send(v.clone()).ok();
    };
    (Lab::new(data, tell), shown)
}

fn desk() -> Desk {
    let data = tempfile::tempdir().unwrap();
    let (lab, shown) = lab(data.path());
    Desk { lab, shown, data }
}

impl Desk {
    fn ok(&self, op: &str, a: Value) -> Value {
        self.lab.call(op, a).unwrap_or_else(|e| panic!("{op}: {e}"))
    }
    fn no(&self, op: &str, a: Value) -> String {
        self.lab.call(op, a).expect_err(op)
    }
    fn settled(&self) -> View {
        loop {
            let v = self.shown.recv_timeout(Duration::from_secs(20)).expect("the session went quiet");
            if !v.busy {
                return v;
            }
        }
    }
}

/// A stand-in for a local model server. It answers each request with the next of `answers`.
fn server(answers: Vec<String>) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/v1", l.local_addr().unwrap());
    thread::spawn(move || {
        for text in answers {
            let (mut s, _) = l.accept().unwrap();
            let (mut got, mut buf) = (vec![], [0; 4096]);
            loop {
                let n = s.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
                let Some(at) = got.windows(4).position(|w| w == b"\r\n\r\n") else { continue };
                let head = String::from_utf8_lossy(&got[..at]).to_lowercase();
                let len: usize = head.split("content-length: ").nth(1).and_then(|l| l.lines().next()).unwrap().parse().unwrap();
                if got.len() >= at + 4 + len {
                    break;
                }
            }
            let body = json!({"choices": [{"message": {"content": text}, "finish_reason": "stop"}]}).to_string();
            write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        }
    });
    url
}

#[test]
fn a_session_is_played_saved_and_taken_up_again() {
    let d = desk();
    let o = d.ok("open_sample", json!({}));
    assert!(o["mechanics"].as_u64().unwrap() >= 4, "{o}");
    assert!(d.no("start", json!({"scenario": "nothing"})).contains("'nothing'"));
    assert_eq!(d.ok("runs", json!({})), json!([]), "a session that never began leaves no run");

    d.ok("start", json!({"scenario": "last-light", "seed": 5}));
    d.ok("auto", json!({"turns": 2}));
    let two = d.settled();
    assert_eq!((two.turn, two.script_left), (2, 6));
    assert!(two.lines.iter().any(|l| l.text.contains("Ranged Attack")), "{:?}", two.lines);
    d.ok("act", json!({"text": "I shoot the drone and shoot the drone."}));
    let refused = d.settled();
    assert_eq!(refused.sheets, two.sheets, "a repeated act must change nothing");
    assert!(refused.lines.last().unwrap().text.starts_with("[NOT VERIFIED]"), "{:?}", refused.lines.last());

    // The program is closed and started again.
    d.ok("stop", json!({}));
    let (again, shown) = lab(d.data.path());
    let d2 = Desk { lab: again, shown, data: d.data };
    d2.ok("open_sample", json!({}));
    let back = d2.ok("resume", json!({"run": two.run}));
    assert_eq!(back["sheets"], serde_json::to_value(&two.sheets).unwrap());
    assert_eq!((&back["turn"], &back["script_left"]), (&json!(3), &json!(6)));
    assert_eq!(d2.ok("runs", json!({}))[0]["turns"], 3);
    let report = d2.ok("report", json!({"run": two.run}));
    assert!(report["text"].as_str().unwrap().contains("I shoot the drone and shoot the drone."));
    assert!(d2.no("report", json!({"run": "../x"})).contains("not the name"));
}

#[test]
fn resuming_gives_the_same_dice_as_never_stopping() {
    let play = |breaks: bool| {
        let d = desk();
        d.ok("open_sample", json!({}));
        d.ok("start", json!({"scenario": "last-light", "seed": 11}));
        d.ok("auto", json!({"turns": 2}));
        let mut v = d.settled();
        if breaks {
            d.ok("stop", json!({}));
            d.ok("resume", json!({"run": v.run}));
        }
        for _ in 0..3 {
            if v.ending.is_some() {
                break;
            }
            d.ok("act", json!({"text": "I shoot the drone."}));
            v = d.settled();
        }
        (v.sheets, v.turn, v.ending)
    };
    assert_eq!(play(true), play(false));
}

#[test]
fn nothing_works_while_it_is_off_and_no_model_is_asked_unless_ai_is_on() {
    let d = desk();
    d.ok("open_sample", json!({}));
    for op in ["ask", "test_ai"] {
        assert!(d.no(op, json!({"question": "How do I shoot?"})).contains("AI is switched off"));
    }
    assert!(d.no("start", json!({"scenario": "last-light", "ai": true})).contains("AI is switched off"));
    let ai = json!({"enabled": true, "url": "http://example.com/v1", "model": "m", "allow_remote": false});
    assert!(d.no("save_settings", json!({"settings": {"enabled": true, "ai": ai}})).contains("not this computer"));
    d.ok("save_settings", json!({"settings": {"enabled": false}}));
    for op in ["overview", "open_sample", "mechanics", "start", "runs"] {
        assert_eq!(d.no(op, json!({"scenario": "last-light"})), "The Dev Lab is switched off.");
    }
    d.ok("save_settings", json!({"settings": {"enabled": true}}));
    assert_eq!(d.no("overview", json!({})), "No rules are open in the Dev Lab.", "switching off lets go of the rules");
}

#[test]
fn a_model_plays_and_answers_but_the_engine_decides() {
    let d = desk();
    d.ok("open_sample", json!({}));
    let ruling = |decision: &str, mechanic: &str| {
        json!({"decision": decision, "mechanic": mechanic, "target": "drone", "params": [], "citations": [], "gap": "x", "reason": "r"}).to_string()
    };
    let url = server(vec![
        "Ready.".into(),
        "Shooting is a ranged attack [1]. It never misses [99].".into(),
        // It tries to wave a shot through, is refused, then rules as written.
        ruling("no_rule_needed", ""),
        ruling("resolve", "ranged-attack"),
        "The shot cracks across the bay.".into(),
    ]);
    d.ok("save_settings", json!({"settings": {"ai": {"enabled": true, "url": url, "model": "lorekeeper"}}}));
    assert_eq!(d.ok("test_ai", json!({}))["said"], "Ready.");
    let a = d.ok("ask", json!({"question": "How does a ranged attack work?"}));
    assert!(a["answer"]["warning"].as_str().unwrap().contains("not given"), "{a}");
    assert!(!a["passages"].as_array().unwrap().is_empty());
    d.ok("start", json!({"scenario": "last-light", "ai": true, "seed": 3}));
    d.ok("act", json!({"text": "I shoot the drone."}));
    let v = d.settled();
    let text: Vec<_> = v.lines.iter().map(|l| l.text.as_str()).collect();
    assert!(text.iter().any(|t| t.contains("Rolled")) && text.contains(&"The shot cracks across the bay."), "{text:?}");
    let report = d.ok("report", json!({"run": v.run}));
    assert!(report["text"].as_str().unwrap().contains("AI ruling refused"));
    // Switching AI off ends a session that has a model in it.
    d.ok("save_settings", json!({"settings": {"ai": {"enabled": false}}}));
    assert_eq!(d.ok("session", json!({})), Value::Null);
}

#[test]
fn test_material_is_never_overwritten() {
    let d = desk();
    let files = d.ok("material", json!({}));
    assert_eq!(files["files"], json!(["Lead.md", "Race to Finish.md", "Rival.md"]));
    let lead = d.ok("read_material", json!({"name": "Lead.md"}));
    let text = lead["text"].as_str().unwrap().replace("base: 60", "base: 71");
    d.ok("save_material", json!({"name": "Lead.md", "text": text, "hash": lead["hash"]}));
    assert!(d.no("save_material", json!({"name": "Lead.md", "text": "x", "hash": lead["hash"]})).contains("another program"));
    assert!(d.no("save_material", json!({"name": "Lead.md", "text": "x"})).contains("already"));
    assert!(d.no("save_material", json!({"name": "../Lead.md", "text": "x"})).contains("cannot be used"));
    d.ok("material", json!({}));
    let now = d.ok("read_material", json!({"name": "Lead.md"}));
    assert!(now["text"].as_str().unwrap().contains("71"), "a second look must not bring the first version back");
}

#[test]
fn the_real_foundation_runs_with_what_ships() {
    let Some(f) = std::env::var_os("FOUNDATION_VAULT") else {
        assert!(std::env::var_os("CINDRIX_REQUIRE_FOUNDATION").is_none(), "the Foundation is required here");
        return;
    };
    let d = desk();
    let o = d.ok("open", json!({"path": f.to_str().unwrap()}));
    assert_eq!(o["mechanics"], 6, "{o}");
    assert!(!o["limits"].to_string().contains("not in use"), "every definition must still match the Foundation: {o}");
    let m = d.ok("mechanics", json!({}));
    assert!(m["mechanics"].as_array().unwrap().iter().all(|m| m["stopped"].is_null()), "{m}");
    let setup = json!({"request": {"mechanic": "foundation-check", "actor": "lead", "target": "", "params": {"difficulty": "challenging"}}, "sheets": {"lead": {"base": 60}}});
    let odds = d.ok("odds", json!({"setup": setup}));
    assert!((odds["success"].as_f64().unwrap() - 0.5).abs() < 1e-9);
    let b = d.ok("batch", json!({"scenario": "race-to-finish", "runs": 100, "seed": 1}));
    let n = |k: &str| b["endings"][k][0].as_u64().unwrap();
    assert_eq!(n("Lead finishes first") + n("Rival finishes first"), 100, "{b}");
    assert!(n("Lead finishes first") > 60 && b["findings"] == json!([]), "{b}");
    let p = d.ok("passages", json!({"question": "How do stacked penalties work?"}));
    assert!(p[0]["section"].as_str().unwrap().to_lowercase().contains("penalt"), "{}", p[0]);
}
