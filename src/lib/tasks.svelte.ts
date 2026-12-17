// 할 일 화면의 상태. 체크·추가·수정·삭제는 화면에 먼저 반영하고, 실패하면 되돌린다.
//
// 서버에서 받은 값(#byList)은 응답으로만 바꾸고, 아직 저장 중인 변경은 그 위에 겹쳐 보여 준다
// (#want, drafts, edits, removals).
// 그래서 실패하면 겹친 것만 걷어내면 되고, 저장 중에 새로고침이 끼어도 화면이 되돌아가 보이지 않는다.
import { logUi, tasks as api } from "./api.svelte";
import { toError } from "./errors";
import type { Assigned, GoogleError, NewTask, Task, TaskChanges, TaskList } from "./types";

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
/** 아직 서버에 저장되지 않은 수정. error가 있으면 실패해서 화면은 되돌아간 상태. task는 고친 뒤의 전체 내용. */
export type Edit = {
  id: string;
  listId: string;
  changes: TaskChanges;
  task: NewTask;
  error: GoogleError | null;
};
type Fields = Required<TaskChanges>;
/**
 * 열려 있는 편집 칸. 새로고침으로 그 줄이 사라져도 적던 글이 남게 줄이 아니라 여기에 둔다.
 * base는 견줄 기준(서버 값). 여기와 다른 항목만 저장한다.
 */
export type Editor = Fields & {
  listId: string;
  /** 열 때의 모습과 자리. 그사이 다른 곳에서 지워지면 이것으로 줄을 남긴다. */
  task: Task;
  index: number;
  inDone: boolean;
  base: Fields;
  /** 고치는 항목이 그사이 다른 곳에서도 바뀌었다. */
  conflict: boolean;
  gone: boolean;
  /** 방금 열었다. 편집 칸이 처음 나올 때만 포커스를 준다. */
  fresh: boolean;
};
/** 지운 할 일. sending이 아니면 되돌릴 수 있는 시간이고 서버에는 아직 보내지 않았다. */
export type Removal = {
  id: string;
  listId: string;
  title: string;
  children: number;
  sending: boolean;
  /** 지울 때 열려 있던 편집 칸. 되돌리면 적던 글까지 돌아온다. */
  editor: Editor | undefined;
};
/** 체크·삭제 저장 실패 알림. */
export type Notice = { kind: "complete" | "uncomplete" | "remove"; title: string; error: GoogleError };

const LIST_KEY = "taskdock.listId"; // 웹뷰 저장소는 AppData의 앱 폴더 안에 있다.
/** 체크한 뒤 다른 칸으로 옮기기까지 기다리는 시간. 잘못 눌렀을 때 바로 되돌릴 수 있게. */
const HOLD_MS = 700;
/** 저장이 끝나지 않은 추가. 앱이 꺼져도 적은 내용이 남게 한다. */
const DRAFTS_KEY = "taskdock.drafts";
/** 저장이 끝나지 않은 수정. 추가와 같은 이유로 남긴다. */
const EDITS_KEY = "taskdock.edits";
/** 지운 뒤 되돌릴 수 있는 시간. 이만큼 지나야 서버에 보낸다. */
const UNDO_MS = 6000;
/** 바뀐 것이 없어도 이만큼 지나면 목록 이름과 순서까지 전부 다시 받는다. */
const FULL_MS = 30 * 60_000;
/** 자동 새로고침이 이만큼 계속 실패하면 언제 기준인지 화면에 표시한다. */
const STALE_MS = 5 * 60_000;

const text = (s: string | null) => (s ?? "").replace(/\r\n?/g, "\n").trim();
const sameContent = (a: NewTask, b: NewTask) =>
  text(a.title) === text(b.title) && text(a.notes) === text(b.notes) && a.due === b.due;

const FIELDS = ["title", "notes", "due"] as const;
const fieldsOf = (t: NewTask): Fields => ({
  title: t.title,
  notes: (t.notes ?? "").replace(/\r\n?/g, "\n"),
  due: t.due ?? "",
});
const toTask = (f: Fields): NewTask => ({
  title: f.title.trim(),
  notes: f.notes.trim() || null,
  due: f.due || null,
});
/** editor에서 실제로 고친 항목만. */
function changesOf(editor: Editor): TaskChanges {
  const changes: TaskChanges = {};
  for (const f of FIELDS) {
    if (text(editor[f]) !== text(editor.base[f])) changes[f] = editor[f].trim();
  }
  return changes;
}
const withChanges = <T extends NewTask>(task: T, changes: TaskChanges): T => ({
  ...task,
  ...toTask({ ...fieldsOf(task), ...changes }),
});
const matches = (task: NewTask, changes: TaskChanges) =>
  FIELDS.every((f) => changes[f] === undefined || text(changes[f]) === text(task[f]));
export const isDirty = (editor: Editor) => Object.keys(changesOf(editor)).length > 0;

const GONE: GoogleError = { code: "gone", detail: null };
/** 서버는 지워진 할 일도 오류 없이 고쳐 주고, 오래전에 지워졌으면 404를 준다. */
const orGone = (task: Task): Task => {
  if (task.deleted) throw GONE;
  return task;
};
const toSaveError = (e: unknown): GoogleError => {
  const error = toError(e);
  return error.code === "api" && /^404\b/.test(error.detail ?? "") ? GONE : error;
};

class TaskStore {
  lists = $state.raw<TaskList[]>([]);
  listId = $state("");
  drafts = $state.raw<Draft[]>([]);
  edits = $state.raw<Edit[]>([]);
  editors = $state<Record<string, Editor>>({});
  removals = $state.raw<Removal[]>([]);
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
  #undoTimers = new Map<string, ReturnType<typeof setTimeout>>();
  /** 위젯에서 지운 할 일과 그때의 #writes. 그 전에 보낸 요청의 답에 다시 실려 와도 보이지 않게 한다. */
  #removedAt = new Map<string, number>();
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
  #removing = $derived(new Set(this.removals.map((r) => r.id)));
  /** 저장 중인 변경까지 겹친 지금 목록의 할 일. */
  #live = $derived(
    (this.#byList[this.listId] ?? [])
      .filter((t) => !this.#removing.has(t.id) && !(t.parent && this.#removing.has(t.parent)))
      .map((t) => {
        const want = this.#want[t.id];
        const edit = this.edits.find((e) => e.id === t.id && !e.error);
        const task = edit ? withChanges(t, edit.changes) : t;
        return want === undefined || want === t.completed ? task : { ...task, completed: want };
      }),
  );
  /** #live에, 고치는 사이 다른 곳에서 지워진 할 일의 줄을 원래 자리쯤에 남긴 것. */
  #view = $derived.by(() => {
    const view = [...this.#live];
    for (const e of Object.values(this.editors)) {
      if (e.gone && e.listId === this.listId) view.splice(e.index, 0, e.task);
    }
    return view;
  });
  /** 지금 "할 일" 칸에 보일 것. 방금 체크한 항목은 잠깐, 고치고 있는 항목은 다 고칠 때까지 제자리에 남는다. */
  open = $derived(this.#view.filter((t) => !this.#inDone(t)));
  /** "완료됨" 칸. 최근에 완료한 것부터. */
  done = $derived(
    this.#view
      .filter((t) => this.#inDone(t))
      .sort((a, b) => (b.completed_at ?? "~").localeCompare(a.completed_at ?? "~")),
  );
  openCount = $derived(this.#live.filter((t) => !t.completed).length);
  pendingDrafts = $derived(this.drafts.filter((d) => d.listId === this.listId && !d.error));
  failedDrafts = $derived(this.drafts.filter((d) => d.error));
  failedEdits = $derived(this.edits.filter((e) => e.error && !this.#removing.has(e.id)));
  undoable = $derived(this.removals.filter((r) => !r.sending));

  #inDone(t: Task): boolean {
    return this.editors[t.id]?.inDone ?? this.#held[t.id] ?? t.completed;
  }

  dueCount(today: string): number {
    return this.#live.filter((t) => !t.completed && t.due && t.due <= today).length;
  }

  /** 로그인된 뒤 처음 한 번. */
  start() {
    if (!this.drafts.length) this.drafts = readSaved<Draft>(DRAFTS_KEY);
    if (!this.edits.length) this.edits = readSaved<Edit>(EDITS_KEY);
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

  /** 직접 로그아웃할 때: 저장되지 않은 추가·수정까지 지운다. 로그인이 풀렸을 때는 다시 로그인하면 이어진다. */
  forget() {
    this.#setDrafts([]);
    this.#setEdits([]);
  }

  /** 로그아웃 상태: 계정의 내용을 화면과 메모리에서 지운다. */
  reset() {
    this.#run++;
    for (const t of this.#holdTimers.values()) clearTimeout(t);
    this.#holdTimers.clear();
    // 아직 보내지 않은 삭제는 하지 않은 것이 된다.
    for (const t of this.#undoTimers.values()) clearTimeout(t);
    this.#undoTimers.clear();
    this.lists = [];
    this.listId = "";
    this.drafts = [];
    this.edits = [];
    this.editors = {};
    this.removals = [];
    this.#removedAt.clear();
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
      this.#setList(
        listId,
        tasks.filter((t) => (this.#removedAt.get(t.id) ?? 0) <= writes),
      );
      // 응답을 못 받은 수정도 서버 값이 이미 그렇게 바뀌어 있으면 저장된 것이다.
      const settled = (e: Edit) => {
        const task = e.error && this.#find(listId, e.id);
        return task && matches(task, e.changes);
      };
      if (this.edits.some(settled)) this.#setEdits(this.edits.filter((e) => !settled(e)));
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

  /**
   * 한 항목의 저장은 한 번에 하나씩. 체크와 수정이 겹치면 응답이 서로를 덮어쓰지 않게 차례로 보내고,
   * 저장 중에 또 바뀌면 마지막 값만 이어서 보낸다.
   */
  async #save(listId: string, id: string) {
    if (this.#saving.has(id)) return;
    this.#saving.add(id);
    try {
      while ((await this.#saveCheck(listId, id)) || (await this.#saveEdit(listId, id)));
    } finally {
      this.#saving.delete(id);
    }
  }

  /** 보낼 것이 있었으면 true. */
  async #saveCheck(listId: string, id: string): Promise<boolean> {
    const want = this.#want[id];
    if (want === undefined) return false;
    const before = this.#find(listId, id);
    if (!before || before.completed === want) {
      delete this.#want[id];
      return true;
    }
    try {
      const updated = orGone(await api.setCompleted(listId, id, want));
      this.#writes++;
      this.#replace(listId, updated);
      // 상위를 완료하면 하위도 서버에서 함께 바뀔 수 있다.
      if (this.#byList[listId]?.some((t) => t.parent === id)) this.#reloadSoon(listId);
      if (this.#want[id] === want) delete this.#want[id];
    } catch (e) {
      const task = this.#find(listId, id);
      const last = this.#want[id];
      delete this.#want[id];
      if (task && last !== undefined && last !== task.completed) {
        this.#release(id);
        const error = toSaveError(e);
        this.#notify(last ? "complete" : "uncomplete", task.title, error);
        if (error.code === "gone") this.#dropGone(listId, id);
      }
    }
    return true;
  }

  #notify(kind: Notice["kind"], title: string, error: GoogleError) {
    // 로그아웃됐다면 로그인 화면이 이유를 알려 준다.
    if (error.code !== "signed_out") this.notice = { kind, title, error };
  }

  #find(listId: string, id: string) {
    return this.#byList[listId]?.find((t) => t.id === id);
  }

  #replace(listId: string, task: Task) {
    const tasks = this.#byList[listId];
    if (tasks) this.#setList(listId, tasks.map((t) => (t.id === task.id ? task : t)));
  }

  /** 서버에서 받은 값을 바꾸고, 열려 있는 편집 칸을 거기에 맞춘다. */
  #setList(listId: string, tasks: Task[]) {
    this.#byList = { ...this.#byList, [listId]: tasks };
    this.#followServer(listId);
  }

  /** 다른 곳에서 지워진 것을 저장하다 알게 됐을 때. 하위도 함께 지워졌을 것이므로 새로 받는다. */
  #dropGone(listId: string, id: string) {
    const tasks = this.#byList[listId];
    if (!tasks) return;
    this.#setList(listId, tasks.filter((t) => t.id !== id));
    this.#reloadSoon(listId);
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

  // ---------- 수정 ----------

  edit(task: Task) {
    const { id } = task;
    if (this.editors[id]) return;
    // 고치지 않고 열어 둔 다른 편집 칸은 닫는다.
    for (const [other, e] of Object.entries(this.editors)) {
      if (!isDirty(e)) delete this.editors[other];
    }
    const base = fieldsOf(task);
    // 저장하지 못한 수정이 있으면 그 글에서 이어 고친다.
    const failed = this.edits.find((e) => e.id === id && e.error);
    this.editors[id] = {
      ...base,
      ...failed?.changes,
      base,
      listId: this.listId,
      task,
      index: this.#view.findIndex((t) => t.id === id),
      inDone: this.#inDone(task),
      conflict: false,
      gone: false,
      fresh: true,
    };
  }

  /** 편집 칸에 적을 때. */
  write(id: string, field: keyof Fields, value: string) {
    const editor = this.editors[id];
    if (editor) editor[field] = value;
  }

  /** 편집 칸이 처음 나왔는지. 한 번만 true. */
  takeFresh(id: string): boolean {
    const editor = this.editors[id];
    const fresh = editor?.fresh ?? false;
    if (editor) editor.fresh = false;
    return fresh;
  }

  closeEditor(id: string) {
    delete this.editors[id];
  }

  saveEditor(id: string) {
    const editor = this.editors[id];
    if (!editor) return;
    const { listId } = editor;
    const changes = changesOf(editor);
    if (changes.title === "") return;
    const task = toTask(editor);
    delete this.editors[id];
    const earlier = this.edits.find((e) => e.id === id);
    const others = this.edits.filter((e) => e.id !== id);
    if (editor.gone) {
      this.#setEdits(others);
      this.add(task, listId);
    } else if (!Object.keys(changes).length) {
      // 고친 것이 없다. 실패했던 수정을 원래대로 돌려놓은 경우라면 그것도 끝난 일이다.
      if (earlier?.error) this.#setEdits(others);
    } else {
      // 앞선 수정이 아직 저장 중이면 합친다. 실패한 것은 편집 칸에 이미 담겨 있었다.
      const before = earlier && !earlier.error ? earlier.changes : {};
      this.#setEdits([...others, { id, listId, changes: { ...before, ...changes }, task, error: null }]);
      void this.#save(listId, id);
    }
  }

  /** 다른 곳에서 지워진 할 일이면 고친 내용을 새 할 일로 추가한다. */
  retryEdit(edit: Edit) {
    if (edit.error?.code === "gone") {
      this.discardEdit(edit);
      const exists = this.lists.some((l) => l.id === edit.listId);
      this.add(edit.task, exists ? edit.listId : this.listId);
      return;
    }
    this.#setEdits(this.edits.map((e) => (e.id === edit.id ? { ...edit, error: null } : e)));
    void this.#save(edit.listId, edit.id);
  }

  discardEdit(edit: Edit) {
    this.#setEdits(this.edits.filter((e) => e.id !== edit.id));
  }

  #setEdits(edits: Edit[]) {
    this.edits = edits;
    writeSaved(EDITS_KEY, edits);
  }

  /** 보낼 것이 있었으면 true. */
  async #saveEdit(listId: string, id: string): Promise<boolean> {
    const edit = this.edits.find((e) => e.id === id && !e.error);
    if (!edit) return false;
    try {
      const updated = orGone(await api.update(listId, id, edit.changes));
      this.#writes++;
      // 저장 중에 또 고쳤으면 남겨 두고 이어서 보낸다.
      if (this.edits.includes(edit)) this.discardEdit(edit);
      // 저장 안 된 추가와 같은 내용이 됐어도 그 추가가 저장된 것으로 보지 않게 한다.
      if (this.drafts.length) this.#setDrafts(this.drafts.map((d) => markSeen(d, updated)));
      this.#replace(listId, updated);
    } catch (e) {
      // 로그인이 풀려 화면에서 이미 치웠다면 저장해 둔 것을 건드리지 않는다.
      if (!this.edits.some((x) => x.id === id)) return false;
      const error = toSaveError(e);
      this.#setEdits(this.edits.map((x) => (x.id === id ? { ...x, error } : x)));
      // 그사이 편집 칸을 다시 열었다면 적힌 글은 그대로 두고, 견줄 기준만 서버 값으로 되돌린다.
      const editor = this.editors[id];
      const task = this.#find(listId, id);
      if (editor && task) editor.base = fieldsOf(task);
      if (error.code === "gone") {
        // 편집 칸이 열려 있으면 거기서 같은 내용을 새로 추가할 수 있다.
        if (editor) this.#setEdits(this.edits.filter((x) => x.id !== id));
        this.#dropGone(listId, id);
      }
    }
    return true;
  }

  /** 새로 받은 값에 편집 칸을 맞춘다. 손대지 않은 항목만 따라 바뀌고, 고치던 글은 그대로 둔다. */
  #followServer(listId: string) {
    for (const [id, editor] of Object.entries(this.editors)) {
      if (editor.listId !== listId) continue;
      const task = this.#find(listId, id);
      if (!task) {
        if (isDirty(editor)) editor.gone = true;
        else delete this.editors[id];
        continue;
      }
      editor.gone = false;
      const edit = this.edits.find((e) => e.id === id && !e.error);
      const next = fieldsOf(edit ? withChanges(task, edit.changes) : task);
      for (const f of FIELDS) {
        if (text(next[f]) === text(editor.base[f])) continue;
        const touched = text(editor[f]) !== text(editor.base[f]);
        if (!touched) editor[f] = next[f];
        else if (text(editor[f]) !== text(next[f])) editor.conflict = true;
        editor.base[f] = next[f];
      }
      if (!isDirty(editor)) editor.conflict = false;
    }
  }

  // ---------- 삭제 ----------

  /** 같이 지워질 하위 할 일의 수. 완료된 것도 센다. */
  childCount(id: string): number {
    return this.#live.filter((t) => t.parent === id).length;
  }

  /** 이 할 일을 지우면 배정한 쪽에서도 지워질 것이 있는지 (같이 지워질 하위까지). */
  assignedIn(task: Task): Assigned | null {
    if (task.assigned) return task.assigned;
    return this.#live.find((t) => t.parent === task.id && t.assigned)?.assigned ?? null;
  }

  /** 화면에서 바로 지우고, 되돌릴 시간이 지나면 서버에 보낸다. */
  remove(task: Task) {
    const { id, title } = task;
    const { listId } = this;
    this.notice = null;
    const editor = $state.snapshot(this.editors[id]);
    const children = this.childCount(id);
    this.removals = [...this.removals, { id, listId, title, children, sending: false, editor }];
    delete this.editors[id];
    this.#undoTimers.set(
      id,
      setTimeout(() => void this.#sendRemoval(listId, id), UNDO_MS),
    );
  }

  undoRemove({ id, editor }: Removal) {
    clearTimeout(this.#undoTimers.get(id));
    this.#undoTimers.delete(id);
    if (editor && isDirty(editor)) {
      this.editors[id] = { ...editor, fresh: false };
      this.#followServer(editor.listId);
    }
    this.#endRemoval(id);
  }

  #endRemoval(id: string) {
    this.removals = this.removals.filter((r) => r.id !== id);
  }

  async #sendRemoval(listId: string, id: string) {
    this.#undoTimers.delete(id);
    this.removals = this.removals.map((r) => (r.id === id ? { ...r, sending: true } : r));
    try {
      await api.remove(listId, id);
      this.#writes++;
      const tasks = this.#byList[listId];
      if (!tasks) return; // 그사이 로그아웃됐다.
      const ids = new Set(tasks.filter((t) => t.id === id || t.parent === id).map((t) => t.id));
      for (const t of ids) {
        this.#removedAt.set(t, this.#writes);
        delete this.editors[t];
      }
      this.#setEdits(this.edits.filter((e) => e.id !== id && !ids.has(e.id)));
      this.#setList(listId, tasks.filter((t) => !ids.has(t.id)));
    } catch (e) {
      const removal = this.removals.find((r) => r.id === id);
      if (removal) {
        this.undoRemove(removal);
        this.#notify("remove", removal.title, toError(e));
      }
    } finally {
      this.#endRemoval(id);
    }
  }

  // ---------- 추가 ----------

  add(task: NewTask, listId = this.listId) {
    if (!listId) return;
    const draft: Draft = {
      ...task,
      key: crypto.randomUUID(),
      listId,
      error: null,
      seen: this.#sameIds(listId, task),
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
    writeSaved(DRAFTS_KEY, drafts);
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
    this.#setDrafts(this.drafts.filter((d) => d.key !== key).map((d) => markSeen(d, task)));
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
        this.#setList(listId, [created, ...rest]);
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

const markSeen = (d: Draft, task: Task): Draft =>
  d.seen && sameContent(d, task) ? { ...d, seen: [...d.seen, task.id] } : d;

function writeSaved(key: string, items: unknown[]) {
  if (items.length) localStorage.setItem(key, JSON.stringify(items));
  else localStorage.removeItem(key);
}

/** 지난번에 저장하지 못한 추가·수정. 보내는 중에 꺼졌으면 들어갔는지 알 수 없으므로 실패로 보여 준다. */
function readSaved<T extends { error: GoogleError | null }>(key: string): T[] {
  try {
    const saved = JSON.parse(localStorage.getItem(key) ?? "[]") as T[];
    return saved.map((d) => ({ ...d, error: d.error ?? { code: "interrupted", detail: null } }));
  } catch {
    return [];
  }
}

export const store = new TaskStore();
