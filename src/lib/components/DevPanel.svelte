<script lang="ts">
  // 개발 빌드에서만 불러온다 (+page.svelte). 1·2단계 검증용 조작을 여기로 옮겨 두었다.
  import { onMount } from "svelte";
  import { auth, desktop, devFlags, on } from "$lib/api.svelte";
  import { demoPhoneEdit, isTauri } from "$lib/demo";
  import { errorText, toError } from "$lib/errors";
  import { ko } from "$lib/strings";
  import { store } from "$lib/tasks.svelte";
  import type { PinMethod, PinStatus } from "$lib/types";

  let { onclose, onreload }: { onclose: () => void; onreload: () => void } = $props();
  let pin = $state<PinStatus | null>(null);
  let note = $state("");
  const methods = [null, "owner", "parent", "bottom"] as const;

  onMount(() => {
    void desktop.status().then((s) => (pin = s));
    return on<PinStatus>("desktop-status", (s) => (pin = s));
  });

  const setMethod = async (m: PinMethod | null) => (pin = await desktop.setMethod(m));

  async function run(fn: () => Promise<string>) {
    note = "";
    try {
      note = await fn();
    } catch (e) {
      note = errorText(toError(e));
    }
  }
  const syncNow = () =>
    run(async () => {
      const before = store.fullLoads;
      const error = await store.sync();
      if (error) throw error;
      return store.fullLoads === before ? ko.dev.syncSame : ko.dev.syncChanged;
    });
  const verify = () => run(async () => ko.dev.verifyOk((await auth.verify()).task_lists));
  const tamper = (mode: "expire" | "corrupt") =>
    run(async () => {
      await auth.tamper(mode);
      return ko.dev.tampered;
    });
</script>

<section>
  <div class="row">
    <h2>{ko.dev.title}</h2>
    <button onclick={onclose}>{ko.dev.close}</button>
  </div>
  <label><input type="checkbox" bind:checked={devFlags.demo} onchange={onreload} /> {ko.dev.demo}</label>
  <label><input type="checkbox" bind:checked={devFlags.failWrites} /> {ko.dev.failWrites}</label>
  <label><input type="checkbox" bind:checked={devFlags.loseReply} /> {ko.dev.loseReply}</label>
  <label><input type="checkbox" bind:checked={devFlags.offline} /> {ko.dev.offline}</label>
  <div class="row">
    <button onclick={syncNow}>{ko.dev.syncNow}</button>
    {#if devFlags.demo || !isTauri}<button onclick={demoPhoneEdit}>{ko.dev.phoneEdit}</button>{/if}
  </div>
  <h3>{ko.dev.pin}</h3>
  <div class="row">
    {#each methods as m (m)}
      <button class:on={pin && pin.requested === m} onclick={() => setMethod(m)}>
        {m ? ko.dev.pinMethods[m] : ko.dev.pinAuto}
      </button>
    {/each}
  </div>
  <p>
    {ko.dev.pinActive}: {pin?.active ? ko.dev.pinMethods[pin.active] : ko.dev.pinNone} ·
    {ko.dev.pinLayout}: {pin?.layout ?? "-"} ·
    {ko.dev.inputMode}: {pin?.input_mode ? ko.dev.on : ko.dev.off}
    {#if pin?.failures.length}<br />{ko.dev.pinFailures}: {pin.failures.join(" / ")}{/if}
  </p>
  <h3>{ko.dev.token}</h3>
  <div class="row">
    <button onclick={verify}>{ko.dev.verify}</button>
    <button onclick={() => tamper("expire")}>{ko.dev.expire}</button>
    <button onclick={() => tamper("corrupt")}>{ko.dev.corrupt}</button>
  </div>
  {#if note}<p>{note}</p>{/if}
</section>

<style>
  section {
    flex: none;
    margin: 0 10px 6px;
    padding: 10px 12px;
    border: 1px dashed var(--line);
    border-radius: 10px;
    background: var(--menu);
    font-size: 12px;
  }

  h2,
  h3 {
    flex: 1;
    margin: 0;
    font-size: 12px;
  }

  h3 {
    margin: 8px 0 4px;
  }

  p {
    margin: 4px 0 0;
    color: var(--muted);
  }

  label {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 0;
  }

  .row {
    display: flex;
    gap: 4px;
  }

  button {
    padding: 3px 8px;
    border: 1px solid var(--line);
    border-radius: 6px;
  }

  button.on {
    border-color: var(--lamp);
    color: var(--lamp);
  }
</style>
