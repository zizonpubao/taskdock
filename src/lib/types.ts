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
  /** 다른 곳에서 배정된 할 일이면 그 종류. 지우면 배정한 쪽의 할 일까지 지워진다. */
  assigned: Assigned | null;
};
export type Assigned = "document" | "space" | "other";

export type NewTask = { title: string; notes: string | null; due: string | null };
/** 고친 항목만. 빈 글이면 그 항목을 지운다(제목은 비울 수 없다). */
export type TaskChanges = Partial<Record<"title" | "notes" | "due", string>>;

/** dock은 "캘린더 옆에 붙이기"가 켜졌는지, docked는 지금 실제로 붙어 있는지, apart는 끌어서 떼어 둔 상태인지.
 *  autostart가 null이면 이 빌드에서는 켤 수 없음 (개발 빌드). */
export type WidgetState = {
  visible: boolean;
  always_on_top: boolean;
  dock: boolean;
  docked: boolean;
  apart: boolean;
  autostart: boolean | null;
};

/** 로그 파일에 남길 수 있는 화면 쪽 일 (src-tauri/src/logfile.rs의 UiEvent). 할 일 내용은 넣을 수 없다. */
export type UiEvent = { kind: "loaded" | "add_found" } | { kind: "error"; name: string; at: string };

export type PinMethod = "owner" | "parent" | "bottom";
export type PinStatus = {
  requested: PinMethod | null;
  active: PinMethod | null;
  layout: string | null;
  failures: string[];
  input_mode: boolean;
};
