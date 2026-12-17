<script lang="ts">
  import { errorText } from "$lib/errors";
  import { ko } from "$lib/strings";
  import type { AuthStatus, GoogleError } from "$lib/types";

  let {
    status,
    error,
    onlogin,
    oncancel,
  }: {
    status: AuthStatus;
    error: GoogleError | null;
    onlogin: () => void;
    oncancel: () => void;
  } = $props();
</script>

<div class="sign-in">
  {#if !status.configured}
    <h1>{ko.auth.notConfigured}</h1>
    <p>{ko.auth.notConfiguredSub}</p>
  {:else if status.state === "signing_in"}
    <h1>{ko.auth.waiting}</h1>
    <p>{ko.auth.waitingSub}</p>
    <button class="secondary" onclick={oncancel}>{ko.auth.cancel}</button>
  {:else}
    <h1>{ko.auth.welcome}</h1>
    <p>{ko.auth.welcomeSub}</p>
    <button class="primary" onclick={onlogin}>{ko.auth.login}</button>
    {#if error}
      <p class="error" role="alert" title={error.detail}>{errorText(error)}</p>
    {/if}
  {/if}
</div>

<style>
  .sign-in {
    padding: 34px 26px;
    word-break: keep-all;
  }

  h1 {
    margin: 0 0 6px;
    font-size: 17px;
    line-height: 1.45;
  }

  p {
    margin: 0;
    line-height: 1.55;
    color: var(--soft);
  }

  button {
    margin-top: 20px;
    height: 38px;
    padding: 0 26px;
    border-radius: 8px;
    font-weight: 700;
  }

  .primary {
    background: var(--lamp);
    color: #2b1c08;
  }

  .primary:hover {
    background: #ffdf9f;
  }

  .secondary {
    border: 1px solid var(--line);
  }

  .secondary:hover {
    background: rgb(255 255 255 / 0.1);
  }

  .error {
    margin-top: 16px;
    color: var(--late);
  }
</style>
