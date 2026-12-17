// 잡지 못한 화면 오류를 로그 파일에 남긴다. 배포 빌드에는 콘솔이 없어서 이것 말고는 알 길이 없다.
// 오류 메시지에는 할 일 내용이 들어갈 수 있으므로 이름과 코드 위치만 보낸다.
import type { HandleClientError } from "@sveltejs/kit";
import { logUi } from "$lib/api.svelte";

/** 같은 오류가 계속 나도 앞선 기록을 밀어내지 않게. */
let left = 20;

function report(error: unknown) {
  if (left-- <= 0) return;
  const e = error as { name?: unknown; code?: unknown; stack?: unknown } | null;
  const at = /\n\s+at .*?([\w.-]+\.\w+(?:\?[^\s:]*)?:\d+:\d+)/.exec(String(e?.stack ?? ""))?.[1];
  logUi({ kind: "error", name: String(e?.code ?? e?.name ?? typeof error), at: at ?? "?" });
}

window.addEventListener("error", (e) => report(e.error));
window.addEventListener("unhandledrejection", (e) => report(e.reason));

export const handleError: HandleClientError = ({ error }) => {
  console.error(error);
  report(error);
};
