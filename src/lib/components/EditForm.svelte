<script lang="ts">
  // 할 일 줄 자리에 펼쳐지는 편집 칸. 적던 글은 store가 들고 있어서 새로고침이 끼어도 남는다.
  import { onMount } from "svelte";
  import TaskFields from "./TaskFields.svelte";
  import { desktop } from "$lib/api.svelte";
  import { leaveInput } from "$lib/focus";
  import { ko } from "$lib/strings";
  import { isDirty, store, type Editor } from "$lib/tasks.svelte";
  import type { Task } from "$lib/types";

  let { editor, task, today }: { editor: Editor; task: Task; today: string } = $props();

  let titleInput = $state<HTMLInputElement>();
  const id = $derived(task.id);
  const children = $derived(store.childCount(id));
  const assigned = $derived(store.assignedIn(task));
  // 배정된 할 일은 지우면 남의 문서에서도 사라지므로 한 번 더 눌러야 지운다.
  let confirmRemove = $state(false);
  const noTitle = $derived(!editor.title.trim() && editor.base.title.trim() !== "");

  onMount(() => {
    if (store.takeFresh(id)) void focus();
    // 포커스를 가진 채 사라지면 focusout이 오지 않을 수 있다.
    const input = titleInput;
    return () => {
      if (input?.form?.contains(document.activeElement)) void desktop.inputMode(false);
    };
  });

  async function focus() {
    await desktop.inputMode(true);
    titleInput?.focus();
    titleInput?.setSelectionRange(editor.title.length, editor.title.length);
    // 아래쪽 줄이면 저장 버튼까지 보이게 한다.
    titleInput?.form?.scrollIntoView({ block: "nearest" });
  }

  function endInput(event: FocusEvent) {
    // 다른 창으로 가면서 벗어났고 고친 것이 없으면 접는다.
    // 위젯 안을 눌렀을 때는 접지 않는다. 누르는 사이 줄이 밀려 올라가 엉뚱한 곳이 눌린다.
    if (leaveInput(event) && !document.hasFocus() && !isDirty(editor)) store.closeEditor(id);
  }

  function submit(event: Event) {
    event.preventDefault();
    if (!noTitle) store.saveEditor(id);
  }

  function remove() {
    if (assigned && !confirmRemove) confirmRemove = true;
    else store.remove(task);
  }

  const keepFocus = (e: MouseEvent) => e.preventDefault();
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Esc로 닫기) -->
<form
  onsubmit={submit}
  onfocusout={endInput}
  onkeydown={(e) => e.key === "Escape" && !e.isComposing && store.closeEditor(id)}
>
  <TaskFields
    bind:title={() => editor.title, (v) => store.write(id, "title", v)}
    bind:notes={() => editor.notes, (v) => store.write(id, "notes", v)}
    bind:due={() => editor.due, (v) => store.write(id, "due", v)}
    bind:titleInput
    {today}
    titleLabel={ko.edit.title}
    withNotes={task.assigned !== "document"}
  />
  {#if editor.gone || editor.conflict}
    <p class="warn" role="status">{editor.gone ? ko.edit.gone : ko.edit.changed}</p>
  {/if}
  {#if confirmRemove && assigned && !editor.gone}
    <p class="warn" role="alert">{ko.edit.assignedWarning[assigned]}</p>
  {/if}
  <div class="actions">
    {#if !editor.gone}
      <button type="button" class="remove" onmousedown={keepFocus} onclick={remove}>
        {confirmRemove && assigned ? ko.edit.removeAssigned : children ? ko.edit.removeWith(children) : ko.edit.remove}
      </button>
    {/if}
    <span></span>
    <button type="button" class="plain" onmousedown={keepFocus} onclick={() => store.closeEditor(id)}>
      {ko.edit.cancel}
    </button>
    <button type="submit" class="primary" disabled={noTitle} onmousedown={keepFocus}>
      {editor.gone ? ko.edit.saveAsNew : ko.edit.save}
    </button>
  </div>
</form>

<style>
  form {
    flex: 1;
    min-width: 0;
    margin: 0 0 6px;
    padding: 0 8px 8px;
    border: 1px solid rgb(255 207 130 / 0.55);
    border-radius: 10px;
    background: rgb(6 12 20 / 0.78);
  }

  .warn {
    margin: 8px 0 0;
    font-size: 12px;
    line-height: 1.45;
    word-break: keep-all;
    color: var(--lamp);
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-top: 10px;
  }

  .actions span {
    flex: 1;
  }

  .actions button {
    height: 30px;
    padding: 0 12px;
    border-radius: 6px;
    font-size: 13px;
  }

  .actions .remove {
    margin-left: -6px;
    padding: 0 8px;
    color: var(--late);
  }

  .plain:hover,
  .remove:hover {
    background: rgb(255 255 255 / 0.1);
  }

  .primary {
    background: var(--lamp);
    color: #2b1c08;
    font-weight: 700;
  }

  .primary:not(:disabled):hover {
    background: #ffdf9f;
  }

  .primary:disabled {
    opacity: 0.45;
  }
</style>
