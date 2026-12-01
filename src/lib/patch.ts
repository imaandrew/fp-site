import type { PatcherSettings, Region } from "$wasm/fp_web_patcher";

interface WorkerFailed {
  ok: false;
  error: string;
}

interface PatchWorkerSucceeded {
  ok: true;
  kind: "patch";
  data: Uint8Array;
}

interface DetectWorkerSucceeded {
  ok: true;
  kind: "detect";
  region: Region;
}

type WorkerSucceeded = PatchWorkerSucceeded | DetectWorkerSucceeded;

type PatchWorkerResponse = WorkerFailed | WorkerSucceeded;

export type WorkerRequest =
  | { kind: "detect"; input: Uint8Array }
  | { kind: "patch"; settings: PatcherSettings };

async function fireWorker(req: WorkerRequest): Promise<WorkerSucceeded> {
  const worker = new Worker(new URL("./worker.ts", import.meta.url), {
    type: "module",
  });
  try {
    return await new Promise<WorkerSucceeded>((resolve, reject) => {
      worker.onmessage = ({ data }: MessageEvent<PatchWorkerResponse>) => {
        if (data.ok) {
          resolve(data);
        } else {
          reject(new Error(data.error));
        }
      };
      worker.onerror = (e) => {
        reject(new Error(e.message || "worker failed to load"));
      };
      worker.onmessageerror = () => {
        reject(new Error("could not read worker response"));
      };
      worker.postMessage(req);
    });
  } finally {
    worker.terminate();
  }
}

export async function runPatch(settings: PatcherSettings): Promise<Uint8Array> {
  const resp = await fireWorker({ kind: "patch", settings });
  if (resp.kind === "patch") {
    return resp.data;
  }

  throw new Error("invalid response from patch worker");
}

export async function detectRegion(input: Uint8Array): Promise<Region> {
  const resp = await fireWorker({ kind: "detect", input });
  if (resp.kind === "detect") {
    return resp.region;
  }

  throw new Error("invalid response from detect worker");
}
