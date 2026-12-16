<script lang="ts">
  // 검증용 최소 화면. 1단계: 반투명 카드·드래그·입력창·고정 방식 전환, 2단계: 계정 연결,
  // 3단계: Tasks API(목록 고르기·할 일 보기·추가·체크). 본격적인 UI는 4단계에서.
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount, untrack } from "svelte";
  import { ko } from "$lib/strings";

  type PinMethod = "owner" | "parent" | "bottom";
  type PinStatus = {
    requested: PinMethod | null;
    active: PinMethod | null;
    layout: string | null;
    failures: string[];
    input_mode: boolean;
  };

  // 2단계 검증용: 계정 연결 상태. 토큰은 받지 않는다(Rust 쪽에만 있음).
  type AuthState = "signed_out" | "signing_in" | "signed_in";
  type GoogleError = { code: string; detail: string | null };
  type AuthStatus = { state: AuthState; configured: boolean; error: GoogleError | null };

  // 3단계 검증용: Rust `google::tasks`의 Task/TaskList와 같은 모양. due는 "YYYY-MM-DD".
  type TaskList = { id: string; title: string; updated: string | null };
  type Task = {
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
  };

  let text = $state("");
  let items = $state<string[]>([]);
  let status = $state<PinStatus | null>(null);
  let auth = $state<AuthStatus | null>(null);
  let authNote = $state("");
  let authBusy = $state(false);
  const dev = import.meta.env.DEV;

  let lists = $state<TaskList[]>([]);
  let listId = $state("");
  let tasks = $state<Task[]>([]);
  let showCompleted = $state(true);
  let tasksBusy = $state(false);
  let tasksNote = $state("");
  let tasksNoteOk = $state(false);
  let newTitle = $state("");
  let newNotes = $state("");
  let newDue = $state("");
  let autoLoaded = false;
  const openTasks = $derived(tasks.filter((t) => !t.completed));
  const doneTasks = $derived(tasks.filter((t) => t.completed));

  onMount(() => {
    invoke<PinStatus | null>("desktop_status").then((s) => (status = s));
    invoke<AuthStatus>("auth_status").then((s) => (auth = s));
    const unlisten = listen<PinStatus>("desktop-status", (e) => (status = e.payload));
    const unlistenAuth = listen<AuthStatus>("auth-status", (e) => (auth = e.payload));
    return () => {
      unlisten.then((f) => f());
      unlistenAuth.then((f) => f());
    };
  });

  function errorText(e: unknown): string {
    const err = e as GoogleError | null;
    if (!err?.code) return String(e);
    if (err.code === "invalid_input" && err.detail && ko.tasksInvalidFields[err.detail]) {
      return ko.tasksInvalidFields[err.detail];
    }
    const base = ko.authErrors[err.code] ?? ko.authErrors.other;
    return err.detail ? `${base} (${err.detail})` : base;
  }

  // 상태는 auth-status 이벤트로도 갱신된다. 명령 결과는 오류 문구 표시에만 쓴다.
  async function authCall(fn: () => Promise<void>) {
    authNote = "";
    authBusy = true;
    try {
      await fn();
    } catch (e) {
      // 취소·로그아웃됨은 상태 줄(auth.error)이 이미 보여 주므로 따로 적지 않는다.
      const code = (e as GoogleError)?.code;
      if (code !== "cancelled" && code !== "signed_out") authNote = errorText(e);
    } finally {
      authBusy = false;
    }
  }

  const login = () => authCall(async () => {
    auth = await invoke<AuthStatus>("auth_login");
  });
  const cancelLogin = () => invoke("auth_cancel");
  const logout = () => authCall(async () => {
    auth = await invoke<AuthStatus>("auth_logout");
  });
  const verify = () => authCall(async () => {
    const r = await invoke<{ task_lists: number }>("auth_verify");
    authNote = ko.authVerifyOk(r.task_lists);
  });
  const tamper = (mode: "expire" | "corrupt") => authCall(async () => {
    await invoke("auth_debug_tamper", { mode });
    authNote = ko.authDebugDone;
  });

  // ---------- 3단계: Tasks ----------

  async function tasksCall(fn: () => Promise<void>) {
    tasksNote = "";
    tasksNoteOk = false;
    tasksBusy = true;
    try {
      await fn();
    } catch (e) {
      tasksNote = errorText(e);
    } finally {
      tasksBusy = false;
    }
  }

  async function fetchTasks() {
    if (!listId) {
      tasks = [];
      return;
    }
    // 완료 항목을 볼 때는 숨김도 함께: 폰/웹에서 완료한 항목은 숨김인 경우가 많다.
    tasks = await invoke<Task[]>("tasks_list", {
      listId,
      showCompleted,
      showHidden: showCompleted,
    });
  }

  const loadLists = () => tasksCall(async () => {
    lists = await invoke<TaskList[]>("tasks_lists");
    if (!lists.some((l) => l.id === listId)) listId = lists[0]?.id ?? "";
    await fetchTasks();
  });
  const reloadTasks = () => tasksCall(fetchTasks);

  const addTask = (event: Event) => {
    event.preventDefault();
    return tasksCall(async () => {
      const created = await invoke<Task>("tasks_add", {
        listId,
        title: newTitle,
        notes: newNotes || null,
        due: newDue || null,
      });
      tasks = [created, ...tasks];
      tasksNote = ko.tasksAdded(created.title);
      tasksNoteOk = true;
      newTitle = newNotes = newDue = "";
    });
  };

  const toggleTask = (task: Task, box: HTMLInputElement) => tasksCall(async () => {
    const completed = box.checked;
    try {
      const updated = await invoke<Task>("tasks_set_completed", {
        listId,
        taskId: task.id,
        completed,
      });
      tasks = tasks.map((t) => (t.id === updated.id ? updated : t));
    } catch (e) {
      // 체크박스는 이미 바뀌어 보이므로 실패하면 되돌린다. (즉시 반영 + 되돌리기는 4단계에서 제대로)
      box.checked = !completed;
      throw e;
    }
  });

  // 로그인돼 있으면 처음 한 번 목록을 불러온다.
  $effect(() => {
    if (auth?.state === "signed_in" && !autoLoaded) {
      autoLoaded = true;
      untrack(loadLists);
    }
  });

  async function setMethod(method: PinMethod | null) {
    status = await invoke<PinStatus | null>("desktop_set_method", { method });
  }

  // 위젯 창은 평소 WS_EX_NOACTIVATE라 키보드 포커스를 못 받는다.
  // 입력창을 누를 때만 해제하고, 포커스가 빠지면 다시 건다.
  async function beginInput(event: PointerEvent) {
    const el = event.currentTarget as HTMLElement;
    await invoke("desktop_input_mode", { active: true });
    el.focus();
    status = await invoke<PinStatus | null>("desktop_status");
  }

  async function endInput(event: FocusEvent) {
    // 다른 입력창으로 옮겨 가는 중이면 입력 모드를 유지한다 (끄면 새 입력창의 포커스와 경합).
    const next = event.relatedTarget as HTMLElement | null;
    if (next?.matches("input.text")) return;
    await invoke("desktop_input_mode", { active: false });
    status = await invoke<PinStatus | null>("desktop_status");
  }

  function submit(event: Event) {
    event.preventDefault();
    const t = text.trim();
    if (!t) return;
    items = [...items, t];
    text = "";
  }
</script>

<main class="card">
  <header class="drag" data-tauri-drag-region title={ko.dragHint}>
    <span data-tauri-drag-region>{ko.appName}</span>
    <span class="grip" data-tauri-drag-region>⠿</span>
  </header>

  <form onsubmit={submit}>
    <input
      class="text"
      bind:value={text}
      placeholder={ko.inputPlaceholder}
      onpointerdown={beginInput}
      onblur={endInput}
    />
  </form>

  <ul class="items">
    {#each items as item, i (i)}
      <li>{item}</li>
    {:else}
      <li class="muted">{ko.emptyList}</li>
    {/each}
  </ul>

  <details class="pin">
    <summary>{ko.pinTitle}</summary>
    <div class="buttons">
      <button class:on={status?.requested === null} onclick={() => setMethod(null)}>{ko.pinAuto}</button>
      {#each ["owner", "parent", "bottom"] as const as m (m)}
        <button class:on={status?.requested === m} onclick={() => setMethod(m)}>{ko.pinMethods[m]}</button>
      {/each}
    </div>
    <dl>
      <dt>{ko.pinActive}</dt>
      <dd>{status?.active ? ko.pinMethods[status.active] : ko.pinNone}</dd>
      <dt>{ko.pinLayout}</dt>
      <dd>{status?.layout ? (ko.pinLayoutNames[status.layout] ?? status.layout) : ko.pinNoDesktop}</dd>
      <dt>{ko.inputMode}</dt>
      <dd>{status?.input_mode ? ko.on : ko.off}</dd>
      {#if status?.failures.length}
        <dt>{ko.pinFailures}</dt>
        <dd>{status.failures.join(" / ")}</dd>
      {/if}
    </dl>
  </details>

  <section class="pin">
    <h2>{ko.authTitle}</h2>
    {#if auth && !auth.configured}
      <p class="note">{ko.authNotConfigured}</p>
    {:else}
      <p class="note">
        {auth ? ko.authStates[auth.state] : "…"}
        {#if auth?.error && auth.state !== "signing_in"}
          <br /><span class="warn">{errorText(auth.error)}</span>
        {/if}
      </p>
      <div class="buttons">
        {#if auth?.state === "signed_in"}
          <button disabled={authBusy} onclick={verify}>{ko.authVerify}</button>
          <button disabled={authBusy} onclick={logout}>{ko.authLogout}</button>
        {:else if auth?.state === "signing_in"}
          <button onclick={cancelLogin}>{ko.authCancel}</button>
        {:else}
          <button disabled={authBusy} onclick={login}>{ko.authLogin}</button>
        {/if}
      </div>
      {#if dev && auth?.state === "signed_in"}
        <div class="buttons dev">
          <button disabled={authBusy} onclick={() => tamper("expire")}>{ko.authDebugExpire}</button>
          <button disabled={authBusy} onclick={() => tamper("corrupt")}>{ko.authDebugCorrupt}</button>
        </div>
      {/if}
      {#if authNote}
        <p class="note">{authNote}</p>
      {/if}
    {/if}
  </section>

  <section class="pin">
    <h2>{ko.tasksTitle}</h2>
    {#if auth?.state !== "signed_in"}
      <p class="note">{ko.tasksNeedLogin}</p>
    {:else}
      <div class="buttons">
        <button disabled={tasksBusy} onclick={loadLists}>{ko.tasksLoadLists}</button>
        <button disabled={tasksBusy || !listId} onclick={reloadTasks}>{ko.tasksRefresh}</button>
      </div>
      <div class="row">
        <select bind:value={listId} disabled={tasksBusy || !lists.length} onchange={reloadTasks}>
          {#each lists as l (l.id)}
            <option value={l.id}>{l.title}</option>
          {/each}
        </select>
        <label class="check">
          <input type="checkbox" bind:checked={showCompleted} disabled={tasksBusy} onchange={reloadTasks} />
          {ko.tasksShowCompleted}
        </label>
      </div>

      <form class="add" onsubmit={addTask}>
        <input class="text" bind:value={newTitle} placeholder={ko.tasksNewTitle}
          onpointerdown={beginInput} onblur={endInput} />
        <input class="text" bind:value={newNotes} placeholder={ko.tasksNewNotes}
          onpointerdown={beginInput} onblur={endInput} />
        <div class="row">
          <input class="text" type="date" bind:value={newDue} title={ko.tasksNewDue}
            onpointerdown={beginInput} onblur={endInput} />
          <button type="submit" disabled={tasksBusy || !listId}>{ko.tasksAdd}</button>
        </div>
      </form>

      {#if tasksNote}
        <p class="note" class:warn={!tasksNoteOk}>{tasksNote}</p>
      {/if}
      {#if listId}
        <p class="note">{ko.tasksCount(openTasks.length, doneTasks.length)}</p>
      {/if}

      {#snippet taskRow(t: Task)}
        <li class:child={t.parent}>
          <label class="check">
            <input type="checkbox" checked={t.completed} disabled={tasksBusy}
              onchange={(e) => toggleTask(t, e.currentTarget)} />
            <span class:done={t.completed}>{t.title}</span>
          </label>
          {#if t.due || t.hidden}
            <small>
              {#if t.due}{ko.tasksDue(t.due)}{/if}
              {#if t.hidden}· {ko.tasksHiddenMark}{/if}
            </small>
          {/if}
          {#if t.notes}<small class="notes">{t.notes}</small>{/if}
        </li>
      {/snippet}

      <ul class="tasks">
        {#each openTasks as t (t.id)}
          {@render taskRow(t)}
        {:else}
          <li class="muted">{ko.tasksEmpty}</li>
        {/each}
      </ul>
      {#if doneTasks.length}
        <details>
          <summary>{ko.tasksCompletedHeader(doneTasks.length)}</summary>
          <ul class="tasks">
            {#each doneTasks as t (t.id)}
              {@render taskRow(t)}
            {/each}
          </ul>
        </details>
      {/if}
    {/if}
  </section>
</main>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    background: transparent;
    overflow: hidden;
  }

  :global(body) {
    font-family: "Segoe UI", "Malgun Gothic", sans-serif;
    font-size: 14px;
    color: #f4f7f4;
    user-select: none;
  }

  .card {
    box-sizing: border-box;
    height: calc(100% - 16px);
    margin: 8px;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    overflow-y: auto;
    border-radius: 16px;
    background: rgba(20, 40, 30, 0.55);
    border: 1px solid rgba(255, 255, 255, 0.18);
  }

  .drag {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 6px 4px;
    font-weight: 600;
    cursor: grab;
  }

  .grip {
    opacity: 0.6;
  }

  input {
    box-sizing: border-box;
    width: 100%;
    padding: 8px 10px;
    border-radius: 10px;
    border: 1px solid rgba(255, 255, 255, 0.25);
    background: rgba(255, 255, 255, 0.12);
    color: inherit;
    font: inherit;
    outline: none;
    user-select: text;
  }

  input:focus {
    border-color: rgba(255, 255, 255, 0.6);
  }

  .items {
    max-height: 72px;
    flex-shrink: 0;
    margin: 0;
    padding: 0 4px;
    list-style: none;
    overflow-y: auto;
  }

  .items li {
    padding: 4px 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  }

  .muted {
    opacity: 0.6;
  }

  .pin {
    padding-top: 8px;
    border-top: 1px solid rgba(255, 255, 255, 0.15);
    font-size: 12px;
  }

  .pin summary {
    font-weight: 600;
    opacity: 0.8;
    cursor: pointer;
  }

  .pin h2 {
    margin: 0 0 6px;
    font-size: 12px;
    font-weight: 600;
    opacity: 0.8;
  }

  .buttons {
    display: flex;
    gap: 4px;
  }

  button {
    flex: 1;
    padding: 4px 0;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.25);
    background: rgba(255, 255, 255, 0.08);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  button.on {
    background: rgba(255, 255, 255, 0.3);
  }

  button:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .buttons.dev {
    margin-top: 4px;
  }

  .note {
    margin: 0 0 6px;
    word-break: keep-all;
  }

  .warn {
    color: #ffd27a;
  }

  .row {
    display: flex;
    gap: 4px;
    align-items: center;
    margin-top: 4px;
  }

  select {
    flex: 1;
    min-width: 0;
    padding: 3px 4px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.25);
    background: rgba(20, 40, 30, 0.9);
    color: inherit;
    font: inherit;
  }

  .check {
    display: flex;
    gap: 4px;
    align-items: center;
    white-space: nowrap;
  }

  /* 위의 공통 input 규칙(width: 100%)이 체크박스까지 늘리지 않게. */
  .check input[type="checkbox"] {
    width: auto;
    flex: none;
    margin: 0;
  }

  .tasks .check span {
    white-space: normal;
  }

  .add {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 6px 0;
  }

  .add input {
    padding: 4px 8px;
    font-size: 12px;
  }

  .add input[type="date"] {
    flex: 1;
    color-scheme: dark;
  }

  .tasks {
    margin: 4px 0;
    padding: 0;
    list-style: none;
  }

  .tasks li {
    padding: 3px 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  }

  .tasks li.child {
    padding-left: 18px;
  }

  .tasks small {
    display: block;
    padding-left: 22px;
    opacity: 0.7;
  }

  .tasks .notes {
    white-space: pre-wrap;
    word-break: break-word;
  }

  .done {
    text-decoration: line-through;
    opacity: 0.6;
  }

  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 2px 8px;
    margin: 8px 0 0;
  }

  dt {
    opacity: 0.7;
  }

  dd {
    margin: 0;
    word-break: break-all;
  }
</style>
