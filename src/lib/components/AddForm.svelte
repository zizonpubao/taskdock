<script lang="ts">
  import Icon from "./Icon.svelte";
  import { desktop } from "$lib/api.svelte";
  import { addDays, dueLabel } from "$lib/dates";
  import { ko } from "$lib/strings";
  import { store } from "$lib/tasks.svelte";

  let { today }: { today: string } = $props();

  let title = $state("");
  let notes = $state("");
  let due = $state("");
  let expanded = $state(false);
  let form: HTMLFormElement;
  let titleInput: HTMLInputElement;

  const tomorrow = $derived(addDays(today, 1));
  const otherDay = $derived(due !== "" && due !== today && due !== tomorrow);

  // 위젯 창은 평소 WS_EX_NOACTIVATE라 키보드 포커스를 못 받는다 (ROADMAP 1단계).
  // 입력 칸을 누를 때만 풀고, 포커스가 이 폼을 완전히 벗어나면 다시 건다.
  async function beginInput(event: PointerEvent) {
    const el = event.currentTarget as HTMLElement;
    expanded = true;
    await desktop.inputMode(true);
    el.focus();
  }

  function endInput(event: FocusEvent) {
    const next = event.relatedTarget as Node | null;
    if (next && form.contains(next)) return;
    // 쓰다 만 내용은 남겨 두고, 비어 있으면 접는다.
    if (!title.trim() && !notes.trim()) reset();
    void desktop.inputMode(false);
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
    if (form.contains(document.activeElement)) titleInput.focus();
  }

  // 버튼을 눌러도 글을 쓰던 칸의 포커스를 빼앗지 않게 한다.
  const keepFocus = (e: MouseEvent) => e.preventDefault();
  const setDue = (value: string) => (due = due === value ? "" : value);
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Esc로 닫기) -->
<form
  bind:this={form}
  class:expanded
  onsubmit={submit}
  onfocusout={endInput}
  onkeydown={(e) => e.key === "Escape" && !e.isComposing && close()}
>
  <div class="line">
    <span class="plus"><Icon name="plus" size={10} /></span>
    <input
      bind:this={titleInput}
      bind:value={title}
      class="title"
      placeholder={ko.add.title}
      aria-label={ko.add.title}
      autocomplete="off"
      spellcheck="false"
      maxlength="1023"
      onpointerdown={beginInput}
    />
  </div>

  {#if expanded}
    <textarea
      bind:value={notes}
      rows="2"
      placeholder={ko.add.notes}
      aria-label={ko.add.notes}
      spellcheck="false"
      maxlength="8191"
      onpointerdown={beginInput}
    ></textarea>
    <div class="line" role="group" aria-label={ko.add.due}>
      {#each [today, tomorrow] as day (day)}
        <button
          type="button"
          class="chip"
          aria-pressed={due === day}
          onmousedown={keepFocus}
          onclick={() => setDue(day)}>{dueLabel(day, today)}</button
        >
      {/each}
      <input
        type="date"
        class="chip"
        class:on={otherDay}
        class:blank={!due}
        bind:value={due}
        title={ko.add.due}
        aria-label={ko.add.due}
        onpointerdown={beginInput}
      />
    </div>
    <div class="line end">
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

  .line {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .plus {
    color: var(--lamp);
  }

  input,
  textarea {
    box-sizing: border-box;
    min-width: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    outline: none;
    user-select: text;
  }

  ::placeholder {
    color: var(--muted);
    opacity: 1;
  }

  .title {
    flex: 1;
    height: 36px;
    padding: 0 2px;
  }

  textarea {
    display: block;
    width: 100%;
    margin: 0 0 8px;
    padding: 6px 8px;
    border-radius: 6px;
    background: rgb(255 255 255 / 0.07);
    font-size: 13px;
    line-height: 1.45;
    resize: none;
  }

  .chip {
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--line);
    border-radius: 6px;
    font-size: 12px;
  }

  input.chip {
    flex: 1;
    color-scheme: dark;
  }

  input.blank:not(:focus) {
    color: var(--muted);
  }

  .chip:hover {
    background: rgb(255 255 255 / 0.1);
  }

  .chip[aria-pressed="true"],
  .chip.on {
    border-color: var(--lamp);
    color: var(--lamp);
  }

  .end {
    justify-content: flex-end;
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
