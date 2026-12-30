use super::*;
use crate::netease::verification::Portal;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

fn transport(url: &str, method: &str, body: &str, same_origin: bool) -> String {
    let uri = url::Url::parse(url).unwrap();
    let host = format!("{}:{}", uri.host_str().unwrap(), uri.port().unwrap());
    let mut socket = TcpStream::connect(&host).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(4)))
        .unwrap();
    let route = if method == "POST" { "complete" } else { "" };
    let origin = if same_origin {
        &host[..]
    } else {
        "invalid.local"
    };
    write!(socket,"{method} {}{route} HTTP/1.1\r\nHost: {host}\r\nOrigin: http://{origin}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",uri.path(),body.len()).unwrap();
    let mut response = String::new();
    socket.read_to_string(&mut response).unwrap();
    response
}
fn challenge() -> Client<Fixture> {
    let mut c = fixture(vec![
        json!({"code":200,"unikey":"AYATEST_1234"}),
        json!({"code":801}),
        json!({"code":802}),
        json!({"code":8821}),
        json!({"code":803}),
    ]);
    c.action("login", "").unwrap();
    assert!(c.action("login-verify", "").is_err());
    for state in [801, 802, 8821] {
        let v = c.action("login-poll", "").unwrap();
        assert_eq!(v["loginState"], state);
        assert!(!c.signed_in() && !c.path.exists());
    }
    c
}
#[test]
fn manual_confirm_keeps_original_login_and_waits_locally() {
    let mut c = challenge();
    let (portal, url) = Portal::local(Instant::now() + Duration::from_secs(10)).unwrap();
    c.login.as_mut().unwrap().portal = Some(portal);
    let first = transport(&url, "GET", "", true);
    assert!(first.starts_with("HTTP/1.1 200") && first.contains("initNECaptcha"));
    assert!(
        !first.contains("AYATEST_1234")
            && !first.contains("MUSIC_U")
            && !first.contains("mock-session")
    );
    let body = r#"{"validate":"dummy-fixture000+123/456="}"#;
    assert!(transport(&url, "POST", body, false).starts_with("HTTP/1.1 404"));
    assert!(transport(&url, "POST", "{}", true).starts_with("HTTP/1.1 404"));
    for _ in 0..3 {
        let r = c.action("login-poll", "").unwrap();
        assert_eq!(r["waiting"], true);
        assert_eq!(c.http.paths.len(), 4);
        assert!(!c.path.exists());
    }
    assert!(transport(&url, "POST", body, true).ends_with("accepted"));
    let result = c.action("login-poll", "").unwrap();
    assert_eq!(result["loginState"], 803);
    assert!(c.signed_in());
    assert!(
        c.http.paths[4].ends_with("key=AYATEST_1234&secureCaptcha=dummy-fixture000%2B123%2F456%3D")
    );
    assert!(!result.to_string().contains("dummy-"));
    assert!(c.action("login-poll", "").is_err());
    assert!(c.login.is_none());
    c.action("logout", "").unwrap();
    assert_closed(&url);
}
fn assert_closed(url: &str) {
    let addr = url::Url::parse(url).unwrap().socket_addrs(|| None).unwrap()[0];
    std::thread::sleep(Duration::from_millis(250));
    assert!(TcpStream::connect_timeout(&addr, Duration::from_millis(100)).is_err());
}
#[test]
fn cancel_and_replacement_stop_old_page() {
    for replace in [false, true] {
        let mut c = challenge();
        let (portal, url) = Portal::local(Instant::now() + Duration::from_secs(10)).unwrap();
        c.login.as_mut().unwrap().portal = Some(portal);
        if replace {
            c.http
                .replies
                .push_front(json!({"code":200,"unikey":"OTHER_12345"}));
            c.action("login", "").unwrap();
        } else {
            c.action("cancel-login", "").unwrap();
            assert!(c.action("login-poll", "").is_err());
        }
        assert_closed(&url);
        assert!(!c.signed_in() && !c.path.exists());
    }
}
#[test]
fn page_expires_without_ui_polling() {
    let mut c = challenge();
    let (portal, url) = Portal::local(Instant::now() + Duration::from_millis(90)).unwrap();
    c.login.as_mut().unwrap().portal = Some(portal);
    assert_closed(&url);
    c.login.as_mut().unwrap().since = Instant::now() - LOGIN_LIMIT;
    assert_eq!(c.action("login-poll", "").unwrap()["loginState"], 800);
    assert!(c.login.is_none() && !c.signed_in() && !c.path.exists());
}
#[test]
fn repeat_challenge_never_reuses_answer_or_grants_login() {
    let mut c = challenge();
    c.http.replies.push_front(json!({"code":8821}));
    let (portal, url) = Portal::local(Instant::now() + Duration::from_secs(10)).unwrap();
    c.login.as_mut().unwrap().portal = Some(portal);
    assert!(
        transport(&url, "POST", r#"{"validate":"dummy-retry-123456"}"#, true).ends_with("accepted")
    );
    assert_eq!(c.action("login-poll", "").unwrap()["retry"], true);
    assert_eq!(c.action("login-poll", "").unwrap()["retry"], true);
    assert_eq!(c.http.paths.len(), 5);
    assert!(!c.signed_in() && !c.path.exists());
}
