import assert from "node:assert/strict";

export function verifyFFmpeg(digest) {
  assert([
    "7491af2d1d44f695d7c169db5f12b51d61667d585619dea75d3a0fc96215a5f1",
    // Gyan.FFmpeg.Essentials 9.1, verified against the WinGet archive digest.
    "ed8f66cb877087a96f5bbb40a2944f0e764f2ad8870d5cb647360d912e62bc07",
  ].includes(digest), "Unrecognized FFmpeg fixture generator");
}
