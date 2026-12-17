// 할 일 화면의 상태. 체크·추가는 화면에 먼저 반영하고, 실패하면 되돌린다.
//
// 서버에서 받은 값(#byList)은 응답으로만 바꾸고, 아직 저장 중인 변경은 그 위에 겹쳐 보여 준다(#want, drafts).
// 그래서 실패하면 겹친 것만 걷어내면 되고, 저장 중에 새로고침이 끼어도 화면이 되돌아가 보이지 않는다.
import { logUi, tasks as api } from "./api.svelte";
import { toError } from "./errors";
import type { GoogleError, NewTask, Task, TaskList } from "./types";

/**
 * 아직 서버에 저장되지 않은 새 할 일. error가 있으면 실패해서 목록에서 빠진 상태.
 * seen은 보내기 전부터 있던 같은 내용의 할 일 id. 응답을 못 받았을 때, 같은 내용인데 여기 없는 항목이
 * 서버에 있으면 그것이 이 추가의 결과다. 목록을 불러오기 전에 적은 것은 알 수 없어 null.
 */
export type Draft = NewTask & {
  key: string;
  listId: string;
  error: GoogleError | null;
  seen: string[] | null;
};
/** 체크 저장 실패 알림. completed는 저장하려던 값. */
export type Notice = { title: string; completed: boolean; error: GoogleError };

const LIST_KEY = "taskdock.listId"; // 웹뷰 저장소는 AppData의 앱 폴더 안에 있다.
/** 체크한 뒤 다른 칸으로 옮기기까지 기다리는 시간. 잘못 눌렀을 때 바로 되돌릴 수 있게. */
const HOLD_MS = 700;
/** 저장이 끝나지 않은 추가. 앱이 꺼져도 적은 내용이 남게 한다. */
const DRAFTS_KEY = "taskdock.drafts";
/** 바뀐 것이 없어도 이만큼 지나면 목록 이름과 순서까지 전부 다시 받는다. */
const FULL_MS = 30 * 60_000;
/** 자동 새로고침이 이만큼 계속 실패하면 언제 기준인지 화면에 표시한다. */
const STALE_MS = 5 * 60_000;

const text = (s: string | null) => (s ?? "").replace(/\r\n?/g, "\n").trim();
const sameContent = (a: NewTask, b: NewTask) =>
  text(a.title) === text(b.title) && text(a.notes) === text(b.notes) && a.due === b.due;

class TaskStore {
  lists = $state.raw<TaskList[]>([]);
  listId = $state("");
  drafts = $state.raw<Draft[]>([]);
  loading = $state(false);
  loaded = $state(false);
  loadError = $state.raw<GoogleError | null>(null);
  notice = $state.raw<Notice | null>(null);
  /** 자동 새로고침이 한동안 실패했을 때, 마지막으로 성공한 시각. 평소에는 null. */
  staleSince = $state<number | null>(null);

  #byList = $state.raw<Record<string, Task[]>>({});
  #want = $state<Record<string, boolean>>({});
  #held = $state<Record<string, boolean>>({});
  #holdTimers = new Map<string, ReturnType<typeof setTimeout>>();
  #saving = new Set<string>();
  #run = 0; // 불러오기 순번. 뒤늦게 온 응답을 버린다.
  #writes = 0; // 저장이 끝난 횟수. 불러오는 사이에 바뀌면 다시 불러온다.
  #syncedAt = 0;
  #fullAt = 0;
  fullLoads = 0; // 개발 도구 표시용
  /** 목록별로, 마지막으로 전부 받았을 때 가장 늦은 수정 시각(서버 시계). 그 뒤에 바뀐 것만 물을 때 쓴다. */
  #since: Record<string, string> = {};

  list = $derived(this.lists.find((l) => l.id === this.listId) ?? null);
  ready = $derived(this.#byList[this.listId] !== undefined);
  #view = $derived(
    (this.#byList[this.listId] ?? []).map((t) => {
      const want = this.#want[t.id];
      return want === undefined || want === t.completed ? t : { ...t, completed: want };
    }),
  );
  /** 지금 "할 일" 칸에 보일 것. 방금 체크한 항목은 잠깐 제자리에 남는다. */
  open = $derived(this.#view.filter((t) => !(this.#held[t.id] ?? t.completed)));
  /** "완료됨" 칸. 최근에 완료한 것부터. */
  done = $derived(
    this.#view
      .filter((t) => this.#held[t.id] ?? t.completed)
      .sort((a, b) => (b.completed_at ?? "~").localeCompare(a.completed_at ?? "~")),
  );
  openCount = $derived(this.#view.filter((t) => !t.completed).length);
  pendingDrafts = $derived(this.drafts.filter((d) => d.listId === this.listId && !d.error));
  failedDrafts = $derived(this.drafts.filter((d) => d.error));

  dueCount(today: string): number {
    return this.#view.filter((t) => !t.completed && t.due && t.due <= today).length;
  }

  /** 로그인된 뒤 처음 한 번. */
  start() {
    if (!this.drafts.length) this.drafts = readDrafts();
    return this.refresh();
  }

  /** 목록과 할 일을 모두 다시 불러온다. 실패하면 화면에 알린다. */
  refresh = () => this.#load((run) => this.#loadAll(run));

  /**
   * 자동 새로고침. 바뀐 것이 있는지만 가볍게 묻고, 있을 때만 전부 다시 받는다.
   * 진행 표시도 오류 알림도 띄우지 않는다. 실패하면 오류를 돌려준다.
   */
  async sync(): Promise<GoogleError | null> {
    if (this.loading) return null;
    return this.#load(async (run) => {
      const changed = await this.#changed();
      if (changed && run === this.#run) await this.#loadAll(run);
    }, true);
  }

  async #changed(): Promise<boolean> {
    const { listId } = this;
    const since = this.#since[listId];
    if (!this.ready || !since || Date.now() - this.#fullAt > FULL_MS) return true;
    let recent: Task[];
    try {
      recent = await api.changes(listId, since);
    } catch (e) {
      // 보고 있던 목록이 폰에서 지워졌다면 목록부터 다시 받아야 한다.
      const error = toError(e);
      if (error.code === "api" && /^40[04]\b/.test(error.detail ?? "")) return true;
      throw e;
    }
    // since와 같은 시각의 항목, 위젯에서 직접 바꾼 항목, 이미 지워진 항목도 함께 오므로 가진 것과 비교한다.
    return recent.some((t) => {
      const known = this.#find(listId, t.id);
      return t.deleted ? known !== undefined : known?.updated !== t.updated;
    });
  }

  async #loadAll(run: number) {
    const lists = await api.lists();
    if (run !== this.#run) return;
    this.lists = lists;
    const saved = this.listId || localStorage.getItem(LIST_KEY);
    this.listId = (lists.find((l) => l.id === saved) ?? lists[0])?.id ?? "";
    this.loaded = true;
    await this.#loadTasks(run);
    if (run === this.#run) {
      this.#fullAt = Date.now();
      this.fullLoads++;
      logUi({ kind: "loaded" });
    }
  }

  select(listId: string) {
    if (listId === this.listId) return;
    this.listId = listId;
    localStorage.setItem(LIST_KEY, listId);
    void this.#load((run) => this.#loadTasks(run));
  }

  /** 직접 로그아웃할 때: 저장되지 않은 추가까지 지운다. 로그인이 풀렸을 때는 다시 로그인하면 이어진다. */
  forget() {
    this.#setDrafts([]);
  }

  /** 로그아웃 상태: 계정의 내용을 화면과 메모리에서 지운다. */
  reset() {
    this.#run++;
    for (const t of this.#holdTimers.values()) clearTimeout(t);
    this.#holdTimers.clear();
    this.lists = [];
    this.listId = "";
    this.drafts = [];
    this.loading = this.loaded = false;
    this.loadError = this.notice = this.staleSince = null;
    this.#syncedAt = this.#fullAt = 0;
    this.#since = {};
    this.#byList = {};
    this.#want = {};
    this.#held = {};
  }

  async #load(fn: (run: number) => Promise<void>, quiet = false): Promise<GoogleError | null> {
    const run = ++this.#run;
    if (!quiet) {
      this.loading = true;
      this.loadError = null;
    }
    try {
      await fn(run);
      if (run === this.#run) {
        this.#syncedAt = Date.now();
        this.loadError = this.staleSince = null;
      }
      return null;
    } catch (e) {
      const error = toError(e);
      if (run === this.#run) {
        if (!quiet) this.loadError = error;
        if (this.#syncedAt && Date.now() - this.#syncedAt > STALE_MS) this.staleSince = this.#syncedAt;
      }
      return error;
    } finally {
      if (run === this.#run) this.loading = false;
    }
  }

  async #loadTasks(run: number) {
    const listId = this.listId;
    if (!listId) return;
    for (let tries = 0; tries < 3; tries++) {
      const writes = this.#writes;
      const tasks = await api.list(listId);
      if (run !== this.#run) return;
      // 불러오는 사이에 저장이 끝났다면 방금 받은 값은 저장 전 모습일 수 있다.
      if (writes !== this.#writes && tries < 2) continue;
      this.#byList = { ...this.#byList, [listId]: tasks };
      this.#since[listId] = tasks.reduce((max, t) => (t.updated && t.updated > max ? t.updated : max), "");
      // 응답을 못 받은 추가가 사실은 저장돼 있었으면 여기서 정리된다.
      for (const d of this.drafts) {
        const sent = d.listId === listId && this.#findSent(d, tasks);
        if (!sent) continue;
        // 아직 보내는 중이면 응답보다 새로고침이 먼저 온 것뿐이다.
        if (d.error) logUi({ kind: "add_found" });
        this.#settle(d.key, sent);
      }
      return;
    }
  }

  // ---------- 체크 ----------

  toggle(task: Task) {
    const { id } = task;
    const completed = !task.completed;
    this.notice = null;
    this.#hold(id, this.#held[id] ?? task.completed);
    this.#want[id] = completed;
    void this.#save(this.listId, id);
  }

  /** 한 항목의 저장은 한 번에 하나씩. 저장 중에 또 바뀌면 마지막 값만 이어서 보낸다. */
  async #save(listId: string, id: string) {
    if (this.#saving.has(id)) return;
    this.#saving.add(id);
    let want: boolean | undefined;
    try {
      while ((want = this.#want[id]) !== undefined) {
        const before = this.#find(listId, id);
        if (!before) break;
        if (before.completed !== want) {
          const updated = await api.setCompleted(listId, id, want);
          this.#writes++;
          this.#replace(listId, (t) => (t.id === id ? updated : t));
          // 상위를 완료하면 하위도 서버에서 함께 바뀔 수 있다.
          if (this.#byList[listId]?.some((t) => t.parent === id)) this.#reloadSoon(listId);
        }
        if (this.#want[id] === want) break;
      }
    } catch (e) {
      const task = this.#find(listId, id);
      const last = this.#want[id];
      if (task && last !== undefined && last !== task.completed) {
        this.#release(id);
        const error = toError(e);
        // 로그아웃됐다면 로그인 화면이 이유를 알려 준다.
        if (error.code !== "signed_out") {
          this.notice = { title: task.title, completed: last, error };
        }
      }
    } finally {
      delete this.#want[id];
      this.#saving.delete(id);
    }
  }

  #find(listId: string, id: string) {
    return this.#byList[listId]?.find((t) => t.id === id);
  }

  #replace(listId: string, fn: (t: Task) => Task) {
    const tasks = this.#byList[listId];
    if (tasks) this.#byList = { ...this.#byList, [listId]: tasks.map(fn) };
  }

  #reloadSoon(listId: string) {
    if (listId === this.listId) void this.#load((run) => this.#loadTasks(run));
  }

  #hold(id: string, group: boolean) {
    this.#held[id] = group;
    clearTimeout(this.#holdTimers.get(id));
    this.#holdTimers.set(
      id,
      setTimeout(() => this.#release(id), HOLD_MS),
    );
  }

  #release(id: string) {
    clearTimeout(this.#holdTimers.get(id));
    this.#holdTimers.delete(id);
    delete this.#held[id];
  }

  // ---------- 추가 ----------

  add(task: NewTask) {
    if (!this.listId) return;
    const draft: Draft = {
      ...task,
      key: crypto.randomUUID(),
      listId: this.listId,
      error: null,
      seen: this.#sameIds(this.listId, task),
    };
    this.#setDrafts([draft, ...this.drafts]);
    void this.#insert(draft, false);
  }

  retry(draft: Draft) {
    // 그사이 목록이 지워졌으면 지금 보고 있는 목록에 넣는다.
    const gone = this.lists.length > 0 && !this.lists.some((l) => l.id === draft.listId);
    const next: Draft = gone
      ? { ...draft, error: null, listId: this.listId, seen: this.#sameIds(this.listId, draft) }
      : { ...draft, error: null };
    this.#setDrafts(this.drafts.map((d) => (d.key === draft.key ? next : d)));
    void this.#insert(next, true);
  }

  discard(draft: Draft) {
    this.#setDrafts(this.drafts.filter((d) => d.key !== draft.key));
  }

  #setDrafts(drafts: Draft[]) {
    this.drafts = drafts;
    if (drafts.length) localStorage.setItem(DRAFTS_KEY, JSON.stringify(drafts));
    else localStorage.removeItem(DRAFTS_KEY);
  }

  #sameIds(listId: string, task: NewTask): string[] | null {
    return this.#byList[listId]?.filter((t) => sameContent(t, task)).map((t) => t.id) ?? null;
  }

  #findSent(draft: Draft, tasks: Task[]): Task | undefined {
    const { seen } = draft;
    return seen ? tasks.find((t) => sameContent(t, draft) && !seen.includes(t.id)) : undefined;
  }

  /** 저장이 확인된 추가를 뺀다. 같은 내용을 두 번 적었을 때 남은 쪽이 이 항목을 자기 것으로 보지 않게 한다. */
  #settle(key: string, task: Task) {
    if (!this.drafts.some((d) => d.key === key)) return;
    this.#setDrafts(
      this.drafts
        .filter((d) => d.key !== key)
        .map((d) =>
          d.seen && sameContent(d, task) ? { ...d, seen: [...d.seen, task.id] } : d,
        ),
    );
  }

  /** again: 다시 시도. 앞선 요청이 응답만 못 받고 저장됐을 수 있으므로 서버를 먼저 확인한다. */
  async #insert(draft: Draft, again: boolean) {
    const { key, listId, title, notes, due } = draft;
    try {
      const sent = again ? this.#findSent(draft, await api.list(listId)) : undefined;
      if (sent) logUi({ kind: "add_found" });
      const created = sent ?? (await api.add(listId, { title, notes, due }));
      this.#writes++;
      const tasks = this.#byList[listId];
      if (tasks) {
        const rest = tasks.filter((t) => t.id !== created.id);
        this.#byList = { ...this.#byList, [listId]: [created, ...rest] };
      }
      this.#settle(key, created);
    } catch (e) {
      // 로그인이 풀려 화면에서 이미 치웠다면 저장해 둔 것을 건드리지 않는다.
      if (!this.drafts.some((d) => d.key === key)) return;
      const error = toError(e);
      this.#setDrafts(this.drafts.map((d) => (d.key === key ? { ...d, error } : d)));
    }
  }
}

/** 지난번에 저장하지 못한 추가. 보내는 중에 꺼졌으면 들어갔는지 알 수 없으므로 실패로 보여 준다. */
function readDrafts(): Draft[] {
  try {
    const saved = JSON.parse(localStorage.getItem(DRAFTS_KEY) ?? "[]") as Draft[];
    return saved.map((d) => ({ ...d, error: d.error ?? { code: "interrupted", detail: null } }));
  } catch {
    return [];
  }
}

export const store = new TaskStore();
