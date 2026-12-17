// 개발 빌드 전용 예시 데이터. 브라우저에서 화면만 볼 때와, 실제 할 일 없이 화면을 캡처할 때 쓴다.
// 배포 빌드에는 들어가지 않는다 (api.svelte.ts가 DEV일 때만 불러온다).
import { addDays, todayString } from "./dates";
import type { AuthStatus, Task, TaskList } from "./types";

export const isTauri = "__TAURI_INTERNALS__" in window;

const today = todayString();
let seq = 0;
// 서버 시계처럼 바뀔 때마다 늘어나는 시각.
let clock = Date.now() - 60_000;
const stamp = () => new Date((clock = Math.max(clock + 1, Date.now() - 60_000))).toISOString();
const make = (title: string, o: Partial<Task> = {}): Task => ({
  id: `demo-${++seq}`,
  title,
  notes: null,
  due: null,
  completed: false,
  completed_at: null,
  parent: null,
  position: String(seq).padStart(6, "0"),
  updated: stamp(),
  hidden: false,
  deleted: false,
  assigned: null,
  ...o,
});
const done = (title: string, daysAgo: number): Task =>
  make(title, {
    completed: true,
    hidden: true,
    completed_at: new Date(Date.now() - daysAgo * 86_400_000).toISOString(),
  });

const lists: TaskList[] = [
  { id: "home", title: "내 할 일", updated: null },
  { id: "work", title: "업무", updated: null },
  { id: "read", title: "읽을거리", updated: null },
];
const trip = make("주말 캠핑 준비", { due: addDays(today, 3) });
const data: Record<string, Task[]> = {
  home: [
    make("세탁소에 코트 맡기기", { due: addDays(today, -1) }),
    make("치과 예약 전화", { due: today, notes: "오전 10시 이후에 전화. 스케일링도 같이 물어보기" }),
    trip,
    make("침낭 말리기", { parent: trip.id }),
    make("랜턴 건전지 사기", { parent: trip.id, due: addDays(today, 1) }),
    make("화분 물 주기"),
    make("도서관 책 반납", { due: addDays(today, 9) }),
    done("전기 요금 납부", 1),
    done("자전거 바퀴에 바람 넣기", 2),
    done("엄마 생신 선물 고르기", 5),
  ],
  work: [make("주간 보고 초안", { due: today }), make("회의실 예약"), make("회의록 검토", { assigned: "document" }), done("견적서 보내기", 1)],
  read: [],
};

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
let auth: AuthStatus = { state: "signed_in", configured: true, error: null };

/** 폰에서 추가·수정·완료·삭제를 하나씩 한 것처럼 예시 데이터를 바꾼다. */
export function demoPhoneEdit() {
  const open = data.home.filter((t) => !t.completed && !t.deleted && !t.parent);
  const [edited, finished, removed] = open.slice(-3);
  if (edited) Object.assign(edited, { title: `${edited.title} (수정)`, updated: stamp() });
  if (finished) {
    const now = new Date().toISOString();
    Object.assign(finished, { completed: true, hidden: true, completed_at: now, updated: stamp() });
  }
  if (removed) Object.assign(removed, { deleted: true, updated: stamp() });
  data.home = [make(`폰에서 추가한 일 ${seq + 1}`), ...data.home];
}

export async function demoCall<T>(cmd: string, args: Record<string, unknown>): Promise<T> {
  const run = async (): Promise<unknown> => {
    const listId = args.listId as string;
    switch (cmd) {
      case "auth_status":
        return auth;
      case "auth_login":
        await wait(600);
        return (auth = { ...auth, state: "signed_in" });
      case "auth_logout":
        return (auth = { ...auth, state: "signed_out" });
      case "tasks_lists":
        await wait(250);
        return lists;
      case "tasks_list":
        await wait(350);
        return structuredClone(
          data[listId].filter(
            (t) =>
              (args.showDeleted || !t.deleted) &&
              (!args.updatedMin || t.updated! >= (args.updatedMin as string)),
          ),
        );
      case "tasks_add": {
        await wait(700);
        const t = make(args.title as string, {
          notes: args.notes as string | null,
          due: args.due as string | null,
        });
        data[listId] = [t, ...data[listId]];
        return structuredClone(t);
      }
      case "tasks_set_completed": {
        await wait(700);
        const t = data[listId].find((x) => x.id === args.taskId)!;
        t.completed = args.completed as boolean;
        t.completed_at = t.completed ? new Date().toISOString() : null;
        t.updated = stamp();
        return structuredClone(t);
      }
      case "tasks_update": {
        // 서버처럼, 이미 지워진 항목도 지워진 채로 고쳐 준다.
        await wait(700);
        const t = data[listId].find((x) => x.id === args.taskId)!;
        if (args.title !== undefined) t.title = args.title as string;
        if (args.notes !== undefined) t.notes = (args.notes as string) || null;
        if (args.due !== undefined) t.due = (args.due as string) || null;
        t.updated = stamp();
        return structuredClone(t);
      }
      case "tasks_delete": {
        // 서버처럼 하위까지 지우고, 이미 지워진 항목이면 아무 일도 하지 않는다.
        await wait(700);
        for (const t of data[listId]) {
          if (!t.deleted && (t.id === args.taskId || t.parent === args.taskId)) {
            Object.assign(t, { deleted: true, updated: stamp() });
          }
        }
        return null;
      }
      case "widget_state":
        return { visible: true, always_on_top: false, dock: true, docked: true, apart: false, autostart: false };
      case "auth_verify":
        return { task_lists: lists.length };
      default:
        return null;
    }
  };
  return (await run()) as T;
}
