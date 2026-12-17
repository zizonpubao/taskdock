<script lang="ts">
  import Icon from "./Icon.svelte";
  import { BACKDROPS, backdrop } from "$lib/backdrops.svelte";
  import { dateString, dueLabel } from "$lib/dates";
  import { ko } from "$lib/strings";
  import { store } from "$lib/tasks.svelte";

  let {
    today,
    onlogout,
    ondev,
  }: { today: string; onlogout: () => void; ondev?: () => void } = $props();

  let openMenu = $state<"lists" | "more" | null>(null);
  let confirmLogout = $state(false);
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
  }
  const close = () => (openMenu = null);

  function pick(id: string) {
    store.select(id);
    close();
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
      {#if ondev}
        <button
          role="menuitem"
          onclick={() => {
            close();
            ondev();
          }}>{ko.dev.title}</button
        >
      {/if}
      <button role="menuitem" class:warn={confirmLogout} onclick={logout}>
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
    max-height: 320px;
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

  .mark {
    flex: none;
    width: 12px;
    color: var(--lamp);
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
