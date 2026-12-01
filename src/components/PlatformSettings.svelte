<script lang="ts">
  import { Checkbox, Input, Label } from "flowbite-svelte";
  import { getContext } from "svelte";
  import { slide } from "svelte/transition";

  import type { PatcherState } from "$lib/patcherState.svelte";

  const patcher = getContext<PatcherState>("patcher");
</script>

<div class="grid w-full grid-cols-[auto_1fr] items-center gap-x-3 gap-y-4">
  <Label for="outfile" class="whitespace-nowrap">Output file</Label>
  <Input type="text" id="outfile" bind:value={patcher.outFileName} required />

  {#if patcher.options?.platform === "wii"}
    <div
      transition:slide
      class="col-span-2 grid grid-cols-subgrid items-center gap-y-4"
    >
      <Label for="channelName" class="whitespace-nowrap">Channel name</Label>
      <Input
        type="text"
        id="channelName"
        bind:value={patcher.options.channelName}
        required
      />
      <Label for="titleId" class="whitespace-nowrap">Title ID</Label>
      <Input
        type="text"
        id="titleId"
        bind:value={patcher.options.titleId}
        required
        maxlength={4}
      />
    </div>
  {/if}

  {#if patcher.options?.platform === "wiiu"}
    <div transition:slide class="col-span-2 flex flex-wrap gap-x-6 gap-y-2">
      <Checkbox bind:checked={patcher.options.enableDarkFilter}>
        Dark filter
      </Checkbox>
      <Checkbox bind:checked={patcher.options.enableWidescreen}>
        Widescreen
      </Checkbox>
    </div>
  {/if}
</div>
