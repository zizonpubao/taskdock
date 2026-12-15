use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    embed_google_client();
    tauri_build::build()
}

/// OAuth 클라이언트 ID·secret을 실행 파일에 넣는다 (docs/DECISIONS.md: 설치형 앱의 secret은 비밀로 취급되지 않음).
///
/// 값은 환경 변수 `GOOGLE_CLIENT_ID`/`GOOGLE_CLIENT_SECRET`이 있으면 그걸 쓰고,
/// 없으면 저장소 루트의 `.env`에서 읽는다. git worktree(`.claude/worktrees/...`)에서 빌드할 때도
/// 원래 프로젝트 폴더의 `.env`를 찾도록, 저장소 루트에서 위로 올라가며 본 프로젝트(`.git` 폴더가 있는 곳)까지 찾는다.
/// 값이 없으면 빌드는 되지만 로그인이 "설정 안 됨"으로 막힌다.
///
/// 값 자체는 절대 출력하지 않는다.
fn embed_google_client() {
    const KEYS: [&str; 2] = ["GOOGLE_CLIENT_ID", "GOOGLE_CLIENT_SECRET"];
    for key in KEYS {
        println!("cargo:rerun-if-env-changed={key}");
    }

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let repo_root = manifest.parent().unwrap_or(&manifest).to_path_buf();
    let dotenv = find_dotenv(&repo_root);
    // 파일이 생기거나 바뀌면 다시 읽는다. 아직 없으면 저장소 루트의 `.env` 자리를 지켜본다.
    let watch = dotenv.clone().unwrap_or_else(|| repo_root.join(".env"));
    println!("cargo:rerun-if-changed={}", watch.display());

    let file_values = dotenv.as_deref().map(parse_dotenv).unwrap_or_default();
    let mut missing = Vec::new();
    for key in KEYS {
        let value = env::var(key)
            .ok()
            .filter(|v| !v.trim().is_empty())
            .or_else(|| file_values.get(key).cloned())
            .unwrap_or_default();
        if value.is_empty() {
            missing.push(key);
        }
        println!("cargo:rustc-env=TASKDOCK_{key}={}", value.trim());
    }
    if !missing.is_empty() {
        println!(
            "cargo:warning=.env에 {} 값이 없습니다. 로그인 기능이 꺼진 채로 빌드됩니다 (docs/SETUP.md 2번).",
            missing.join(", ")
        );
    }
}

fn find_dotenv(repo_root: &Path) -> Option<PathBuf> {
    let mut dir = Some(repo_root);
    while let Some(d) = dir {
        let candidate = d.join(".env");
        if candidate.is_file() {
            return Some(candidate);
        }
        // 본 프로젝트 폴더(.git이 폴더인 곳)에서 멈춘다. worktree의 .git은 파일이다.
        if d.join(".git").is_dir() {
            return None;
        }
        dir = d.parent();
    }
    None
}

fn parse_dotenv(path: &Path) -> HashMap<String, String> {
    let Ok(text) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                return None;
            }
            let (k, v) = line.split_once('=')?;
            let v = v.trim();
            let v = v
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .or_else(|| v.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
                .unwrap_or(v);
            Some((k.trim().to_string(), v.to_string()))
        })
        .collect()
}
