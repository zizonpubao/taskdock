import { desktop } from "./api.svelte";

/**
 * 폼의 focusout에서 부른다. 포커스가 폼을 벗어났으면 true.
 * 다른 폼의 입력 칸으로 옮겨 간 것이면 그쪽이 이미 켠 입력 모드를 끄지 않는다.
 */
export function leaveInput(event: FocusEvent): boolean {
  const form = event.currentTarget as HTMLElement;
  const next = event.relatedTarget as Element | null;
  if (next && form.contains(next)) return false;
  if (!next?.matches("input, textarea")) void desktop.inputMode(false);
  return true;
}
