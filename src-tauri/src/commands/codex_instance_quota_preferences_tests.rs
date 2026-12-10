use super::*;

#[tokio::test]
async fn native_quota_preferences_persist_for_default_and_named_instances() {
    let _lock = crate::modules::test_support::env_lock()
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let root = tempfile::tempdir().unwrap();
    const DATA_DIR: &str = "COCKPIT_TOOLS_TEST_DATA_DIR";
    struct DataDirOverride(Option<std::ffi::OsString>);
    impl Drop for DataDirOverride {
        fn drop(&mut self) {
            match &self.0 {
                Some(value) => std::env::set_var(DATA_DIR, value),
                None => std::env::remove_var(DATA_DIR),
            }
        }
    }
    let _data_dir_override = DataDirOverride(std::env::var_os(DATA_DIR));
    std::env::set_var(DATA_DIR, root.path());
    let mut store = crate::models::InstanceStore::new();
    store.default_settings.bind_account_id = Some("__api_service__".into());
    store.default_settings.follow_local_account = false;
    store.instances.push(
        serde_json::from_value(serde_json::json!({
            "id": "quota-test",
            "name": "Quota test",
            "userDataDir": root.path().join("profile"),
            "extraArgs": "",
            "bindAccountId": "__api_service__",
            "createdAt": 1,
            "lastLaunchedAt": null
        }))
        .unwrap(),
    );
    modules::codex_instance::save_instance_store(&store).unwrap();
    for instance_id in [DEFAULT_INSTANCE_ID, "quota-test"] {
        for (hide_banner, compatibility) in [(false, true), (true, false)] {
            let expected = (Some(hide_banner), Some(compatibility));
            let view = codex_update_instance(
                instance_id.into(),
                None, None, None, None, None, None, None, None, None, None,
                expected.0, expected.1,
            )
            .await
            .unwrap();
            assert_eq!(
                (view.hide_native_quota_banner, view.quota_display_compatibility),
                expected,
            );
            let saved = modules::codex_instance::load_instance_store().unwrap();
            let persisted = if instance_id == DEFAULT_INSTANCE_ID {
                (
                    saved.default_settings.hide_native_quota_banner,
                    saved.default_settings.quota_display_compatibility,
                )
            } else {
                (
                    saved.instances[0].hide_native_quota_banner,
                    saved.instances[0].quota_display_compatibility,
                )
            };
            assert_eq!(persisted, expected);
        }
    }
}
