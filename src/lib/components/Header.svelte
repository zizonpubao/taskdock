<script lang="ts">
  import Icon from "./Icon.svelte";
  import { BACKDROPS, backdrop } from "$lib/backdrops.svelte";
  import { dateString, dueLabel } from "$lib/dates";
  import { ko } from "$lib/strings";
  import { widget as widgetApi } from "$lib/api.svelte";
  import { store } from "$lib/tasks.svelte";
  import type { WidgetState } from "$lib/types";

  let {
    today,
    onlogout,
    ondev,
  }: { today: string; onlogout: () => void; ondev?: () => void } = $props();

  let openMenu = $state<"lists" | "more" | null>(null);
  let confirmLogout = $state(false);
  let widget = $state.raw<WidgetState | null>(null);
  let root: HTMLElement;
  let leaveTimer: ReturnType<typeof setTimeout> | undefined;

  // 자동 새로고침이 한동안 안 되고 있으면 언제 내용인지만 조용히 알린다.
  const stale = $derived.by(() => {
    if (!store.staleSince) return "";
    const at = new Date(store.staleSince);
    const time = at.toLocaleTimeString("ko-KR", { hour: "2-digit", minute: "2-digit", hour12: false });
    const day = dateString(at);
    return ko.tasks.stale(day === today ? time : `${dueLabel(day, today)} ${time}`);
  });

  function show(menu: "lists" | "more") {
    openMenu = openMenu === menu ? null : menu;
    confirmLogout = false;
    // 트레이나 작업 관리자에서 바뀌었을 수 있으므로 열 때마다 읽는다.
    if (openMenu === "more") void readWidget();
  }
  const readWidget = async () => (widget = await widgetApi.state());
  const close = () => (openMenu = null);

  function pick(id: string) {
    store.select(id);
    close();
  }

  async function toggleOnTop() {
    await widgetApi.setOnTop(!widget?.always_on_top);
    await readWidget();
  }

  async function toggleDock() {
    await widgetApi.setDock(!widget?.dock);
    await readWidget();
  }

  async function toggleAutostart() {
    await widgetApi.setAutostart(!widget?.autostart);
    await readWidget();
  }

  function hide() {
    close();
    void widgetApi.hide();
  }

  function logout() {
    if (!confirmLogout) {
      confirmLogout = true;
      return;
    }
    close();
    onlogout();
  }
</script>

<!-- 바탕화면을 눌러도 이 창에는 신호가 오지 않으므로, 마우스가 위젯을 벗어나면 잠시 뒤 메뉴를 닫는다. -->
<svelte:document
  onpointerdown={(e) => {
    if (openMenu && !root.contains(e.target as Node)) close();
  }}
  onkeydown={(e) => e.key === "Escape" && close()}
  onmouseleave={() => (leaveTimer = setTimeout(close, 1200))}
  onmouseenter={() => clearTimeout(leaveTimer)}
/>

<header bind:this={root} data-tauri-drag-region>
  <div class="title" data-tauri-drag-region>
    <button
      class="list"
      title={ko.tasks.pickList}
      aria-haspopup="menu"
      aria-expanded={openMenu === "lists"}
      disabled={!store.lists.length}
      onclick={() => show("lists")}
    >
      <span>{store.list?.title ?? ko.appName}</span>
      {#if store.lists.length}<Icon name="chevron" size={9} />{/if}
    </button>
    {#if store.ready}
      <p data-tauri-drag-region>
        {ko.tasks.count(store.openCount, store.dueCount(today))}
        {#if stale}<span class="stale" title={ko.tasks.staleHint}>· {stale}</span>{/if}
      </p>
    {/if}
  </div>

  <button
    class="icon"
    class:busy={store.loading}
    title={ko.tasks.refresh}
    aria-label={ko.tasks.refresh}
    disabled={store.loading}
    onclick={store.refresh}
  >
    <Icon name="refresh" size={14} />
  </button>
  <button
    class="icon"
    title={ko.tasks.menu}
    aria-label={ko.tasks.menu}
    aria-haspopup="menu"
    aria-expanded={openMenu === "more"}
    onclick={() => show("more")}
  >
    <Icon name="menu" size={14} />
  </button>

  {#if openMenu === "lists"}
    <div class="menu left" role="menu">
      {#each store.lists as l (l.id)}
        <button role="menuitemradio" aria-checked={l.id === store.listId} onclick={() => pick(l.id)}>
          <span class="mark">{#if l.id === store.listId}<Icon name="check" size={12} />{/if}</span>
          <span class="name">{l.title}</span>
        </button>
      {/each}
    </div>
  {:else if openMenu === "more"}
    <div class="menu right" role="menu">
      <div class="backdrops" role="group" aria-label={ko.backdrop.title}>
        <p>{ko.backdrop.title}: {ko.backdrop.names[backdrop.current.id]}</p>
        {#each BACKDROPS as b (b.id)}
          <button
            class="swatch"
            role="menuitemradio"
            aria-checked={b.id === backdrop.current.id}
            aria-label={ko.backdrop.names[b.id]}
            title={ko.backdrop.names[b.id]}
            style:background-color={b.base}
            style:background-image={b.src && `url(${b.src})`}
            onclick={() => backdrop.select(b.id)}
          ></button>
        {/each}
      </div>
      <button role="menuitemcheckbox" aria-checked={widget?.always_on_top ?? false} onclick={toggleOnTop}>
        <span class="mark">{#if widget?.always_on_top}<Icon name="check" size={12} />{/if}</span>
        {ko.widget.onTop}
      </button>
      <button
        role="menuitemcheckbox"
        aria-checked={widget?.dock ?? false}
        title={ko.widget.dockHint}
        onclick={toggleDock}
      >
        <span class="mark">{#if widget?.dock}<Icon name="check" size={12} />{/if}</span>
        {ko.widget.dock}
        {#if widget?.dock && !widget.docked}<small>{widget.apart ? ko.widget.dockApart : ko.widget.dockWaiting}</small>{/if}
      </button>
      {#if widget?.autostart !== null}
        <button role="menuitemcheckbox" aria-checked={widget?.autostart ?? false} onclick={toggleAutostart}>
          <span class="mark">{#if widget?.autostart}<Icon name="check" size={12} />{/if}</span>
          {ko.widget.autostart}
        </button>
      {/if}
      <button class="plain" role="menuitem" title={ko.widget.hideHint} onclick={hide}>{ko.widget.hide}</button>
      <hr />
      {#if ondev}
        <button
          class="plain"
          role="menuitem"
          onclick={() => {
            close();
            ondev();
          }}>{ko.dev.title}</button
        >
      {/if}
      <button class="plain" role="menuitem" class:warn={confirmLogout} onclick={logout}>
        {confirmLogout ? ko.auth.logoutConfirm : ko.auth.logout}
      </button>
    </div>
  {/if}
</header>

<style>
  header {
    position: relative;
    display: flex;
    align-items: flex-start;
    gap: 2px;
    padding: 10px 8px 0 14px;
    cursor: grab;
  }

  .title {
    flex: 1;
    min-width: 0;
  }

  .list {
    display: flex;
    align-items: center;
    gap: 7px;
    max-width: 100%;
    margin: 0 0 0 -6px;
    padding: 2px 6px;
    border-radius: 6px;
    font-size: 17px;
    font-weight: 700;
    line-height: 1.4;
  }

  .list span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .list:disabled {
    cursor: inherit;
  }

  p {
    margin: 0;
    font-size: 12px;
    color: var(--soft);
  }

  .stale {
    color: var(--lamp);
  }

  .list,
  p {
    text-shadow: 0 1px 2px rgb(6 18 20 / 0.8);
  }

  .icon {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border-radius: 6px;
  }

  .list:not(:disabled):hover,
  .icon:not(:disabled):hover,
  .list[aria-expanded="true"],
  .icon[aria-expanded="true"] {
    background: rgb(255 255 255 / 0.14);
  }

  /* 도트 아이콘이라 90도씩 끊어 돌린다. */
  .busy :global(svg) {
    animation: spin 0.8s steps(4) infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .menu {
    position: absolute;
    top: 42px;
    display: flex;
    flex-direction: column;
    min-width: 168px;
    max-width: calc(100% - 20px);
    max-height: 400px;
    padding: 4px;
    overflow-y: auto;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--menu);
    box-shadow: 0 8px 20px rgb(0 0 0 / 0.45);
  }

  .left {
    left: 10px;
  }

  .right {
    right: 8px;
  }

  .menu button {
    display: flex;
    flex: none;
    align-items: center;
    gap: 6px;
    padding: 7px 10px;
    border-radius: 6px;
    text-align: left;
  }

  .menu button:hover {
    background: rgb(255 255 255 / 0.12);
  }

  .backdrops {
    display: grid;
    grid-template-columns: repeat(5, 40px);
    gap: 6px;
    margin-bottom: 4px;
    padding: 6px 6px 10px;
    border-bottom: 1px solid var(--line);
  }

  .backdrops p {
    grid-column: 1 / -1;
  }

  /* 그림의 위쪽 풍경만 작게 보여 준다. */
  .menu .swatch {
    height: 40px;
    padding: 0;
    border: 1px solid var(--line);
    background-position: 50% 4%;
    background-size: 90px;
    image-rendering: pixelated;
  }

  .menu .swatch[aria-checked="true"] {
    border-color: var(--lamp);
    box-shadow: 0 0 0 1px var(--lamp);
  }

  /* 체크 표시 자리만큼 들여서 글자 줄을 맞춘다. */
  .menu .plain {
    padding-left: 28px;
  }

  hr {
    flex: none;
    width: 100%;
    margin: 4px 0;
    border: 0;
    border-top: 1px solid var(--line);
  }

  .mark {
    flex: none;
    width: 12px;
    color: var(--lamp);
  }

  .menu small {
    margin-left: auto;
    font-size: 11px;
    color: var(--soft);
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .menu .warn {
    color: var(--late);
  }
</style>
