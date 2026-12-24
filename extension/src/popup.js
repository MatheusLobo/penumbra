// O painel que abre no botão da extensão.
import "./core.js";
import { isMulti, isPaused, load, save, setMulti, setPaused } from "./store.js";

const { MAX_LEVEL, clampLevel, nextNumber, withoutArea } = globalThis.PenumbraCore;
const NEW_AREA_LEVEL = 60;
const ALL_SITES = { origins: ["<all_urls>"] };

const $ = (id) => document.getElementById(id);
const t = (key, ...values) => chrome.i18n.getMessage(key, values);

let tab;
let viewport;
let state;
let multi;
let paused;

function translate(node) {
  for (const target of node.querySelectorAll("[data-i18n]")) {
    target.textContent = t(target.dataset.i18n);
  }
}

// O slider muda mais rápido do que dá para gravar. Só a última escolha importa.
let saving = null;
let changed = false;
function store() {
  changed = true;
  saving ??= (async () => {
    while (changed) {
      changed = false;
      await save(tab.id, state);
    }
    saving = null;
  })();
  return saving;
}

function filterCard(filter, name) {
  const card = $("filter").content.cloneNode(true).firstElementChild;
  translate(card);
  const [toggle, slider] = card.querySelectorAll("input");
  const output = card.querySelector("output");
  card.querySelector("strong").textContent = name;
  toggle.checked = filter.enabled;
  slider.max = MAX_LEVEL;
  slider.value = filter.level;
  slider.ariaLabel = t("levelOf", name);

  const show = () => {
    card.classList.toggle("off", !filter.enabled);
    output.textContent = `${filter.level}%`;
  };
  toggle.addEventListener("change", () => {
    filter.enabled = toggle.checked;
    show();
    store();
  });
  slider.addEventListener("input", () => {
    filter.level = clampLevel(slider.value);
    show();
    store();
  });
  show();
  return card;
}

function pageCard() {
  const card = filterCard(state.page, t("wholePage"));
  card.querySelector("small").textContent = t(multi ? "onThisTab" : "onEveryTab");
  card.querySelector(".actions").remove();
  return card;
}

function areaCard(area) {
  const card = filterCard(area, t("area", String(area.number)));
  const width = Math.round((area.rect.right - area.rect.left) * viewport.width);
  const height = Math.round((area.rect.bottom - area.rect.top) * viewport.height);
  card.querySelector("small").textContent = `${width} × ${height}`;
  card.querySelector(".adjust").addEventListener("click", () => edit({ ...area, enabled: true }));
  card.querySelector(".remove").addEventListener("click", () => {
    state = withoutArea(state, area);
    renderFilters();
    store();
  });
  return card;
}

function renderFilters() {
  $("filters").replaceChildren(pageCard(), ...state.areas.map(areaCard));
}

function renderPause() {
  $("pause").textContent = t(paused ? "resume" : "pause");
  $("pause").classList.toggle("primary", paused);
}

/** Continua na página: o painel fecha para a pessoa poder usar o mouse. */
async function edit(area) {
  await saving;
  if (paused) await setPaused(false);
  await chrome.scripting.executeScript({
    target: { tabId: tab.id },
    files: ["core.js", "page.js", "editor.js"],
  });
  await chrome.scripting.executeScript({
    target: { tabId: tab.id },
    func: (...args) => globalThis.penumbraLiteEdit(...args),
    args: [state, area],
  });
  window.close();
}

async function setupPermission() {
  $("permission").hidden = await chrome.permissions.contains(ALL_SITES);
  $("allow").addEventListener("click", async () => {
    $("permission").hidden = await chrome.permissions.request(ALL_SITES);
  });
}

async function setupShortcut() {
  const commands = await chrome.commands.getAll();
  const shortcut = commands.find(({ name }) => name === "toggle-pause")?.shortcut;
  $("shortcut").hidden = !shortcut;
  $("shortcut").textContent = t("shortcut", shortcut ?? "");
}

function setupMulti() {
  $("multi").checked = multi;
  $("multi").addEventListener("change", async () => {
    await saving;
    multi = $("multi").checked;
    await setMulti(multi);
    state = await load(tab.id);
    renderFilters();
  });
}

/**
 * Fecha o ajuste com o mouse, se estiver aberto, e devolve o tamanho da página.
 * Não devolve nada quando o navegador não deixa entrar nela.
 */
async function enterPage() {
  try {
    const [{ result }] = await chrome.scripting.executeScript({
      target: { tabId: tab.id },
      injectImmediately: true,
      func: () => {
        globalThis.penumbraLiteCloseEditor?.();
        return { width: innerWidth, height: innerHeight };
      },
    });
    return result;
  } catch {
    return null;
  }
}

async function start() {
  document.documentElement.lang = chrome.i18n.getUILanguage();
  translate(document);
  [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  viewport = await enterPage();
  if (!viewport) {
    $("unsupported").hidden = false;
    return;
  }
  [state, multi, paused] = await Promise.all([load(tab.id), isMulti(), isPaused()]);

  renderFilters();
  renderPause();
  setupMulti();
  await Promise.all([setupPermission(), setupShortcut()]);

  $("new-area").addEventListener("click", () =>
    edit({ number: nextNumber(state), enabled: true, level: NEW_AREA_LEVEL }),
  );
  $("pause").addEventListener("click", () => setPaused(!paused));
  chrome.storage.onChanged.addListener((changes, area) => {
    if (area !== "session" || !changes.paused) return;
    paused = changes.paused.newValue;
    renderPause();
  });
  $("controls").hidden = false;
}

start();
