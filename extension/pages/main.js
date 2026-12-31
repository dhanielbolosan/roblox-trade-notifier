import { updateFlags } from "./flags.js";
import { keepLinksClickable, updateItemLinks, updateProfileLink, updateTradePlayerLink } from "./links.js";
import { hasItemValues, loadSaved } from "./page.js";
import { updateProfileTotals } from "./profile.js";
import { updateTradeList } from "./trade-list.js";
import { updateTradePage } from "./trade-page.js";
import { updateCardValues, updateItemPageValue } from "./values.js";

const WAIT_FOR_MORE_CHANGES_MILLISECONDS = 80;
const WATCHED_ELEMENTS = [
  ".trade-row",
  ".trade-list-detail-offer",
  ".trade-request-item",
  ".trade-inventory-panel",
  ".item-card-container",
  ".item-card-price",
  ".item-value",
  ".price-container-text",
  ".item-name-container",
  "#profile-header-title-container-name",
  ".flex-nowrap.gap-small.flex",
].join();

function listUpdates() {
  const path = location.pathname;
  const profileUserId = path.match(/\/users\/(\d+)\/profile/)?.[1];
  if (profileUserId) {
    return [() => updateProfileLink(profileUserId), () => updateProfileTotals(profileUserId)];
  }
  if (/\/trades?(\/|$)/.test(path)) {
    return [updateTradePage, updateFlags, updateItemLinks, updateTradePlayerLink, updateTradeList];
  }

  return [updateCardValues, updateItemPageValue, updateFlags, updateItemLinks];
}

async function update() {
  if (!hasItemValues()) return;

  document.dispatchEvent(new Event("notifier:read-trades"));
  for (const updatePart of listUpdates()) {
    try {
      Promise.resolve(updatePart()).catch((error) => console.warn("Trade notifier:", error));
    } catch (error) {
      console.warn("Trade notifier:", error);
    }
  }
}

let timer;
function updateSoon() {
  clearTimeout(timer);
  timer = setTimeout(update, WAIT_FOR_MORE_CHANGES_MILLISECONDS);
}

function isWatched(node) {
  return node.matches?.(WATCHED_ELEMENTS) || node.querySelector?.(WATCHED_ELEMENTS);
}

function isRelevant(change) {
  if (change.type === "attributes") return change.target.matches("a.item-card-link");
  if (change.target.closest?.("#profile-header-title-container-name")) return true;

  return [...change.addedNodes, ...change.removedNodes].some(isWatched);
}

await loadSaved();
keepLinksClickable();
update();
new MutationObserver((changes) => {
  if (changes.some(isRelevant)) updateSoon();
}).observe(document.body, { attributeFilter: ["href"], childList: true, subtree: true });
document.addEventListener("input", (event) => {
  if (event.target.matches('input[name="robux"]')) updateSoon();
});
chrome.storage.local.onChanged.addListener(async (changes) => {
  if (!changes.itemValues) return;
  await loadSaved();
  update();
});
