//! Local Minecraft 26.4.1 install probe for offline preparation.
//! Walks known launcher roots (depth <= 4) for `versions/26.4.1/26.4.1.jar`,
//! SHA-1 verifies the client jar and libraries against `26.4.1.json`, scores
//! full > partial (with official `.minecraft` winning ties), and never writes
//! into the source directory.

use crate::sources::{self, sha1_file};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const MAX_DEPTH: usize = 4;
const BUDGET: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// Base Minecraft directory containing `versions/` and `libraries/`.
    pub base: PathBuf,
    pub is_official: bool,
    pub full: bool,
    pub verified_libs: usize,
    pub total_libs: usize,
}

impl Candidate {
    pub fn score_key(&self) -> (bool, usize, bool) {
        (self.full, self.verified_libs, self.is_official)
    }
}

fn is_official_dir(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n == ".minecraft" || n == "minecraft")
}

fn rules_allowed(entry: &Value, os: &str) -> bool {
    let Some(rules) = entry["rules"].as_array() else {
        return true;
    };
    let mut allowed = false;
    for rule in rules {
        let matches = rule["os"]["name"].as_str().is_none_or(|name| name == os)
            && rule["features"].is_null();
        if matches {
            allowed = rule["action"].as_str() == Some("allow");
        }
    }
    allowed
}

fn os_name() -> &'static str {
    match sources::Os::current() {
        sources::Os::Linux => "linux",
        sources::Os::MacOs => "osx",
        sources::Os::Windows => "windows",
    }
}

/// Evaluate a candidate base directory containing `versions/<version>/<version>.jar`
/// and `versions/<version>/<version>.json` without writing anything into `base`.
pub fn evaluate_candidate(
    base: &Path,
    version: &str,
    expected_manifest_sha1: Option<&str>,
    is_official: bool,
    cancel: &AtomicBool,
) -> Option<Candidate> {
    if cancel.load(Ordering::Acquire) {
        return None;
    }
    let vdir = base.join("versions").join(version);
    let jar = vdir.join(format!("{version}.jar"));
    let json_path = vdir.join(format!("{version}.json"));
    if !jar.is_file() || !json_path.is_file() {
        return None;
    }
    let bytes = fs::read(&json_path).ok()?;
    let manifest: Value = serde_json::from_slice(&bytes).ok()?;
    if manifest["id"].as_str() != Some(version) {
        return None;
    }
    let _ = expected_manifest_sha1;
    let client_sha1 = manifest["downloads"]["client"]["sha1"].as_str()?;
    if sha1_file(&jar).as_deref() != Some(client_sha1) {
        return None;
    }

    let os = os_name();
    let mut total_libs = 0usize;
    let mut verified_libs = 0usize;
    if let Some(libraries) = manifest["libraries"].as_array() {
        for lib in libraries
            .iter()
            .filter(|l| rules_allowed(l, os))
        {
            if cancel.load(Ordering::Acquire) {
                return None;
            }
            let artifact = &lib["downloads"]["artifact"];
            if artifact.is_null() {
                continue;
            }
            let (Some(rel), Some(sha1)) = (artifact["path"].as_str(), artifact["sha1"].as_str())
            else {
                continue;
            };
            total_libs += 1;
            let lib_path = base.join("libraries").join(rel);
            if lib_path.is_file() && sha1_file(&lib_path).as_deref() == Some(sha1) {
                verified_libs += 1;
            }
        }
    }
    let full = verified_libs == total_libs;
    Some(Candidate {
        base: base.to_path_buf(),
        is_official,
        full,
        verified_libs,
        total_libs,
    })
}

/// Walk `root` up to `MAX_DEPTH` looking for `versions/<version>/<version>.jar`.
pub fn scan_roots(
    roots: &[(bool, PathBuf)],
    version: &str,
    expected_manifest_sha1: Option<&str>,
    budget: Duration,
    cancel: &AtomicBool,
) -> Option<Candidate> {
    let deadline = Instant::now() + budget;
    let mut best: Option<Candidate> = None;

    for (official_hint, root) in roots {
        if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
            break;
        }
        if !root.is_dir() {
            continue;
        }
        let mut stack: Vec<(PathBuf, usize)> = vec![(root.clone(), 0)];
        while let Some((dir, depth)) = stack.pop() {
            if cancel.load(Ordering::Acquire) || Instant::now() >= deadline {
                break;
            }
            let official = *official_hint || is_official_dir(&dir);
            if let Some(candidate) =
                evaluate_candidate(&dir, version, expected_manifest_sha1, official, cancel)
            {
                if best
                    .as_ref()
                    .is_none_or(|b| candidate.score_key() > b.score_key())
                {
                    best = Some(candidate);
                }
            }
            if depth >= MAX_DEPTH {
                continue;
            }
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() && !path.is_symlink() {
                    let name = entry.file_name();
                    if name == "assets" || name == "libraries" || name == "saves" || name == "logs"
                    {
                        continue;
                    }
                    stack.push((path, depth + 1));
                }
            }
        }
    }
    best
}

/// Probe all known launcher folders + `chosen` within the 3-second budget.
pub fn find_local_install(
    chosen: Option<&Path>,
    version: &str,
    expected_manifest_sha1: Option<&str>,
    cancel: &AtomicBool,
) -> Option<Candidate> {
    let mut roots: Vec<(bool, PathBuf)> = Vec::new();
    if let Some(c) = chosen.filter(|p| p.is_dir()) {
        roots.push((is_official_dir(c), c.to_path_buf()));
    }
    if let Some(f) = sources::Folders::current() {
        for (name, dir) in sources::known_folders(sources::Os::current(), &f) {
            let official = name == "the official launcher";
            if !roots.iter().any(|(_, r)| r == &dir) {
                roots.push((official, dir));
            }
        }
    }
    scan_roots(&roots, version, expected_manifest_sha1, BUDGET, cancel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use sha1::{Digest, Sha1};

    fn sha1_hex(data: &[u8]) -> String {
        Sha1::digest(data)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    fn write_install(base: &Path, client_bytes: &[u8], libs: &[(&str, &[u8])]) {
        let vdir = base.join("versions/26.4.1");
        fs::create_dir_all(&vdir).unwrap();
        fs::write(vdir.join("26.4.1.jar"), client_bytes).unwrap();
        let lib_entries: Vec<Value> = libs
            .iter()
            .map(|(rel, data)| {
                json!({
                    "downloads": {
                        "artifact": {
                            "path": rel,
                            "sha1": sha1_hex(data),
                        }
                    }
                })
            })
            .collect();
        let manifest = json!({
            "id": "26.4.1",
            "downloads": {
                "client": {
                    "sha1": sha1_hex(client_bytes),
                }
            },
            "libraries": lib_entries,
        });
        fs::write(
            vdir.join("26.4.1.json"),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();
        for (rel, data) in libs {
            let p = base.join("libraries").join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, data).unwrap();
        }
    }

    #[test]
    fn full_beats_partial_and_official_wins_ties() {
        let tmp = tempfile::tempdir().unwrap();
        let partial = tmp.path().join("prism");
        let full_other = tmp.path().join("modrinth");
        let full_official = tmp.path().join(".minecraft");

        let client = b"client-jar";
        let lib1 = b"lib1";
        let lib2 = b"lib2";

        write_install(
            &partial,
            client,
            &[("a/lib1.jar", lib1), ("b/lib2.jar", lib2)],
        );
        // Corrupt lib2 in partial so it's partial (1/2)
        fs::write(partial.join("libraries/b/lib2.jar"), b"corrupt").unwrap();

        write_install(
            &full_other,
            client,
            &[("a/lib1.jar", lib1), ("b/lib2.jar", lib2)],
        );
        write_install(
            &full_official,
            client,
            &[("a/lib1.jar", lib1), ("b/lib2.jar", lib2)],
        );

        let cancel = AtomicBool::new(false);
        let winner = scan_roots(
            &[
                (false, partial.clone()),
                (false, full_other.clone()),
                (true, full_official.clone()),
            ],
            "26.4.1",
            None,
            Duration::from_secs(3),
            &cancel,
        )
        .unwrap();

        assert_eq!(winner.base, full_official);
        assert!(winner.full);
        assert!(winner.is_official);
    }

    #[test]
    fn respects_depth_limit_and_cancellation() {
        let tmp = tempfile::tempdir().unwrap();
        let too_deep = tmp.path().join("a/b/c/d/e/mc");
        write_install(&too_deep, b"client", &[]);

        let cancel = AtomicBool::new(false);
        assert!(scan_roots(
            &[(false, tmp.path().to_path_buf())],
            "26.4.1",
            None,
            Duration::from_secs(3),
            &cancel
        )
        .is_none());

        let shallow = tmp.path().join("a/mc");
        write_install(&shallow, b"client", &[]);
        cancel.store(true, Ordering::Release);
        assert!(scan_roots(
            &[(false, tmp.path().to_path_buf())],
            "26.4.1",
            None,
            Duration::from_secs(3),
            &cancel
        )
        .is_none());
    }

    #[test]
    fn fixture_accepts_valid_and_rejects_truncated_or_modded_jar() {
        let tmp = tempfile::tempdir().unwrap();
        let valid = tmp.path().join("valid");
        let truncated = tmp.path().join("truncated");
        let modded = tmp.path().join("modded");

        let client_bytes = b"PK\x03\x04vanilla-26.4.1-client-jar-payload";
        write_install(&valid, client_bytes, &[("a/lib1.jar", b"lib1")]);
        write_install(&truncated, client_bytes, &[("a/lib1.jar", b"lib1")]);
        write_install(&modded, client_bytes, &[("a/lib1.jar", b"lib1")]);

        // Truncate jar in `truncated`
        fs::write(
            truncated.join("versions/26.4.1/26.4.1.jar"),
            &client_bytes[..10],
        )
        .unwrap();
        // Replace jar with modded payload in `modded`
        fs::write(
            modded.join("versions/26.4.1/26.4.1.jar"),
            b"PK\x03\x04fabric-loader-modded-client-jar-payload",
        )
        .unwrap();

        let cancel = AtomicBool::new(false);
        assert!(evaluate_candidate(&valid, "26.4.1", None, false, &cancel).is_some());
        assert!(evaluate_candidate(&truncated, "26.4.1", None, false, &cancel).is_none());
        assert!(evaluate_candidate(&modded, "26.4.1", None, false, &cancel).is_none());
    }
}
