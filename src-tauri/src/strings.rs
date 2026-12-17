//! Rust 쪽에서 사용자에게 보여 주는 문구 (프런트 문구는 `src/lib/strings.ts`).
//! 나중에 다국어로 뺄 때 이 파일과 strings.ts만 보면 되게 한곳에 모은다.

/// 트레이 메뉴.
pub const TRAY_TIP: &str = "TaskDock";
pub const TRAY_TIP_DEV: &str = "TaskDock (개발용)";
pub const TRAY_SHOW: &str = "위젯 보이기";
pub const TRAY_HIDE: &str = "위젯 숨기기";
pub const TRAY_ON_TOP: &str = "항상 위에 표시";
pub const TRAY_DOCK: &str = "캘린더 옆에 붙이기";
pub const TRAY_AUTOSTART: &str = "Windows 시작 시 자동 실행";
pub const TRAY_LOGS: &str = "로그 폴더 열기";
pub const TRAY_QUIT: &str = "종료";

/// 로그인 후 브라우저 탭에 보이는 안내.
pub const LOGIN_DONE_TITLE: &str = "TaskDock 로그인 완료";
pub const LOGIN_DONE_BODY: &str = "이 탭을 닫고 위젯으로 돌아가세요.";
pub const LOGIN_FAILED_TITLE: &str = "TaskDock 로그인 실패";
pub const LOGIN_FAILED_BODY: &str = "로그인이 취소되었거나 실패했습니다. 이 탭을 닫고 위젯에서 다시 시도하세요.";
