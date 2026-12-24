// Monta dist/chrome e dist/firefox a partir de src. Só o manifesto muda.
import { cp, readFile, rm, writeFile } from "node:fs/promises";

const at = (path) => new URL(path, import.meta.url);
const manifest = JSON.parse(await readFile(at("src/manifest.json"), "utf8"));

const extras = {
  chrome: {
    minimum_chrome_version: "120",
    background: { service_worker: "background.js", type: "module" },
  },
  firefox: {
    background: { scripts: ["background.js"], type: "module" },
    browser_specific_settings: {
      gecko: {
        id: "penumbra-lite@matheuslobo.github.io",
        strict_min_version: "142.0",
        data_collection_permissions: { required: ["none"] },
      },
    },
  },
};

await rm(at("dist"), { recursive: true, force: true });
for (const [browser, extra] of Object.entries(extras)) {
  await cp(at("src"), at(`dist/${browser}`), { recursive: true });
  const content = JSON.stringify({ ...manifest, ...extra }, null, 2);
  await writeFile(at(`dist/${browser}/manifest.json`), `${content}\n`);
}
