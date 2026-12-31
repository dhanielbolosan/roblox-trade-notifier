import { formatNumber } from "../trade-math.js";
import { buildPlayerUrl, createElement, fetchJson, findItem, isShown } from "./page.js";
import { createIcon } from "./values.js";

const INVENTORY_URL = "https://inventory.roblox.com/v1/users";
const BUNDLES_URL = "https://catalog.roblox.com/v1/users";
const CHIP_CLASS =
  "notifier-total relative clip cursor-pointer flex justify-center items-center radius-circle stroke-none " +
  "padding-left-medium padding-right-medium height-800 text-label-medium bg-shift-300 content-action-utility";

async function fetchPages(listUrl) {
  const items = [];
  let cursor = "";
  do {
    const page = await fetchJson(`${listUrl}?sortOrder=Desc&limit=100&cursor=${cursor}`, {
      credentials: "include",
    });
    items.push(...page.data);
    cursor = page.nextPageCursor;
  } while (cursor);

  return items;
}

function isLeftoverFace({ assetId, name }) {
  return !findItem({ id: assetId }) && findItem({ id: assetId, name }) !== null;
}

function addInventory([collectibles, bundles]) {
  const items = collectibles
    .filter((collectible) => !isLeftoverFace(collectible))
    .map(({ assetId, recentAveragePrice }) => {
      const rap = recentAveragePrice ?? 0;
      return { rap, value: findItem({ id: assetId })?.value ?? rap };
    });
  const limitedBundles = bundles.map(({ id }) => findItem({ id, isBundle: true })).filter(Boolean);

  const totals = { rap: 0, value: 0 };
  for (const { rap, value } of [...items, ...limitedBundles]) {
    totals.rap += rap;
    totals.value += value;
  }

  return totals;
}

const totalTexts = new Map();
function loadTotalTexts(userId) {
  if (!totalTexts.has(userId)) {
    const texts = Promise.all([
      fetchPages(`${INVENTORY_URL}/${userId}/assets/collectibles`),
      fetchPages(`${BUNDLES_URL}/${userId}/bundles`),
    ])
      .then(addInventory)
      .then((totals) => [formatNumber(totals.value), `RAP ${formatNumber(totals.rap)}`])
      .catch(() => ["Private inventory"]);
    totalTexts.set(userId, texts);
  }

  return totalTexts.get(userId);
}

export async function updateProfileTotals(userId) {
  if (!isShown("profile_values")) return;

  const texts = await loadTotalTexts(userId);
  const buttons = document.querySelector(".flex-nowrap.gap-small.flex");
  if (!buttons || buttons.querySelector(".notifier-total")) return;

  texts.forEach((text, position) => {
    const chip = createElement("a", CHIP_CLASS, { textDecoration: "none", whiteSpace: "nowrap" });
    chip.href = buildPlayerUrl(userId);
    chip.target = "_blank";
    chip.textContent = text;
    if (position === 0 && texts.length > 1) chip.prepend(createIcon("16px", { marginRight: "6px" }));
    buttons.append(chip);
  });
}
