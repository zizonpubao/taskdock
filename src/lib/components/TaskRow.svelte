<script lang="ts">
  import EditForm from "./EditForm.svelte";
  import Icon from "./Icon.svelte";
  import { dueLabel } from "$lib/dates";
  import { ko } from "$lib/strings";
  import { store } from "$lib/tasks.svelte";
  import type { NewTask, Task } from "$lib/types";

  // Task가 아니라 NewTask면 아직 서버에 저장되지 않은 새 할 일이다. 저장될 때까지는 체크할 수 없다.
  let {
    task,
    today,
    child = false,
  }: { task: Task | NewTask; today: string; child?: boolean } = $props();

  const saved = $derived("id" in task ? task : null);
  const completed = $derived(saved?.completed ?? false);
  const title = $derived(task.title || ko.tasks.untitled);
  const late = $derived(!completed && task.due !== null && task.due < today);
  const editor = $derived(saved && store.editors[saved.id]);
  let openNotes = $state(false);
</script>

<div class="row" class:child class:completed class:saving={!saved}>
  <button
    class="box"
    role="checkbox"
    aria-checked={completed}
    aria-label={completed ? ko.tasks.uncheck(title) : ko.tasks.check(title)}
    disabled={!saved || editor?.gone}
    onclick={() => saved && store.toggle(saved)}
  >
    <span>{#if completed}<Icon name="check" size={12} />{/if}</span>
  </button>
  {#if saved && editor}
    <EditForm {editor} task={saved} {today} />
  {:else}
    <div class="body">
      {#if saved}
        <button class="title" aria-label={ko.edit.open(title)} onclick={() => store.edit(saved)}>{title}</button>
      {:else}
        <p class="title">{title}</p>
      {/if}
      {#if task.notes}
        <button class="notes" class:open={openNotes} onclick={() => (openNotes = !openNotes)}>{task.notes}</button>
      {/if}
      {#if saved?.assigned}<p class="from">{ko.edit.assigned[saved.assigned]}</p>{/if}
      {#if task.due && !completed}
        {@const label = dueLabel(task.due, today)}
        <p class="due" class:late class:today={task.due === today}>
          {late ? ko.tasks.overdue(label) : ko.tasks.due(label)}
        </p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .row {
    display: flex;
    align-items: flex-start;
    padding: 2px 10px 2px 4px;
    border-radius: 8px;
  }

  .row:hover {
    background: rgb(255 255 255 / 0.06);
  }

  .child {
    margin-left: 24px;
  }

  .saving {
    opacity: 0.6;
  }

  .box {
    flex: none;
    display: grid;
    place-items: center;
    width: 32px;
    height: 30px;
  }

  /* 모서리 한 점이 빠진 도트 네모. */
  .box span {
    display: grid;
    place-items: center;
    width: 12px;
    height: 12px;
    border: 2px solid var(--tint);
    clip-path: polygon(
      2px 0, calc(100% - 2px) 0, calc(100% - 2px) 2px, 100% 2px,
      100% calc(100% - 2px), calc(100% - 2px) calc(100% - 2px), calc(100% - 2px) 100%, 2px 100%,
      2px calc(100% - 2px), 0 calc(100% - 2px), 0 2px, 2px 2px
    );
  }

  .box:not(:disabled):hover span {
    border-color: var(--lamp);
    background: rgb(255 207 130 / 0.18);
  }

  .completed .box span {
    border-color: var(--done);
    background: var(--done);
    color: #0b1218;
  }

  .body {
    flex: 1;
    min-width: 0;
    padding: 5px 0 4px;
    line-height: 1.45;
  }

  p {
    margin: 0;
  }

  .title {
    overflow-wrap: anywhere;
  }

  button.title {
    display: block;
    width: 100%;
    text-align: left;
  }

  .completed .title {
    color: var(--muted);
    text-decoration: line-through;
  }

  .notes {
    display: -webkit-box;
    width: 100%;
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    color: var(--muted);
    font-size: 12px;
    text-align: left;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .notes.open {
    display: block;
  }

  .from {
    font-size: 12px;
    color: var(--muted);
  }

  .due {
    font-size: 12px;
    color: var(--soft);
  }

  .due.today {
    color: var(--lamp);
  }

  .due.late {
    color: var(--late);
  }
</style>
