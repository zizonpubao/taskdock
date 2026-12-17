<script lang="ts">
  // 제목·메모·마감일 칸. 추가 폼과 편집 칸이 함께 쓴다.
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import { desktop } from "$lib/api.svelte";
  import { addDays, dueLabel } from "$lib/dates";
  import { ko } from "$lib/strings";

  let {
    title = $bindable(),
    notes = $bindable(),
    due = $bindable(),
    titleInput = $bindable(),
    today,
    titleLabel,
    expanded = true,
    withNotes = true,
    onbegin,
    icon,
  }: {
    title: string;
    notes: string;
    due: string;
    titleInput?: HTMLInputElement;
    today: string;
    titleLabel: string;
    expanded?: boolean;
    withNotes?: boolean;
    onbegin?: () => void;
    icon?: Snippet;
  } = $props();

  const tomorrow = $derived(addDays(today, 1));
  const otherDay = $derived(due !== "" && due !== today && due !== tomorrow);

  // 위젯 창은 평소 WS_EX_NOACTIVATE라 키보드 포커스를 못 받는다 (ROADMAP 1단계).
  // 입력 칸을 누를 때만 풀고, 다시 거는 것은 폼이 한다 (focus.ts의 leaveInput).
  async function beginInput(event: PointerEvent) {
    const el = event.currentTarget as HTMLElement;
    onbegin?.();
    await desktop.inputMode(true);
    el.focus();
  }

  // 버튼을 눌러도 글을 쓰던 칸의 포커스를 빼앗지 않게 한다.
  const keepFocus = (e: MouseEvent) => e.preventDefault();
  const setDue = (value: string) => (due = due === value ? "" : value);
</script>

<div class="line">
  {@render icon?.()}
  <input
    bind:this={titleInput}
    bind:value={title}
    class="title"
    placeholder={titleLabel}
    aria-label={titleLabel}
    autocomplete="off"
    spellcheck="false"
    maxlength="1023"
    onpointerdown={beginInput}
  />
</div>

{#if expanded}
  {#if withNotes}
    <textarea
      bind:value={notes}
      rows="2"
      placeholder={ko.add.notes}
      aria-label={ko.add.notes}
      spellcheck="false"
      maxlength="8191"
      onpointerdown={beginInput}
    ></textarea>
  {/if}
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
    {#if due}
      <button
        type="button"
        class="clear"
        title={ko.add.clearDue}
        aria-label={ko.add.clearDue}
        onmousedown={keepFocus}
        onclick={() => (due = "")}
      >
        <Icon name="close" size={8} />
      </button>
    {/if}
  </div>
{/if}

<style>
  .line {
    display: flex;
    align-items: center;
    gap: 6px;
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
    field-sizing: content;
    min-height: 50px;
    max-height: 160px;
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

  .clear {
    display: grid;
    flex: none;
    place-items: center;
    width: 22px;
    height: 28px;
    margin: 0 -4px;
    border-radius: 6px;
    color: var(--muted);
  }

  .clear:hover {
    background: rgb(255 255 255 / 0.1);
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
</style>
