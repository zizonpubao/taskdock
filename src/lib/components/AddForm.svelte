<script lang="ts">
  import Icon from "./Icon.svelte";
  import TaskFields from "./TaskFields.svelte";
  import { leaveInput } from "$lib/focus";
  import { ko } from "$lib/strings";
  import { store } from "$lib/tasks.svelte";

  let { today }: { today: string } = $props();

  let title = $state("");
  let notes = $state("");
  let due = $state("");
  let expanded = $state(false);
  let form: HTMLFormElement;
  let titleInput = $state<HTMLInputElement>();

  function endInput(event: FocusEvent) {
    // 쓰다 만 내용은 남겨 두고, 비어 있으면 접는다.
    if (leaveInput(event) && !title.trim() && !notes.trim()) reset();
  }

  function reset() {
    title = notes = due = "";
    expanded = false;
  }

  function close() {
    reset();
    const el = document.activeElement as HTMLElement | null;
    if (el && form.contains(el)) el.blur();
  }

  function submit(event: Event) {
    event.preventDefault();
    const t = title.trim();
    if (!t) return;
    store.add({ title: t, notes: notes.trim() || null, due: due || null });
    // 이어서 더 적을 수 있게 칸은 열어 둔다.
    title = notes = due = "";
    if (form.contains(document.activeElement)) titleInput?.focus();
  }

  // 버튼을 눌러도 글을 쓰던 칸의 포커스를 빼앗지 않게 한다.
  const keepFocus = (e: MouseEvent) => e.preventDefault();
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Esc로 닫기) -->
<form
  bind:this={form}
  class:expanded
  onsubmit={submit}
  onfocusout={endInput}
  onkeydown={(e) => e.key === "Escape" && !e.isComposing && close()}
>
  <TaskFields
    bind:title
    bind:notes
    bind:due
    bind:titleInput
    {today}
    titleLabel={ko.add.title}
    {expanded}
    onbegin={() => (expanded = true)}
  >
    {#snippet icon()}<span class="plus"><Icon name="plus" size={10} /></span>{/snippet}
  </TaskFields>

  {#if expanded}
    <div class="actions">
      <button type="button" class="plain" onmousedown={keepFocus} onclick={close}>{ko.add.cancel}</button>
      <button type="submit" class="primary" disabled={!title.trim()} onmousedown={keepFocus}>{ko.add.submit}</button>
    </div>
  {/if}
</form>

<style>
  form {
    flex: none;
    margin: 0 10px 6px;
    padding: 0 10px;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: rgb(6 12 20 / 0.55);
  }

  form.expanded {
    padding-bottom: 10px;
    border-color: rgb(255 207 130 / 0.55);
    background: rgb(6 12 20 / 0.78);
  }

  .plus {
    color: var(--lamp);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
    margin-top: 10px;
  }

  .plain,
  .primary {
    height: 30px;
    padding: 0 14px;
    border-radius: 6px;
    font-size: 13px;
  }

  .plain:hover {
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
