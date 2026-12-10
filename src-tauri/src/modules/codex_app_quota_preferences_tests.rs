use super::*;
use crate::models::InstanceLaunchMode::{App, Cli};

#[test]
fn native_quota_banner_manual_opt_in_supports_every_desktop_binding() {
    for bind in [
        None,
        Some("__api_service__"),
        Some("oauth"),
        Some("__provider_gateway__:key"),
        Some("api-key"),
    ] {
        assert_eq!(
            native_quota_banner_enabled(None, bind, &App),
            bind == Some("__api_service__"),
        );
        assert!(native_quota_banner_enabled(Some(true), bind, &App));
        assert!(!native_quota_banner_enabled(Some(false), bind, &App));
        assert!(!native_quota_banner_enabled(Some(true), bind, &Cli));
        assert!(should_enable_cdp(bind, true));
    }
}

#[tokio::test]
async fn native_quota_cdp_uses_only_runtime_evaluation_and_reports_exceptions() {
    use futures_util::{SinkExt, StreamExt};
    for (enabled, exception) in [(false, false), (true, false), (true, true)] {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut socket = tokio_tungstenite::accept_async(stream).await.unwrap();
            let message = socket.next().await.unwrap().unwrap().into_text().unwrap();
            let request: Value = serde_json::from_str(&message).unwrap();
            assert_eq!(request["method"], "Runtime.evaluate");
            let result = if exception {
                json!({"exceptionDetails": {"text": "script failed"}})
            } else {
                json!({"result": {"type": "undefined"}})
            };
            socket
                .send(tokio_tungstenite::tungstenite::Message::Text(
                    json!({"id": request["id"], "result": result})
                        .to_string()
                        .into(),
                ))
                .await
                .unwrap();
        });
        let target = CdpTarget {
            target_id: "native-quota-test".into(),
            target_type: "page".into(),
            url: "app://-/index.html".into(),
            websocket_url: Some(format!("ws://{address}")),
        };
        let result = evaluate_target(
            &target,
            &native_quota_script(enabled, false, "test-session"),
            NATIVE_QUOTA_SCRIPT_KIND,
        )
        .await;
        assert_eq!(result.is_none(), exception);
        server.await.unwrap();
    }
}
