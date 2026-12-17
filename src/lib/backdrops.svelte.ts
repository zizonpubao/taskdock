// 고를 수 있는 배경. 그림은 모두 240×480 정지 도트이고, 만든 방법은 art/backdrops/README.md.
import cabin from "./assets/backdrops/cabin.png";
import city from "./assets/backdrops/city.png";
import dock from "./assets/backdrops/dock.png";
import lighthouse from "./assets/backdrops/lighthouse.png";

export type BackdropId = "dock" | "cabin" | "lighthouse" | "city" | "plain";

/** base: 그림이 닿지 않는 곳의 색, menu: 메뉴 바탕, tint: 체크박스와 보조 글자. 그림에서 따온 색이다. */
export const BACKDROPS: {
  id: BackdropId;
  src: string | null;
  base: string;
  menu: string;
  tint: string;
}[] = [
  { id: "dock", src: dock, base: "#122c2c", menu: "#10292b", tint: "#9cc3b0" },
  { id: "cabin", src: cabin, base: "#0d1a2e", menu: "#12233f", tint: "#9dbcd8" },
  { id: "lighthouse", src: lighthouse, base: "#15132a", menu: "#221d3e", tint: "#bba9d2" },
  { id: "city", src: city, base: "#0c0e17", menu: "#171a2a", tint: "#a9afca" },
  { id: "plain", src: null, base: "#0b0d10", menu: "#1c1f24", tint: "#b3b8c0" },
];

const KEY = "taskdock.backdrop";

class Backdrop {
  #id = $state<BackdropId>("dock");
  current = $derived(BACKDROPS.find((b) => b.id === this.#id) ?? BACKDROPS[0]);

  constructor() {
    const saved = localStorage.getItem(KEY);
    if (BACKDROPS.some((b) => b.id === saved)) this.#id = saved as BackdropId;
  }

  select(id: BackdropId) {
    this.#id = id;
    localStorage.setItem(KEY, id);
  }
}

export const backdrop = new Backdrop();
