<script lang="ts">
  import { Fileupload, Helper, Label } from "flowbite-svelte";
  import { getContext } from "svelte";

  import type { PatcherState } from "$lib/patcherState.svelte";
  import { detectOptions } from "$lib/platform";
  import { readFileAsUint8Array } from "$lib/util";

  const patcher = getContext<PatcherState>("patcher");
  const MAX_INPUT_SIZE = 70000000;

  async function handleFileSelect(event: Event) {
    patcher.isAlertVisible = false;
    const target = event.target as HTMLInputElement;
    const f = target.files?.[0];
    if (!f) {
      return;
    }
    if (f.size >= MAX_INPUT_SIZE) {
      patcher.clearInput();
      patcher.showError("File too big");
      return;
    }
    try {
      patcher.inputData = await readFileAsUint8Array(f);
      let selectSeq = 0;
      const seq = ++selectSeq;
      const opts = await detectOptions(patcher.inputData, f.name);
      if (seq === selectSeq) patcher.options = opts;
    } catch (e: unknown) {
      patcher.clearInput();
      patcher.showError(e instanceof Error ? e.message : String(e));
    }
  }
</script>

<div class="w-full">
  <Label for="fileInput" class="flex items-center pb-2">
    {patcher.inputData.length === 0
      ? "Choose base file"
      : (patcher.options?.romHashMessage ?? "Unknown base file")}
    <button onclick={() => (patcher.infoModalOpen = true)}>
      <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 24 24"
        fill="currentColor"
        class="ml-1 h-4 w-4"
      >
        <path
          fill-rule="evenodd"
          d="M2.25 12c0-5.385 4.365-9.75 9.75-9.75s9.75 4.365 9.75 9.75-4.365 9.75-9.75 9.75S2.25 17.385 2.25 12zm11.378-3.917c-.89-.777-2.366-.777-3.255 0a.75.75 0 01-.988-1.129c1.454-1.272 3.776-1.272 5.23 0 1.513 1.324 1.513 3.518 0 4.842a3.75 3.75 0 01-.837.552c-.676.328-1.028.774-1.028 1.152v.75a.75.75 0 01-1.5 0v-.75c0-1.279 1.06-2.107 1.875-2.502.182-.088.351-.199.503-.331.83-.727.83-1.857 0-2.584zM12 18a.75.75 0 100-1.5.75.75 0 000 1.5z"
          clip-rule="evenodd"
        />
      </svg>
      <span class="sr-only">Show file format information</span>
    </button>
  </Label>
  <Fileupload id="fileInput" class="mb-1" onchange={handleFileSelect} />
  <Helper>Z64, WAD, ZIP, or TAR.</Helper>
</div>
