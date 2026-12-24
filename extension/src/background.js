// Põe o filtro nas abas. Só entra em uma página quando há filtro para ela, para
// não gastar memória à toa. O navegador desliga este script quando não há nada a
// fazer.
import "./core.js";
import { TAB_PREFIX, forgetTab, isPaused, load, moveTab, save, setPaused } from "./store.js";

const HIDDEN_TABS_DELAY = 250;

const { emptyState, pieces, withArea, withoutArea } = globalThis.PenumbraCore;

const run = async (tabId, func, ...args) => {
  const [{ result }] = await chrome.scripting.executeScript({
    target: { tabId },
    injectImmediately: true,
    func,
    args,
  });
  return result;
};

const applyInPage = (parts) => {
  globalThis.penumbraLite?.apply(parts);
  return Boolean(globalThis.penumbraLite);
};

/**
 * Desenha na aba o que está guardado para ela. `mayNeedClearing` diz se a página
 * pode ter um filtro antigo, que precisa sair.
 */
async function refresh(tabId, mayNeedClearing) {
  const tab = await chrome.tabs.get(tabId);
  if (tab.discarded) return;
  const parts = (await isPaused()) ? [] : pieces(await load(tabId));
  if (parts.length === 0 && !mayNeedClearing) return;
  const present = await run(tabId, applyInPage, parts);
  if (present || parts.length === 0) return;
  await chrome.scripting.executeScript({
    target: { tabId },
    injectImmediately: true,
    files: ["page.js"],
  });
  await run(tabId, applyInPage, parts);
}

// Uma atualização por vez em cada aba. Cada uma lê o que está guardado na hora,
// então basta uma na fila, mesmo com o slider mudando sem parar.
const running = new Map();
const waiting = new Map();

function update(tabId, mayNeedClearing = false) {
  if (waiting.has(tabId)) {
    waiting.set(tabId, waiting.get(tabId) || mayNeedClearing);
    return;
  }
  waiting.set(tabId, mayNeedClearing);
  const turn = (running.get(tabId) ?? Promise.resolve())
    .then(() => {
      const clear = waiting.get(tabId);
      waiting.delete(tabId);
      return refresh(tabId, clear);
    })
    // A aba fechou, ou é uma página em que o navegador não aceita extensões.
    .catch(() => {})
    .finally(() => {
      if (running.get(tabId) === turn) running.delete(tabId);
    });
  running.set(tabId, turn);
}

// As abas à vista mudam na hora. As escondidas esperam o slider parar.
let hiddenTimer;
let hiddenNeedClearing = false;

async function updateAll(mayNeedClearing) {
  hiddenNeedClearing ||= mayNeedClearing;
  clearTimeout(hiddenTimer);
  hiddenTimer = setTimeout(async () => {
    const clear = hiddenNeedClearing;
    hiddenNeedClearing = false;
    for (const { id } of await chrome.tabs.query({ active: false })) update(id, clear);
  }, HIDDEN_TABS_DELAY);
  for (const { id } of await chrome.tabs.query({ active: true })) update(id, mayNeedClearing);
}

chrome.storage.onChanged.addListener((updates) => {
  for (const [key, { oldValue, newValue }] of Object.entries(updates)) {
    if (key === "paused" || key === "multi") updateAll(true);
    if (key === "shared") updateAll(pieces(oldValue ?? emptyState()).length > 0);
    if (key.startsWith(TAB_PREFIX) && newValue) update(Number(key.slice(TAB_PREFIX.length)), true);
  }
});

chrome.webNavigation.onCommitted.addListener(({ tabId, frameId, transitionQualifiers }) => {
  // Ao voltar, a página pode reaparecer com o filtro que tinha antes.
  if (frameId === 0) update(tabId, transitionQualifiers.includes("forward_back"));
});

chrome.tabs.onRemoved.addListener((tabId) => {
  forgetTab(tabId);
});

chrome.tabs.onReplaced?.addListener(moveTab);

chrome.commands.onCommand.addListener(async (command) => {
  if (command === "toggle-pause") await setPaused(!(await isPaused()));
});

// O ajuste com o mouse acontece na página, que não sabe em qual aba está.
const changes = { "save-area": withArea, "remove-area": withoutArea };

// Uma mudança por vez, para uma não apagar a outra.
let changing = Promise.resolve();
chrome.runtime.onMessage.addListener(({ type, area }, { tab }) => {
  if (!tab || !Object.hasOwn(changes, type)) return;
  changing = changing
    .then(async () => save(tab.id, changes[type](await load(tab.id), area)))
    .catch(console.error);
});

// Depois de instalar ou atualizar, as abas abertas podem ter um filtro da versão
// anterior, que não responde mais.
chrome.runtime.onInstalled.addListener(async () => {
  for (const tab of await chrome.tabs.query({})) {
    if (tab.discarded) continue;
    run(tab.id, () => document.querySelector("penumbra-lite")?.remove())
      .catch(() => {})
      .then(() => update(tab.id));
  }
});
