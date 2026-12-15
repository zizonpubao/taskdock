<script lang="ts">
  // 1단계 검증용 최소 화면: 반투명 카드, 드래그 영역, 입력창, 고정 방식 전환.
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { onMount } from "svelte";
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

  let text = $state("");
  let items = $state<string[]>([]);
  let status = $state<PinStatus | null>(null);
  let inputEl: HTMLInputElement | undefined = $state();
  let auth = $state<AuthStatus | null>(null);
  let authNote = $state("");
  let authBusy = $state(false);
  const dev = import.meta.env.DEV;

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

  async function setMethod(method: PinMethod | null) {
    status = await invoke<PinStatus | null>("desktop_set_method", { method });
  }

  // 위젯 창은 평소 WS_EX_NOACTIVATE라 키보드 포커스를 못 받는다.
  // 입력창을 누를 때만 해제하고, 포커스가 빠지면 다시 건다.
  async function beginInput() {
    await invoke("desktop_input_mode", { active: true });
    inputEl?.focus();
    status = await invoke<PinStatus | null>("desktop_status");
  }

  async function endInput() {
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
      bind:this={inputEl}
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

  <section class="pin">
    <h2>{ko.pinTitle}</h2>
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
  </section>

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
    flex: 1;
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
