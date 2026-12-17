// Rust 명령이 주고받는 모양 (src-tauri/src/google, src-tauri/src/desktop과 같게 유지).

export type AuthState = "signed_out" | "signing_in" | "signed_in";
export type GoogleError = { code: string; detail: string | null };
export type AuthStatus = { state: AuthState; configured: boolean; error: GoogleError | null };

export type TaskList = { id: string; title: string; updated: string | null };
/** due는 "YYYY-MM-DD", 시각(completed_at·updated)은 RFC3339(UTC). */
export type Task = {
  id: string;
  title: string;
  notes: string | null;
  due: string | null;
  completed: boolean;
  completed_at: string | null;
  parent: string | null;
  position: string;
  updated: string | null;
  hidden: boolean;
  deleted: boolean;
};

export type NewTask = { title: string; notes: string | null; due: string | null };

/** dock은 "캘린더 옆에 붙이기"가 켜졌는지, docked는 지금 실제로 붙어 있는지.
 *  autostart가 null이면 이 빌드에서는 켤 수 없음 (개발 빌드). */
export type WidgetState = {
  visible: boolean;
  always_on_top: boolean;
  dock: boolean;
  docked: boolean;
  autostart: boolean | null;
};

export type PinMethod = "owner" | "parent" | "bottom";
export type PinStatus = {
  requested: PinMethod | null;
  active: PinMethod | null;
  layout: string | null;
  failures: string[];
  input_mode: boolean;
};
