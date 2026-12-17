<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { prefersReducedMotion } from "svelte/motion";
  import AddForm from "./AddForm.svelte";
  import Icon from "./Icon.svelte";
  import TaskRow from "./TaskRow.svelte";
  import { errorText } from "$lib/errors";
  import { ko } from "$lib/strings";
  import { store, type Notice } from "$lib/tasks.svelte";

  let { today }: { today: string } = $props();

  const PAGE = 30; // 완료 항목은 수백 개일 수 있어 나눠서 그린다.
  const DONE_KEY = "taskdock.showDone";
  let showDone = $state(localStorage.getItem(DONE_KEY) === "1");
  let limit = $state(PAGE);
  /** 줄이 자리를 옮길 때 미끄러지게 한다. svelte의 flip은 높이도 늘려서 편집 칸이 찌그러져 펼쳐진다. */
  function slide(_: Element, { from, to }: { from: DOMRect; to: DOMRect }) {
    const dy = from.top - to.top;
    return {
      duration: prefersReducedMotion.current ? 0 : 180,
      easing: cubicOut,
      css: (_t: number, u: number) => `transform: translateY(${u * dy}px)`,
    };
  }
  // 상위가 같은 칸에 있을 때만 들여쓴다.
  const openIds = $derived(new Set(store.open.map((t) => t.id)));

  $effect(() => {
    void store.listId;
    limit = PAGE;
  });

  function toggleDone() {
    showDone = !showDone;
    localStorage.setItem(DONE_KEY, showDone ? "1" : "0");
  }

  const noticeText = ({ kind, title }: Notice) =>
    ({
      complete: ko.notice.completeFailed,
      uncomplete: ko.notice.uncompleteFailed,
      remove: ko.notice.removeFailed,
    })[kind](title || ko.tasks.untitled);
</script>

{#if store.listId}<AddForm {today} />{/if}

<div class="messages" aria-live="polite">
  {#each store.failedDrafts as d (d.key)}
    <div class="message">
      <p><b>{ko.add.failed}: {d.title}</b><br />{d.error && errorText(d.error)}</p>
      <button onclick={() => store.retry(d)}>{ko.tasks.retry}</button>
      <button onclick={() => store.discard(d)}>{ko.add.discard}</button>
    </div>
  {/each}
  {#each store.failedEdits as e (e.id)}
    {@const gone = e.error?.code === "gone"}
    <div class="message">
      <p><b>{ko.edit.failed}: {e.task.title || ko.tasks.untitled}</b><br />{e.error && errorText(e.error)}</p>
      <button onclick={() => store.retryEdit(e)}>{gone ? ko.edit.saveAsNew : ko.tasks.retry}</button>
      <button onclick={() => store.discardEdit(e)}>{ko.edit.discard}</button>
    </div>
  {/each}
  {#each store.undoable as r (r.id)}
    <div class="message calm">
      <p>
        <b>{ko.edit.removed}: {r.title || ko.tasks.untitled}</b>
        {#if r.children}<br />{ko.edit.removedWith(r.children)}{/if}
      </p>
      <button onclick={() => store.undoRemove(r)}>{ko.edit.undo}</button>
    </div>
  {/each}
  {#if store.notice}
    {@const n = store.notice}
    <div class="message">
      <p>
        <b>{noticeText(n)}</b>
        <br />{errorText(n.error)}
      </p>
      <button class="x" aria-label={ko.notice.dismiss} title={ko.notice.dismiss} onclick={() => (store.notice = null)}>
        <Icon name="close" size={9} />
      </button>
    </div>
  {/if}
  {#if store.loadError}
    <div class="message">
      <p title={store.loadError.detail}><b>{ko.tasks.loadFailed}</b><br />{errorText(store.loadError)}</p>
      <button onclick={store.refresh}>{ko.tasks.retry}</button>
    </div>
  {/if}
</div>

<div class="scroll">
  {#if store.ready}
    <ul>
      {#each store.pendingDrafts as d (d.key)}
        <li><TaskRow task={d} {today} /></li>
      {/each}
      {#each store.open as t (t.id)}
        <li animate:slide>
          <TaskRow task={t} {today} child={t.parent !== null && openIds.has(t.parent)} />
        </li>
      {/each}
    </ul>
    {#if !store.open.length && !store.pendingDrafts.length}
      <p class="empty">{ko.tasks.empty}</p>
    {/if}
    {#if store.done.length}
      <button class="fold" aria-expanded={showDone} onclick={toggleDone}>
        <span class:turned={!showDone}><Icon name="chevron" size={9} /></span>
        {ko.tasks.completed(store.done.length)}
      </button>
      {#if showDone}
        <ul>
          {#each store.done.slice(0, limit) as t (t.id)}
            <li><TaskRow task={t} {today} /></li>
          {/each}
        </ul>
        {#if store.done.length > limit}
          <button class="fold" onclick={() => (limit += PAGE)}>
            {ko.tasks.more(Math.min(PAGE, store.done.length - limit))}
          </button>
        {/if}
      {/if}
    {/if}
  {:else if store.loading}
    <ul class="skeleton" aria-hidden="true">
      {#each [70, 48, 84, 60] as w (w)}<li><i></i><b style:width="{w}%"></b></li>{/each}
    </ul>
  {:else if store.loaded && !store.lists.length}
    <p class="empty">{ko.tasks.noLists}</p>
  {/if}
</div>

<style>
  .messages {
    flex: none;
    max-height: 40%;
    overflow-y: auto;
  }

  .message {
    display: flex;
    align-items: center;
    gap: 4px;
    margin: 0 10px 6px;
    padding: 8px 8px 8px 12px;
    border: 1px solid rgb(255 154 122 / 0.5);
    border-radius: 10px;
    background: rgb(62 26 22 / 0.92);
    font-size: 12px;
    line-height: 1.45;
  }

  .calm {
    border-color: var(--line);
    background: rgb(6 12 20 / 0.82);
  }

  .message p {
    flex: 1;
    min-width: 0;
    margin: 0;
    word-break: keep-all;
    overflow-wrap: anywhere;
  }

  .message button {
    flex: none;
    padding: 5px 8px;
    border-radius: 6px;
    color: var(--lamp);
  }

  .message button:hover {
    background: rgb(255 255 255 / 0.12);
  }

  .message .x {
    padding: 8px;
    color: inherit;
  }

  .scroll {
    flex: 1;
    min-height: 0;
    padding: 2px 6px 12px;
    overflow-y: auto;
    scrollbar-width: thin;
    scrollbar-color: rgb(255 255 255 / 0.28) transparent;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .empty {
    margin: 22px 20px;
    text-align: center;
    word-break: keep-all;
    color: var(--muted);
  }

  .fold {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 6px 0 2px;
    padding: 6px 10px;
    border-radius: 8px;
    font-size: 12px;
    color: var(--soft);
  }

  .fold:hover {
    background: rgb(255 255 255 / 0.08);
  }

  .turned {
    transform: rotate(-90deg);
  }

  .skeleton li {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 34px;
    padding: 0 12px;
  }

  .skeleton i,
  .skeleton b {
    height: 12px;
    background: rgb(255 255 255 / 0.1);
  }

  .skeleton i {
    width: 14px;
    height: 14px;
  }
</style>
