import __wbg_init, { detect_wiiu_region, patch } from "$wasm/fp_web_patcher";

import { type WorkerRequest } from "$lib/patch";

self.onmessage = (e: MessageEvent<WorkerRequest>) => {
  __wbg_init()
    .then(() => {
      const req = e.data;
      switch (req.kind) {
        case "detect":
          postMessage({
            ok: true,
            kind: "detect",
            region: detect_wiiu_region(req.input),
          });
          return;
        case "patch": {
          const data = patch(req.settings);
          postMessage(
            { ok: true, kind: "patch", data },
            { transfer: [data.buffer as ArrayBuffer] },
          );
          return;
        }
      }
    })
    .catch((e: unknown) => {
      console.error(e);
      postMessage({
        ok: false,
        error:
          e instanceof WebAssembly.RuntimeError
            ? "internal patcher error (details in the browser console)"
            : e instanceof Error
              ? e.message
              : String(e),
      });
    });
};

self.onerror = (e) => {
  console.error("Worker error: ", e);
};
