import type { Region, ResultType } from "$wasm/fp_web_patcher";

import { ROM_CRC } from "./constants";
import { detectRegion } from "./patch";
import { getCrc } from "./util";

export type Platform = "n64" | "wii" | "wiiu";

export interface N64Options {
  platform: "n64";
  region: Region;
  romHashMessage: string;
}

export interface WiiOptions {
  platform: "wii";
  region: Region;
  romHashMessage: string;
  titleId: string;
  channelName: string;
}

export interface WiiUOptions {
  platform: "wiiu";
  region: Region;
  romHashMessage: string;
  resultType: ResultType;
  enableDarkFilter: boolean;
  enableWidescreen: boolean;
}

export type PlatformOptions = N64Options | WiiOptions | WiiUOptions;

export async function detectOptions(
  input: Uint8Array,
  fileName: string,
): Promise<PlatformOptions | null> {
  const crc = getCrc(input);
  switch (crc) {
    case ROM_CRC.US_Z64:
    case ROM_CRC.US_V64:
    case ROM_CRC.US_N64:
      return {
        platform: "n64",
        region: "us",
        romHashMessage: "Valid US ROM",
      };
    case ROM_CRC.JP_Z64:
    case ROM_CRC.JP_V64:
    case ROM_CRC.JP_N64:
      return {
        platform: "n64",
        region: "jp",
        romHashMessage: "Valid JP ROM",
      };
    case ROM_CRC.US_WAD:
      return {
        platform: "wii",
        region: "us",
        romHashMessage: "Valid US WAD",
        titleId: "FPUS",
        channelName: "fp-us",
      };
    case ROM_CRC.JP_WAD:
      return {
        platform: "wii",
        region: "jp",
        romHashMessage: "Valid JP WAD",
        titleId: "FPJP",
        channelName: "fp-jp",
      };
    default: {
      const ext = fileName.toLowerCase().split(".").pop();
      if (ext !== "zip" && ext !== "tar") return null;
      return {
        platform: "wiiu",
        region: await detectRegion(input),
        romHashMessage: "Wii U Archive",
        resultType: ext,
        enableDarkFilter: false,
        enableWidescreen: false,
      };
    }
  }
}
