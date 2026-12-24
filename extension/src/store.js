// Onde as escolhas ficam guardadas.
//
// - `shared`, em disco: o filtro de todas as abas.
// - `multi`, em disco: a opção "Multiabas". Só com ela cada aba tem o seu filtro.
// - `tab:<id>`, na memória do navegador: o filtro de uma aba. Some com a aba.
// - `paused`, na memória do navegador: pausa todos os filtros.
import "./core.js";

const { emptyState } = globalThis.PenumbraCore;
const { local, session } = chrome.storage;

export const TAB_PREFIX = "tab:";
const tabKey = (tabId) => TAB_PREFIX + tabId;

const read = async (area, key) => (await area.get(key))[key];

export const isMulti = async () => Boolean(await read(local, "multi"));
export const setMulti = (multi) => local.set({ multi });

export const isPaused = async () => Boolean(await read(session, "paused"));
export const setPaused = (paused) => session.set({ paused });

/** O filtro que vale em uma aba. Sem um só dela, vale o de todas. */
export async function load(tabId) {
  const own = (await isMulti()) && (await read(session, tabKey(tabId)));
  return own || (await read(local, "shared")) || emptyState();
}

export async function save(tabId, state) {
  if (await isMulti()) await session.set({ [tabKey(tabId)]: state });
  else await local.set({ shared: state });
}

export const forgetTab = (tabId) => session.remove(tabKey(tabId));

export async function moveTab(newId, oldId) {
  const state = await read(session, tabKey(oldId));
  if (state) await session.set({ [tabKey(newId)]: state });
  await forgetTab(oldId);
}
