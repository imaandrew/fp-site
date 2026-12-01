<script lang="ts">
  import { Alert, GradientButton, Spinner } from "flowbite-svelte";
  import { CloseCircleSolid } from "flowbite-svelte-icons";
  import { getContext } from "svelte";
  import { slide } from "svelte/transition";

  import type { PatcherState } from "$lib/patcherState.svelte";

  const patcher = getContext<PatcherState>("patcher");
  let { buildFn }: { buildFn: () => void } = $props();
</script>

<div class="w-full">
  <GradientButton
    color="greenToBlue"
    size="xl"
    class="w-full"
    disabled={patcher.disableButton}
    onclick={() => {
      buildFn();
    }}
  >
    {#if patcher.building}
      <Spinner class="me-3" size="4" color="green" />
    {/if}
    {patcher.buttonText}
  </GradientButton>

  {#if patcher.isAlertVisible}
    <Alert
      dismissable
      bind:alertStatus={patcher.isAlertVisible}
      transition={slide}
      color="red"
      class="mt-4"
    >
      {#snippet icon()}
        <CloseCircleSolid class="h-5 w-5" />
      {/snippet}
      {patcher.alertText}
    </Alert>
  {/if}
</div>
