import { readFile } from "node:fs/promises";
import { setTimeout } from "node:timers/promises";

const { CWS_TOKEN, CWS_PUBLISHER_ID, CWS_ITEM_ID } = process.env;
const zip = process.argv[2];
if (!CWS_TOKEN || !/^[a-z0-9_-]+$/i.test(CWS_PUBLISHER_ID ?? "") ||
    !/^[a-p]{32}$/.test(CWS_ITEM_ID ?? "") || !zip) {
  throw new Error("Expected a Web Store token, publisher ID, item ID and extension ZIP");
}
const base = "https://chromewebstore.googleapis.com";
const item = `v2/publishers/${CWS_PUBLISHER_ID}/items/${CWS_ITEM_ID}`;

async function request(path, { method = "GET", type, body } = {}) {
  const headers = { Authorization: `Bearer ${CWS_TOKEN}` };
  if (type) headers["Content-Type"] = type;
  const response = await fetch(`${base}/${path}`, {
    method, headers, body, redirect: "error", signal: AbortSignal.timeout(30_000),
  });
  if (!response.ok) throw new Error(`Chrome Web Store ${path.split(":").at(-1)} failed (HTTP ${response.status})`);
  return response.json();
}

let { uploadState } = await request(`upload/${item}:upload`, {
  method: "POST", type: "application/zip", body: await readFile(zip),
});
for (let attempt = 0; ["IN_PROGRESS", "UPLOAD_IN_PROGRESS"].includes(uploadState) && attempt < 20; attempt++) {
  await setTimeout(3_000);
  ({ lastAsyncUploadState: uploadState } = await request(`${item}:fetchStatus`));
}
if (uploadState !== "SUCCEEDED") throw new Error("Chrome Web Store did not finish processing the upload successfully");
await request(`${item}:publish`, {
  method: "POST", type: "application/json",
  body: JSON.stringify({ publishType: "DEFAULT_PUBLISH", skipReview: false }),
});
console.log("Submitted to Chrome Web Store review.");
