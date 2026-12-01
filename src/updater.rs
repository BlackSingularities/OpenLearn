//! Aktualizacje z GitHub Releases: przy starcie sprawdza najnowsze wydanie, na życzenie pobiera
//! instalator, sprawdza jego sumę SHA-512 z `latest.yml` i uruchamia go (program się wtedy zamyka).

use std::io::Read;
use std::sync::{Arc, Mutex};

const API: &str = "https://api.github.com/repos/BlackSingularities/OpenLearn/releases/latest";
pub const PAGE: &str = "https://github.com/BlackSingularities/OpenLearn/releases/latest";

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Idle,
    /// Jest nowsza wersja: numer, adres instalatora, adres latest.yml.
    Available { version: String, exe: String, yml: Option<String> },
    Downloading { version: String, done: u64, total: u64 },
    /// Instalator pobrany i sprawdzony – można uruchomić.
    Ready { version: String, path: std::path::PathBuf },
    Failed(String),
}

pub type Shared = Arc<Mutex<State>>;

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(30)).user_agent(concat!("OpenLearn/", env!("CARGO_PKG_VERSION"))).build()
}

/// Numer wersji jako krotka (2.0.10 > 2.0.9).
fn ver(s: &str) -> Vec<u32> {
    s.trim_start_matches('v').split(['.', '-']).map(|p| p.parse().unwrap_or(0)).collect()
}

pub fn newer(remote: &str, local: &str) -> bool {
    ver(remote) > ver(local)
}

/// Sprawdzenie w tle (przy starcie programu).
pub fn check(state: Shared) {
    std::thread::spawn(move || {
        let r = (|| -> Result<Option<State>, String> {
            let v: serde_json::Value = agent().get(API).call().map_err(|e| e.to_string())?.into_json().map_err(|e| e.to_string())?;
            let tag = v["tag_name"].as_str().unwrap_or_default().to_string();
            if !newer(&tag, env!("CARGO_PKG_VERSION")) {
                return Ok(None);
            }
            let assets = v["assets"].as_array().cloned().unwrap_or_default();
            let url = |pred: &dyn Fn(&str) -> bool| assets.iter().find(|a| a["name"].as_str().is_some_and(pred)).and_then(|a| a["browser_download_url"].as_str()).map(String::from);
            let exe = url(&|n| n.starts_with("OpenLearn-Setup-") && n.ends_with(".exe")).ok_or("brak instalatora w wydaniu")?;
            Ok(Some(State::Available { version: tag.trim_start_matches('v').to_string(), exe, yml: url(&|n| n == "latest.yml") }))
        })();
        match r {
            Ok(Some(s)) => *state.lock().unwrap() = s,
            Ok(None) => {}
            Err(e) => log::info!("aktualizacje: {e}"),
        }
    });
}

/// Pobranie instalatora i sprawdzenie sumy.
pub fn download(state: Shared) {
    let State::Available { version, exe, yml } = state.lock().unwrap().clone() else { return };
    std::thread::spawn(move || {
        let r = (|| -> Result<std::path::PathBuf, String> {
            let expected = match &yml {
                Some(y) => {
                    let text = agent().get(y).call().map_err(|e| e.to_string())?.into_string().map_err(|e| e.to_string())?;
                    text.lines().find_map(|l| l.trim().strip_prefix("sha512:")).map(|s| s.trim().to_string())
                }
                None => None,
            };
            let resp = agent().get(&exe).call().map_err(|e| e.to_string())?;
            let total: u64 = resp.header("Content-Length").and_then(|v| v.parse().ok()).unwrap_or(0);
            let mut rd = resp.into_reader();
            let mut buf = Vec::with_capacity(total as usize);
            let mut chunk = [0u8; 64 * 1024];
            loop {
                let n = rd.read(&mut chunk).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
                *state.lock().unwrap() = State::Downloading { version: version.clone(), done: buf.len() as u64, total };
            }
            if let Some(exp) = expected {
                use base64::Engine;
                use sha2::Digest;
                let got = base64::engine::general_purpose::STANDARD.encode(sha2::Sha512::digest(&buf));
                if got != exp {
                    return Err("suma kontrolna instalatora się nie zgadza".into());
                }
            }
            let path = std::env::temp_dir().join(format!("OpenLearn-Setup-{version}.exe"));
            std::fs::write(&path, &buf).map_err(|e| e.to_string())?;
            Ok(path)
        })();
        *state.lock().unwrap() = match r {
            Ok(path) => State::Ready { version: version.clone(), path },
            Err(e) => State::Failed(e),
        };
    });
}

/// Uruchamia instalator (okno UAC) – program powinien się potem zamknąć.
pub fn install(path: &std::path::Path) -> bool {
    std::process::Command::new(path).spawn().is_ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn compares_versions() {
        assert!(super::newer("v2.0.10", "2.0.9"));
        assert!(super::newer("2.1.0", "2.0.9"));
        assert!(!super::newer("v2.0.0", "2.0.0"));
        assert!(!super::newer("1.9.9", "2.0.0"));
    }
}
