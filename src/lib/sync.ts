// 자동 새로고침 일정. 무엇을 어떻게 받는지는 store.sync()가 정하고, 여기서는 언제 부를지만 정한다.
import { on } from "./api.svelte";
import { store } from "./tasks.svelte";
import type { GoogleError, WidgetState } from "./types";

const POLL_MS = 2 * 60_000;
/** 화면이 꺼져 있거나 위젯을 숨겼으면 볼 사람이 없다. 켜짐 신호를 놓쳐도 멈추지 않게 드물게는 확인한다. */
const AWAY_MS = 30 * 60_000;
/** 인터넷이 끊겼을 때 다시 해 보는 간격. 절전 해제 직후에는 몇 초 뒤면 연결된다. */
const OFFLINE_MS = [5_000, 10_000, 20_000, 30_000];
/** 서버가 거절할 때(사용량 초과 등)는 간격을 두 배씩 늘린다. */
const BACKOFF_MAX_MS = 30 * 60_000;
/** 화면 켜짐·절전 해제·재연결은 몰려서 오므로 한 번으로 합친다. */
const SETTLE_MS = 1_500;

export function retryDelay(error: GoogleError | null, failures: number, away: boolean): number {
  let ms = POLL_MS;
  if (error?.code === "network") ms = OFFLINE_MS[Math.min(failures, OFFLINE_MS.length) - 1];
  else if (error) ms = Math.min(POLL_MS * 2 ** failures, BACKOFF_MAX_MS);
  return away ? Math.max(ms, AWAY_MS) : ms;
}

/** 로그인된 동안 돌린다. 돌려준 함수를 부르면 멈춘다. */
export function startSync(): () => void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let turn = 0; // 새로 시작하면 이전 차례의 결과는 일정에 쓰지 않는다.
  let failures = 0;
  let displayOff = false;
  let hidden = false;
  const away = () => displayOff || hidden;

  function schedule(ms: number) {
    clearTimeout(timer);
    timer = setTimeout(() => void run(() => store.sync()), ms);
  }

  async function run(load: () => Promise<GoogleError | null>) {
    const mine = ++turn;
    const error = await load();
    if (mine !== turn) return;
    failures = error ? failures + 1 : 0;
    schedule(retryDelay(error, failures, away()));
  }

  function soon() {
    turn++;
    failures = 0;
    schedule(SETTLE_MS);
  }

  const online = () => {
    if (!away()) soon();
  };
  const offPower = on<"display_on" | "display_off" | "resume">("power", (e) => {
    // 절전 해제는 화면이 꺼진 채로도 온다. 한 번 확인은 하되, 간격은 화면이 켜져야 되돌린다.
    if (e !== "resume") displayOff = e === "display_off";
    if (e === "display_off") schedule(AWAY_MS);
    else if (e === "resume" || !hidden) soon();
  });
  const offWidget = on<WidgetState>("widget-state", ({ visible }) => {
    if (hidden === !visible) return;
    hidden = !visible;
    if (hidden) schedule(AWAY_MS);
    else soon();
  });
  window.addEventListener("online", online);
  void run(() => store.start());

  return () => {
    turn++;
    clearTimeout(timer);
    window.removeEventListener("online", online);
    offPower();
    offWidget();
  };
}
