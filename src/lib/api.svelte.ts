// Rust 명령 호출을 한곳에 모은다. 토큰은 Rust 밖으로 나오지 않는다.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  AuthStatus,
  NewTask,
  PinMethod,
  PinStatus,
  Task,
  TaskChanges,
  TaskList,
  UiEvent,
  WidgetState,
} from "./types";

/** 개발 빌드 전용 스위치 (개발 도구 칸에서 켠다). 배포 빌드에서는 쓰이지 않는다. */
export const devFlags = $state({
  demo: false,
  failWrites: false,
  /** 모든 요청이 네트워크 오류가 난다. */
  offline: false,
  /** 저장은 서버에 들어가지만 응답을 못 받은 것처럼 된다. */
  loseReply: false,
});

const WRITES = ["tasks_add", "tasks_set_completed", "tasks_update", "tasks_delete"];

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (import.meta.env.DEV) {
    const { demoCall, isTauri } = await import("./demo");
    const write = WRITES.includes(cmd);
    const send = () =>
      devFlags.demo || !isTauri ? demoCall<T>(cmd, args ?? {}) : invoke<T>(cmd, args);
    const lost = write && devFlags.loseReply;
    if (lost) await send();
    if (lost || (write && devFlags.failWrites) || (cmd.startsWith("tasks_") && devFlags.offline)) {
      await new Promise((r) => setTimeout(r, 900));
      throw { code: "network", detail: "dev: forced failure" };
    }
    return send();
  }
  return invoke<T>(cmd, args);
}

export const auth = {
  status: () => call<AuthStatus>("auth_status"),
  login: () => call<AuthStatus>("auth_login"),
  cancel: () => call<void>("auth_cancel"),
  logout: () => call<AuthStatus>("auth_logout"),
  verify: () => call<{ task_lists: number }>("auth_verify"),
  tamper: (mode: "expire" | "corrupt") => call<void>("auth_debug_tamper", { mode }),
};

export const tasks = {
  lists: () => call<TaskList[]>("tasks_lists"),
  // 완료 항목은 숨김도 함께 받아야 빠지지 않는다 (폰/웹에서 완료한 항목은 숨김인 경우가 많다).
  list: (listId: string) =>
    call<Task[]>("tasks_list", { listId, showCompleted: true, showHidden: true }),
  /** since(RFC3339) 이후 바뀐 것만. 지워진 것은 deleted로 온다. */
  changes: (listId: string, since: string) =>
    call<Task[]>("tasks_list", {
      listId,
      showCompleted: true,
      showHidden: true,
      showDeleted: true,
      updatedMin: since,
    }),
  add: (listId: string, t: NewTask) => call<Task>("tasks_add", { listId, ...t }),
  setCompleted: (listId: string, taskId: string, completed: boolean) =>
    call<Task>("tasks_set_completed", { listId, taskId, completed }),
  /** 이미 지워진 할 일이면 deleted가 켜진 채로 온다. */
  update: (listId: string, taskId: string, changes: TaskChanges) =>
    call<Task>("tasks_update", { listId, taskId, ...changes }),
  /** 하위 할 일도 서버에서 함께 지워진다. */
  remove: (listId: string, taskId: string) => call<void>("tasks_delete", { listId, taskId }),
};

export const desktop = {
  status: () => call<PinStatus | null>("desktop_status"),
  setMethod: (method: PinMethod | null) =>
    call<PinStatus | null>("desktop_set_method", { method }),
  inputMode: (active: boolean) => call<void>("desktop_input_mode", { active }),
};

export const widget = {
  state: () => call<WidgetState | null>("widget_state"),
  setOnTop: (on: boolean) => call<void>("widget_set_on_top", { on }),
  setDock: (on: boolean) => call<void>("widget_set_dock", { on }),
  setAutostart: (on: boolean) => call<void>("widget_set_autostart", { on }),
  hide: () => call<void>("widget_hide"),
  /** height는 CSS 픽셀. done이면 이 크기를 기억한다. */
  resize: (height: number, done: boolean) => call<void>("widget_resize", { height, done }),
};

/** 로그 파일에 한 줄 남긴다. 남기지 못해도 화면에는 영향이 없다. */
export const logUi = (event: UiEvent) => void call<void>("log_ui", { event }).catch(() => {});

/** Rust 이벤트 구독. 돌려준 함수를 부르면 해제된다. */
export function on<T>(
  event: "auth-status" | "desktop-status" | "power" | "widget-state",
  fn: (payload: T) => void,
) {
  if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) return () => {};
  const un = listen<T>(event, (e) => fn(e.payload));
  return () => void un.then((f) => f());
}
