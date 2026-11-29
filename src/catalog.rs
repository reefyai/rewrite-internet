use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, io::Read, path::Path};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub schema_version: u32,
    pub components: Vec<Component>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Component {
    pub id: String,
    pub name: String,
    pub domain: String,
    pub disposition: Disposition,
    pub scope: String,
    pub examples: Vec<String>,
    pub implementation_repository: Option<String>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Disposition {
    RetainInitially,
    SupportingTool,
    RewriteTarget,
    NotAdopted,
}
impl Disposition {
    pub fn label(&self) -> &'static str {
        match self {
            Self::RetainInitially => "retain-initially",
            Self::SupportingTool => "supporting-tool",
            Self::RewriteTarget => "rewrite-target",
            Self::NotAdopted => "not-adopted",
        }
    }
}
fn slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        && !value.starts_with('-')
        && !value.ends_with('-')
}
pub fn load(root: &Path) -> Result<Catalog, String> {
    let read = || -> Result<Catalog, String> {
        let dir = root.join("catalog");
        let path = dir.join("components.json");
        for entry in [&dir, &path] {
            if fs::symlink_metadata(entry)
                .map_err(|e| e.to_string())?
                .file_type()
                .is_symlink()
            {
                return Err("Symlinked catalog inputs are not allowed".into());
            }
        }
        let mut input = Vec::new();
        fs::File::open(path)
            .map_err(|e| e.to_string())?
            .take(1024 * 1024 + 1)
            .read_to_end(&mut input)
            .map_err(|e| e.to_string())?;
        if input.len() > 1024 * 1024 {
            return Err("Catalog exceeds 1 MiB".into());
        }
        let catalog: Catalog = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
        if catalog.schema_version != 1 {
            return Err("Unsupported catalog schema_version".into());
        }
        if catalog.components.is_empty() {
            return Err("Catalog must contain components".into());
        }
        let mut ids = BTreeSet::new();
        for c in &catalog.components {
            if !slug(&c.id) || !ids.insert(&c.id) {
                return Err(format!("Invalid or duplicate component id: {}", c.id));
            }
            if !slug(&c.domain)
                || c.name.trim().is_empty()
                || c.scope.trim().is_empty()
                || c.examples.iter().any(|v| v.trim().is_empty())
            {
                return Err(format!("Incomplete component: {}", c.id));
            }
            if let Some(url) = &c.implementation_repository {
                let parts: Vec<_> = url
                    .strip_prefix("https://github.com/")
                    .unwrap_or("")
                    .split('/')
                    .collect();
                if parts.len() != 2
                    || parts.iter().any(|p| {
                        p.is_empty()
                            || *p == "."
                            || *p == ".."
                            || !p
                                .bytes()
                                .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
                    })
                {
                    return Err(format!("Invalid GitHub repository URL: {}", c.id));
                }
            }
        }
        Ok(catalog)
    };
    read().map_err(|e| format!("catalog/components.json: {e}"))
}
pub fn display(args: &[String]) -> Result<(), String> {
    let json = args.first().is_some_and(|v| v == "--json");
    let rest = if json { &args[1..] } else { args };
    if rest.len() > 1 || rest.first().is_some_and(|v| v.starts_with('-')) {
        return Err("Use: ri components [--json] [path]".into());
    }
    let catalog = load(Path::new(rest.first().map(String::as_str).unwrap_or(".")))?;
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&catalog).map_err(|e| e.to_string())?
        );
    } else {
        println!("RI component direction (not release readiness)\n");
        for c in &catalog.components {
            println!("{}\t{}\t{}", c.disposition.label(), c.id, c.name);
        }
    }
    Ok(())
}
