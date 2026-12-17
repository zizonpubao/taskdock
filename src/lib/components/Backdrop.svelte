<script lang="ts">
  // 배경 도트 그림. 그림의 한 점이 항상 화면 픽셀의 정수배가 되게 맞춘다
  // (배율 125 % 같은 화면에서 점 크기가 들쭉날쭉해지지 않게).
  import { onMount } from "svelte";
  import { backdrop } from "$lib/backdrops.svelte";

  const ART = { w: 240, h: 480, sceneH: 106 }; // sceneH: 풍경이 끝나고 글자를 올려도 되는 줄
  const PLAIN_SCENE = 62; // 그림이 없을 때는 머리글 높이만큼만 비운다
  let { sceneHeight = $bindable(0) }: { sceneHeight?: number } = $props();

  let host: HTMLDivElement;
  let box = $state({ w: 0, h: 0, left: 0, scene: 0 });
  const src = $derived(backdrop.current.src);

  $effect(() => {
    sceneHeight = src ? box.scene : PLAIN_SCENE;
  });

  function fit() {
    const dpr = window.devicePixelRatio || 1;
    const width = Math.round(host.clientWidth * dpr);
    const k = Math.max(1, Math.floor(2 * dpr), Math.ceil(width / ART.w));
    box = {
      w: (ART.w * k) / dpr,
      h: (ART.h * k) / dpr,
      left: Math.round((width - ART.w * k) / 2) / dpr,
      scene: (ART.sceneH * k) / dpr,
    };
  }

  onMount(() => {
    const ro = new ResizeObserver(fit);
    ro.observe(host);
    // 배율이 다른 모니터로 옮기면 CSS 크기는 그대로라 크기 변경 신호가 오지 않을 수 있다. 배율 자체를 지켜본다.
    let scale: MediaQueryList;
    const watchScale = () => {
      scale?.removeEventListener("change", watchScale);
      scale = matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
      scale.addEventListener("change", watchScale);
      fit();
    };
    watchScale();
    return () => {
      ro.disconnect();
      scale.removeEventListener("change", watchScale);
    };
  });
</script>

<div
  class="backdrop"
  class:plain={!src}
  bind:this={host}
  style:background-color={backdrop.current.base}
  aria-hidden="true"
>
  {#if src}
    <img
      {src}
      alt=""
      draggable="false"
      style:width="{box.w}px"
      style:height="{box.h}px"
      style:left="{box.left}px"
    />
  {/if}
</div>

<style>
  .backdrop {
    position: absolute;
    z-index: -1;
    inset: 0;
    overflow: hidden;
    border-radius: inherit;
    opacity: 0.94;
    pointer-events: none;
  }

  .plain {
    opacity: 0.82;
  }

  img {
    position: absolute;
    top: 0;
    max-width: none;
    image-rendering: pixelated;
  }
</style>
