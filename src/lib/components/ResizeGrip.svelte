<script lang="ts">
  // 카드 아래쪽 가장자리를 끌어 높이를 바꾼다. 테두리 없는 창이라 Windows의 크기 조절 테두리가 없다.
  // 캘린더 옆에 붙어 있을 때는 캘린더 높이를 따르므로 나오지 않는다.
  import { onMount } from "svelte";
  import { on, widget } from "$lib/api.svelte";
  import { ko } from "$lib/strings";
  import type { WidgetState } from "$lib/types";

  let docked = $state(false);
  onMount(() => {
    const off = on<WidgetState>("widget-state", (s) => (docked = s.docked));
    void widget.state().then((s) => (docked = s?.docked ?? false));
    return off;
  });

  let from: { y: number; height: number } | null = $state.raw(null);
  let wanted = 0;
  let busy = false;

  function start(e: PointerEvent) {
    if (e.button !== 0) return;
    (e.currentTarget as Element).setPointerCapture(e.pointerId);
    from = { y: e.screenY, height: window.innerHeight };
    wanted = 0;
  }

  // 앞의 요청이 끝나기 전에 온 것은 마지막 것만 보낸다.
  async function move(e: PointerEvent) {
    if (!from) return;
    wanted = from.height + e.screenY - from.y;
    if (busy) return;
    busy = true;
    while (wanted) {
      const height = wanted;
      wanted = 0;
      await widget.resize(height, false);
    }
    busy = false;
  }

  function end(e: PointerEvent) {
    if (!from) return;
    const moved = e.screenY !== from.y;
    const height = from.height + e.screenY - from.y;
    from = null;
    wanted = 0;
    if (moved) void widget.resize(height, true);
  }
</script>

{#if !docked}
  <div
    class="grip"
    class:active={from}
    title={ko.resizeHint}
    aria-hidden="true"
    onpointerdown={start}
    onpointermove={move}
    onpointerup={end}
    onlostpointercapture={() => (from = null)}
  ></div>
{/if}

<style>
  .grip {
    position: fixed;
    right: 24px;
    bottom: 0;
    left: 24px;
    height: 14px;
    cursor: ns-resize;
  }

  .grip::after {
    content: "";
    position: absolute;
    bottom: 9px;
    left: 50%;
    width: 36px;
    height: 2px;
    margin-left: -18px;
    background: #ffcf82;
    opacity: 0;
    transition: opacity 0.12s;
  }

  .grip:hover::after,
  .active::after {
    opacity: 0.9;
  }
</style>
