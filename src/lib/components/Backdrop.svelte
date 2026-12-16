<script lang="ts">
  // 선착장 도트 그림. 그림의 한 점이 항상 화면 픽셀의 정수배가 되게 맞춘다
  // (배율 125 % 같은 화면에서 점 크기가 들쭉날쭉해지지 않게). 만든 방법은 art/dock/README.md.
  import { onMount } from "svelte";
  import dock from "$lib/assets/dock.png";

  const ART = { w: 240, h: 480, sceneH: 106 }; // sceneH: 선착장 아래, 글자를 올려도 되는 물이 시작되는 줄
  let { sceneHeight = $bindable(0) }: { sceneHeight?: number } = $props();

  let host: HTMLDivElement;
  let box = $state({ w: 0, h: 0, left: 0 });

  function fit() {
    const dpr = window.devicePixelRatio || 1;
    const width = Math.round(host.clientWidth * dpr);
    const k = Math.max(1, Math.floor(2 * dpr), Math.ceil(width / ART.w));
    box = {
      w: (ART.w * k) / dpr,
      h: (ART.h * k) / dpr,
      left: Math.round((width - ART.w * k) / 2) / dpr,
    };
    sceneHeight = (ART.sceneH * k) / dpr;
  }

  onMount(() => {
    const ro = new ResizeObserver(fit);
    ro.observe(host);
    window.addEventListener("resize", fit); // 배율이 다른 모니터로 옮길 때도 온다
    return () => {
      ro.disconnect();
      window.removeEventListener("resize", fit);
    };
  });
</script>

<div class="backdrop" bind:this={host} aria-hidden="true">
  <img
    src={dock}
    alt=""
    draggable="false"
    style:width="{box.w}px"
    style:height="{box.h}px"
    style:left="{box.left}px"
  />
</div>

<style>
  .backdrop {
    position: absolute;
    z-index: -1;
    inset: 0;
    overflow: hidden;
    border-radius: inherit;
    background: #122c2c;
    opacity: var(--backdrop-opacity);
    pointer-events: none;
  }

  img {
    position: absolute;
    top: 0;
    max-width: none;
    image-rendering: pixelated;
  }
</style>
