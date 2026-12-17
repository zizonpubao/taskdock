<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { auth as authApi, on } from "$lib/api.svelte";
  import { backdrop } from "$lib/backdrops.svelte";
  import Backdrop from "$lib/components/Backdrop.svelte";
  import ResizeGrip from "$lib/components/ResizeGrip.svelte";
  import Header from "$lib/components/Header.svelte";
  import SignIn from "$lib/components/SignIn.svelte";
  import TaskPanel from "$lib/components/TaskPanel.svelte";
  import { todayString } from "$lib/dates";
  import { toError } from "$lib/errors";
  import { ko } from "$lib/strings";
  import { startSync } from "$lib/sync";
  import { store } from "$lib/tasks.svelte";
  import type { AuthStatus, GoogleError } from "$lib/types";

  let status = $state.raw<AuthStatus | null>(null);
  let callError = $state.raw<GoogleError | null>(null);
  let today = $state(todayString());
  let sceneHeight = $state(0);
  let showDev = $state(false);
  const signedIn = $derived(status?.state === "signed_in");

  onMount(() => {
    const off = on<AuthStatus>("auth-status", (s) => (status = s));
    void authApi.status().then((s) => (status ??= s));
    // 하루 종일 켜 두므로 자정이 지나면 "오늘"이 바뀐다.
    const clock = setInterval(() => (today = todayString()), 30_000);
    return () => {
      off();
      clearInterval(clock);
    };
  });

  $effect(() => {
    if (signedIn) return untrack(startSync);
    untrack(() => store.reset());
  });

  async function authCall(fn: () => Promise<AuthStatus>) {
    callError = null;
    try {
      status = await fn();
    } catch (e) {
      callError = toError(e);
    }
  }

  function logout() {
    store.forget();
    void authCall(authApi.logout);
  }

  // 개발 도구에서 예시 데이터를 켜고 끌 때.
  function reloadAll() {
    store.forget();
    store.reset();
    void authCall(authApi.status);
    void store.refresh();
  }

  function contextMenu(e: MouseEvent) {
    // 웹뷰 기본 메뉴(새로고침·인쇄 등)는 위젯에 어울리지 않는다. 입력 칸의 붙여넣기 메뉴는 남긴다.
    if (!import.meta.env.DEV && !(e.target as Element).closest("input, textarea")) e.preventDefault();
  }
</script>

<svelte:window oncontextmenu={contextMenu} />

<main style:--menu={backdrop.current.menu} style:--tint={backdrop.current.tint}>
  <Backdrop bind:sceneHeight />
  <div class="scene" style:height="{sceneHeight}px" data-tauri-drag-region title={ko.dragHint}>
    {#if signedIn}
      <Header
        {today}
        onlogout={logout}
        ondev={import.meta.env.DEV ? () => (showDev = !showDev) : undefined}
      />
    {/if}
  </div>

  {#if import.meta.env.DEV && showDev}
    {#await import("$lib/components/DevPanel.svelte") then { default: DevPanel }}
      <DevPanel onclose={() => (showDev = false)} onreload={reloadAll} />
    {/await}
  {/if}

  {#if signedIn}
    <TaskPanel {today} />
  {:else if status}
    <SignIn
      {status}
      error={status.error ?? callError}
      onlogin={() => void authCall(authApi.login)}
      oncancel={() => void authApi.cancel()}
    />
  {/if}
</main>
<ResizeGrip />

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
    color: #f1f4f3;
    user-select: none;
    cursor: default;
  }

  :global(button) {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  :global(button:disabled) {
    cursor: default;
  }

  :global(:focus-visible) {
    outline: 2px solid var(--lamp);
    outline-offset: 1px;
  }

  main {
    --lamp: #ffcf82;
    --late: #ff9f82;
    --soft: color-mix(in srgb, var(--tint), white 35%);
    --muted: color-mix(in srgb, var(--tint), white 12%);
    --done: color-mix(in srgb, var(--tint), black 22%);
    --line: rgb(255 255 255 / 0.22);

    position: relative;
    isolation: isolate;
    box-sizing: border-box;
    display: flex;
    flex-direction: column;
    height: calc(100% - 16px);
    margin: 8px;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: 16px;
  }

  .scene {
    position: relative;
    z-index: 1;
    flex: none;
    cursor: grab;
  }
</style>
