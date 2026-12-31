const RAP_INDEX = 2;
const VALUE_INDEX = 4;
const PROJECTED_INDEX = 7;
const RARE_INDEX = 8;
const NAME_INDEX = 0;

export const CARDS = ".item-card-container, .trade-request-item";

let itemValues = null;
let hiddenParts = [];

export async function loadSaved() {
  const saved = await chrome.storage.local.get(["itemValues", "settings"]);
  itemValues = saved.itemValues ?? null;
  hiddenParts = saved.settings?.hiddenParts ?? [];
}

export function hasItemValues() {
  return itemValues !== null;
}

export function isShown(part) {
  return !hiddenParts.includes(part);
}

export function findItem(item) {
  const items = item.isBundle ? itemValues.bundles : itemValues.assets;
  const entry =
    items[item.id] ??
    (item.name && Object.values(itemValues.bundles).find((bundle) => bundle[NAME_INDEX] === item.name));
  if (!entry) return null;

  return {
    rap: entry[RAP_INDEX],
    value: entry[VALUE_INDEX],
    isProjected: entry[PROJECTED_INDEX] === 1,
    isRare: entry[RARE_INDEX] === 1,
  };
}

export function readItemPath(path) {
  const match = path?.match(/\/(catalog|bundles?)\/(\d+)/);

  return match ? { id: match[2], isBundle: match[1] !== "catalog" } : null;
}

export function readCard(card) {
  const link = card.querySelector('a[href*="/catalog/"], a[href*="/bundles/"], a[href*="/bundle/"]');

  return readItemPath(link?.pathname);
}

export function buildItemUrl(item) {
  return `https://www.rolimons.com/${item.isBundle ? "bundle" : "item"}/${item.id}`;
}

export function buildPlayerUrl(userId) {
  return `https://www.rolimons.com/player/${userId}`;
}

export function readAmount(element) {
  return Number(element?.textContent.replace(/[^0-9]/g, "")) || 0;
}

export function imageUrl(name) {
  return chrome.runtime.getURL(`images/${name}`);
}

export function isDarkMode() {
  return !document.getElementById("rbx-body")?.classList.contains("light-theme");
}

export function createElement(tag, className, style = {}) {
  const element = document.createElement(tag);
  element.className = className;
  Object.assign(element.style, style);

  return element;
}

export async function fetchJson(url, options) {
  const response = await fetch(url, options);
  if (!response.ok) throw new Error(`${new URL(url).host} answered ${response.status}`);

  return response.json();
}
