<script lang="ts">
  import { onMount, setContext } from "svelte";

  import { runPatch } from "$lib/patch";
  import { buildSettings } from "$lib/patch.settings";
  import { PatcherState } from "$lib/patcherState.svelte";
  import { getLatestTag, getS3File, saveUint8ArrayToFile } from "$lib/util";

  import BuildControls from "./components/BuildControls.svelte";
  import FileUploader from "./components/FileUploader.svelte";
  import Footer from "./components/Footer.svelte";
  import InfoModal from "./components/InfoModal.svelte";
  import PlatformSettings from "./components/PlatformSettings.svelte";

  const patcher = new PatcherState();
  setContext("patcher", patcher);

  onMount(async () => {
    try {
      patcher.tag = await getLatestTag();
    } catch (error) {
      patcher.showError(error instanceof Error ? error.message : String(error));
    }
  });

  async function buildFp() {
    patcher.isAlertVisible = false;
    const options = $state.snapshot(patcher.options);
    if (options == null) return;
    if (
      options.platform === "wii" &&
      !/^[A-Za-z0-9]{4}$/.test(options.titleId)
    ) {
      patcher.showError("title id must be exactly 4 ascii characters");
      return;
    }
    patcher.building = true;

    try {
      const romPatch = await getS3File(
        `fp/${patcher.tag}/${options.region}.xdelta`,
      );
      const settings = await buildSettings(
        options,
        patcher.inputData,
        romPatch,
      );
      saveUint8ArrayToFile(await runPatch(settings), patcher.outFileName);
    } catch (error) {
      patcher.showError(error instanceof Error ? error.message : String(error));
    } finally {
      patcher.reset();
    }
  }
</script>

<main class="flex min-h-screen flex-col items-center justify-center px-4 py-8">
  <div
    class="flex w-full max-w-md flex-col gap-6 rounded-lg border border-sky-500 p-6 sm:p-8 dark:text-white"
  >
    <header class="text-center">
      <h1 class="text-4xl font-bold">fp web patcher</h1>
      <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">
        current fp version: {patcher.tag || "loading..."}
      </p>
    </header>

    <FileUploader />

    <InfoModal />

    <PlatformSettings />

    <BuildControls buildFn={buildFp} />
  </div>

  <Footer />
</main>
