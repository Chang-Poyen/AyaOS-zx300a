//! NetEase action interface. Reuse Nextman's local command queue, the player,
//! Sony audio ownership and hardware keys. Only a pending manual login can start a short-lived verification page.
mod api;
pub(crate) mod art;
mod quality;
mod strings;
pub(super) use strings::message;
mod verification;
use crate::player::{Cmd, QItem};
pub use api::resolve;
pub use quality::{Playback, Source};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::mpsc::{self, Sender, SyncSender};
use std::sync::OnceLock;

pub const MAX_COMMAND: usize = 32 * 1024;
const KEY: &str = "netease";

fn queue(body: &Value) -> Result<Cmd, String> {
    let q = body["queue"]
        .as_array()
        .filter(|q| (1..=20).contains(&q.len()))
        .ok_or("清單為空或超過 20 首")?;
    let start = body["index"]
        .as_u64()
        .filter(|i| *i < q.len() as u64)
        .ok_or("選曲位置錯誤")? as usize;
    let mut items = Vec::with_capacity(q.len());
    for row in q {
        let id = row["id"]
            .as_str()
            .filter(|v| api::valid_id(v))
            .ok_or("歌曲編號錯誤")?;
        if row["playlist"] == true
            || row.get("url").is_some()
            || row["source"].as_str().is_some_and(|s| s != KEY)
        {
            return Err("不是網易雲歌曲".into());
        }
        let text = |k: &str| {
            row[k]
                .as_str()
                .unwrap_or("")
                .chars()
                .filter(|c| !c.is_control())
                .take(128)
                .collect::<String>()
        };
        items.push(QItem {
            src: KEY.into(),
            v: format!("ncm:{id}"),
            t: text("name"),
            a: text("artist"),
            al: text("album"),
            art: format!("ncm-cover:{id}"),
            d: (row["duration"].as_u64().unwrap_or(0) / 1000).min(86400) as u32,
            ..Default::default()
        });
    }
    Ok(Cmd::Play {
        items,
        start,
        radio: false,
    })
}

fn handle<T: api::Transport>(client: &mut api::Client<T>, q: &Value) -> Value {
    let command = q["command"].as_str().unwrap_or("");
    let arg = q["arg"].as_str().unwrap_or("");
    let result = client.action(command, arg);
    let mut out = match result {
        Ok(v) => v,
        Err(e) => json!({"message":message(client.language, &e)}),
    };
    if let Some(rows) = out.get_mut("rows").and_then(Value::as_array_mut) {
        for row in rows {
            if let Some(tag) = row.get("tag").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                row["tag"] = json!(message(client.language, tag));
            }
        }
    }
    out["savedAccount"] = json!(client.signed_in());
    out["request"] = q["request"].clone();
    out["kind"] = json!(command);
    out
}

pub fn submit(body: &str, ui: &Path, tx: &Sender<Cmd>, held: bool, lang: &'static str) {
    if body.len() > MAX_COMMAND {
        return;
    }
    let Ok(q) = serde_json::from_str::<Value>(body) else {
        return;
    };
    let Some(req) = q["request"].as_str() else {
        return;
    };
    if req.is_empty() || req.len() > 40 || !req.bytes().all(|b| b.is_ascii_digit() || b == b'-') {
        return;
    }
    let Some(slot) = q["slot"].as_u64().filter(|v| *v < 8) else {
        return;
    };
    let path = ui.join(format!("netease-{slot}.json"));
    let error = |key: &str| {
        let _ = api::private_write(
            &path,
            json!({"request":req,"message":message(lang, key)})
                .to_string()
                .as_bytes(),
        );
    };
    // Do not put play behind a blocked network operation. It only enqueues IDs.
    if q["command"] == "play" {
        if held {
            error("請先結束 USB DAC 或藍牙接收模式");
            return;
        }
        let cmd = match queue(&q) {
            Ok(cmd) => cmd,
            Err(e) => {
                error(&e);
                return;
            }
        };
        if tx.send(cmd).is_err() {
            error("播放器未就緒");
            return;
        }
        let reply = json!({"request":req,"kind":"play","queued":true});
        let _ = api::private_write(&path, reply.to_string().as_bytes());
        return;
    }
    // Capture the language with each request, including changes after login.
    type Request = (&'static str, Value);
    static WORKER: OnceLock<Option<SyncSender<Request>>> = OnceLock::new();
    let worker = WORKER.get_or_init(|| {
        let (send, rx) = mpsc::sync_channel::<Request>(2);
        let dir = ui.to_owned();
        std::thread::Builder::new()
            .name("netease".into())
            .stack_size(1024 * 1024)
            .spawn(move || {
                let mut client = api::client();
                let art = art::Loader::new(&dir);
                while let Ok((language, input)) = rx.recv() {
                    client.language = language;
                    let mut reply = handle(&mut client, &input);
                    if let Some(slot) = input["slot"].as_u64() {
                        art.page(&mut reply, slot);
                    }
                    if input["command"] == "logout" && reply["message"].is_null() {
                        art.clear();
                        for slot in 0..8 {
                            let _ = std::fs::remove_file(dir.join(format!("netease-{slot}.json")));
                        }
                    }
                    let target = dir.join(format!("netease-{}.json", input["slot"]));
                    if api::private_write(&target, reply.to_string().as_bytes()).is_err() {
                        eprintln!("[netplayd] unable to publish NetEase response");
                    }
                }
            })
            .ok()
            .map(|_| send)
    });
    if !worker
        .as_ref()
        .is_some_and(|send| send.try_send((lang, q.clone())).is_ok())
    {
        error("網易雲忙碌中，請稍後再試")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_queue_command_uses_only_service_ids() {
        let cmd = queue(&json!({"queue":[
            {"id":"41","name":"A","duration":15000},
            {"id":"42","name":"Skyline (Live)","artist":"B","album":"North","tns":["譯名"]}
        ],"index":1}))
        .unwrap();
        let Cmd::Play {
            items,
            start,
            radio,
        } = cmd
        else {
            panic!()
        };
        assert_eq!(items[0].d, 15);
        assert!(!radio && start == 1);
        assert_eq!(items[1].src, KEY);
        assert_eq!(items[1].v, "ncm:42");
        assert_eq!(items[1].t, "Skyline (Live)");
        assert_eq!(items[1].al, "North");
        assert_eq!(items[1].art, "ncm-cover:42");
        assert!(items.iter().all(|i| i.url.is_empty()));
    }
    #[test]
    fn a_page_of_wide_titles_with_albums_fits_the_command_limit() {
        let row = json!({"id":"123456789012345678","name":"🌌".repeat(128),
                         "artist":"🌌".repeat(128),"album":"🌌".repeat(96),
                         "duration":u64::MAX,"tag":"無資源"});
        let cmd = json!({"request":"1234567890123-1234","slot":7,"command":"play",
                         "arg":"","index":19,"queue":vec![row;20]});
        assert!(format!("netease\n{cmd}\n").len() <= MAX_COMMAND);
        assert!(queue(&cmd).is_ok());
    }
    #[test]
    fn cannot_mix_sources_or_submit_external_urls() {
        for item in [
            json!({"id":"42","source":"apple"}),
            json!({"id":"41","url":"https://example.org/"}),
            json!({"id":"01"}),
            json!({"id":"12","playlist":true}),
        ] {
            assert!(queue(&json!({"index":0,"queue":[item]})).is_err())
        }
        assert!(queue(&json!({"index":1,"queue":[{"id":"2"}]})).is_err());
        assert!(queue(&json!({"index":0,"queue":[]})).is_err());
    }
    #[test]
    fn hardware_ownership_and_reply_files() {
        let tmp = std::env::temp_dir().join(format!("netease-ipc-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let (tx, rx) = mpsc::channel();
        let play =
            json!({"request":"101-1","slot":1,"command":"play","queue":[{"id":"41"}],"index":0})
                .to_string();
        submit(&play, &tmp, &tx, true, "zh-CN");
        assert!(rx.try_recv().is_err());
        let read = || {
            serde_json::from_slice::<Value>(&std::fs::read(tmp.join("netease-1.json")).unwrap())
                .unwrap()
        };
        assert_eq!(read()["message"], "请先退出 USB DAC 或蓝牙接收模式");
        submit(&play, &tmp, &tx, false, "en");
        assert!(matches!(rx.try_recv(), Ok(Cmd::Play { .. })));
        assert_eq!(read()["queued"], true);
        std::fs::remove_file(tmp.join("netease-1.json")).unwrap();
        std::fs::remove_dir(tmp).unwrap();
    }
}
