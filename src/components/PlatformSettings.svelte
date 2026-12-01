<script lang="ts">
  import { Checkbox, Input } from "flowbite-svelte";
  import { getContext } from "svelte";
  import { slide } from "svelte/transition";

  import type { PatcherState } from "$lib/patcherState.svelte";

  const patcher = getContext<PatcherState>("patcher");
</script>

<div class="platform-settings mb-6 grid gap-1">
  <div class="flex items-center py-5 whitespace-nowrap">
    <p class="mr-3 text-left">Output file:</p>
    <Input type="text" id="outfile" bind:value={patcher.outFileName} required />
  </div>
  {#if patcher.options?.platform === "wii"}
    <div transition:slide>
      <div class="flex items-center pb-5 whitespace-nowrap">
        <p class="mr-3 text-left">Channel name:</p>
        <Input type="text" bind:value={patcher.options.channelName} required />
      </div>
      <div class="flex items-center pb-5 whitespace-nowrap">
        <p class="mr-3 text-left">Title ID:</p>
        <Input
          type="text"
          bind:value={patcher.options.titleId}
          required
          maxlength={4}
        />
      </div>
    </div>
  {/if}
  {#if patcher.options?.platform === "wiiu"}
    <div transition:slide class="space-y-4">
      <Checkbox bind:checked={patcher.options.enableDarkFilter}>
        Dark filter
      </Checkbox>
      <Checkbox bind:checked={patcher.options.enableWidescreen}>
        Widescreen
      </Checkbox>
    </div>
  {/if}
</div>
