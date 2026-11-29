use serde_json::{Value, json};
use std::{fs, path::PathBuf, process::Command};
use uuid::Uuid;

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("ri-catalog-{}", Uuid::new_v4()));
        fs::create_dir_all(root.join("catalog")).unwrap();
        Self(root)
    }
    fn write(&self, entries: Value) {
        fs::write(
            self.0.join("catalog/components.json"),
            json!({"schema_version":1,"components":entries}).to_string(),
        )
        .unwrap();
    }
    fn run(&self) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_ri"))
            .args(["components", "--json"])
            .arg(&self.0)
            .env("PATH", "")
            .output()
            .unwrap()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn component() -> Value {
    json!({"id":"synthetic-parser","name":"Synthetic parser","domain":"network",
        "disposition":"rewrite-target","scope":"Bounded synthetic parsing.",
        "examples":["Synthetic baseline"],"implementation_repository":null})
}
#[test]
fn catalog_cli_exports_offline() {
    let f = Fixture::new();
    f.write(json!([component()]));
    let out = f.run();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let value: Value =
        serde_json::from_slice(&out.stdout).expect("ri components must emit catalog JSON");
    assert_eq!(value["components"][0]["id"], "synthetic-parser");
    assert_eq!(
        value["components"][0]["implementation_repository"],
        Value::Null
    );
}
#[test]
fn catalog_rejects_ambiguous_and_duplicate_entries() {
    let f = Fixture::new();
    f.write(json!([component(), component()]));
    assert!(!f.run().status.success());
    let mut c = component();
    c["disposition"] = json!("already-secure");
    f.write(json!([c]));
    assert!(!f.run().status.success());
}
#[test]
fn catalog_rejects_malformed_and_future_formats() {
    let f = Fixture::new();
    fs::write(f.0.join("catalog/components.json"), "not JSON").unwrap();
    assert!(!f.run().status.success());
    fs::write(
        f.0.join("catalog/components.json"),
        json!({"schema_version":2,"components":[component()]}).to_string(),
    )
    .unwrap();
    assert!(!f.run().status.success());
}
#[cfg(unix)]
#[test]
fn catalog_rejects_symlinked_inputs() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    let source = f.0.join("synthetic.json");
    fs::write(
        &source,
        json!({"schema_version":1,"components":[component()]}).to_string(),
    )
    .unwrap();
    symlink(source, f.0.join("catalog/components.json")).unwrap();
    assert!(!f.run().status.success());
}

#[test]
fn catalog_rejects_unknown_fields_and_unusable_repository_links() {
    let f = Fixture::new();
    let mut c = component();
    c["approved"] = json!(true);
    f.write(json!([c]));
    assert!(!f.run().status.success());
    let mut c = component();
    c["implementation_repository"] = json!("file:///synthetic");
    f.write(json!([c]));
    assert!(!f.run().status.success());
}
#[test]
fn catalog_rejects_oversized_input_and_invalid_arguments() {
    let f = Fixture::new();
    fs::write(
        f.0.join("catalog/components.json"),
        vec![b' '; 1024 * 1024 + 1],
    )
    .unwrap();
    assert!(!f.run().status.success());
    let out = Command::new(env!("CARGO_BIN_EXE_ri"))
        .args(["components", "--unexpected"])
        .output()
        .unwrap();
    assert!(!out.status.success());
}
#[test]
fn project_direction_preserves_foundation_and_excludes_backstage() {
    let out = Command::new(env!("CARGO_BIN_EXE_ri"))
        .args(["components", "--json", env!("CARGO_MANIFEST_DIR")])
        .env("PATH", "")
        .output()
        .unwrap();
    assert!(out.status.success());
    let catalog: Value = serde_json::from_slice(&out.stdout).unwrap();
    let components = catalog["components"].as_array().unwrap();
    let disposition = |id: &str| {
        components.iter().find(|c| c["id"] == id).unwrap()["disposition"]
            .as_str()
            .unwrap()
    };
    assert_eq!(disposition("linux-kernel-drivers"), "retain-initially");
    assert_eq!(disposition("reefy-host-delivery"), "retain-initially");
    assert_eq!(disposition("ri-coordination-catalog"), "supporting-tool");
    assert_eq!(disposition("backstage"), "not-adopted");
    assert_eq!(disposition("databases-data"), "rewrite-target");
    assert!(
        components
            .iter()
            .filter(|c| c["disposition"] == "rewrite-target")
            .all(|c| c["implementation_repository"].is_null())
    );
}
