<script lang="ts" module>
  // 배경 그림과 결을 맞춘 도트 아이콘. 한 글자가 한 점이다.
  const ICONS = {
    refresh: [
      "..####.#.",
      ".#....##.",
      "#....###.",
      "#........",
      "#.......#",
      "........#",
      ".###....#",
      ".##....#.",
      ".#.####..",
    ],
    menu: [".........", ".........", ".........", "##..##..##", "##..##..##", "........."],
    chevron: [".......", "#.....#", "##...##", ".##.##.", "..###..", "...#...", "......."],
    plus: ["...##...", "...##...", "...##...", "########", "########", "...##...", "...##...", "...##..."],
    close: ["#.....#", "##...##", ".##.##.", "..###..", ".##.##.", "##...##", "#.....#"],
    check: ["........", ".......#", "......##", "#....##.", "##..##..", ".####...", "..##....", "........"],
  } as const;
  export type IconName = keyof typeof ICONS;
</script>

<script lang="ts">
  let { name, size = 14 }: { name: IconName; size?: number } = $props();
  const rows = $derived(ICONS[name] as readonly string[]);
  const w = $derived(Math.max(...rows.map((r) => r.length)));
  const path = $derived(
    rows
      .flatMap((r, y) => [...r].map((c, x) => (c === "#" ? `M${x} ${y}h1v1h-1z` : "")))
      .join(""),
  );
</script>

<svg
  viewBox="0 0 {w} {rows.length}"
  width={size}
  height={(size * rows.length) / w}
  shape-rendering="crispEdges"
  aria-hidden="true"
>
  <path d={path} fill="currentColor" />
</svg>

<style>
  svg {
    display: block;
    flex: none;
  }
</style>
