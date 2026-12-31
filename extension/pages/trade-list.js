import { addTotals, findGain, formatNumber, formatPercent, robuxAfterTax } from "../trade-math.js";
import { chooseGainColor, createBalance, createText, readColors } from "./balance.js";
import { createElement, fetchJson, findItem, isShown } from "./page.js";

const TRADE_URL = "https://trades.roblox.com/v2/trades";
const WAIT_BETWEEN_TRADES_MILLISECONDS = 400;
const WAIT_AFTER_ERROR_MILLISECONDS = 30 * 1000;
const MAX_SAVED_TRADES = 500;

let savedTrades = null;
let isLoading = false;

function readOffer(offer) {
  const items = offer.items.map((item) => ({
    id: item.itemTarget.targetId,
    isBundle: item.itemTarget.itemType === "Bundle",
    name: item.itemName,
    rap: item.recentAveragePrice ?? 0,
  }));

  return { robux: offer.robux, items };
}

function readTrade(details) {
  const yourId = document.querySelector('meta[name="user-data"]')?.dataset.userid;
  const offers = [details.participantAOffer, details.participantBOffer];
  if (String(offers[1].user.id) === yourId) offers.reverse();

  return { give: readOffer(offers[0]), get: readOffer(offers[1]) };
}

function addValue(offer, isReceived) {
  const items = offer.items.map((item) => ({ rap: item.rap, value: findItem(item)?.value ?? item.rap }));
  const isTaxed = isReceived && isShown("after_tax");

  return addTotals(items, isTaxed ? robuxAfterTax(offer.robux) : offer.robux).value;
}

function showTrade(row, trade) {
  const details = row.querySelector(".trade-row-details");
  const give = addValue(trade.give, false);
  const get = addValue(trade.get, true);
  const key = `${row.dataset.notifierTradeId}:${give}:${get}`;
  const oldBox = row.querySelector(".notifier-trade-values");
  if (!details || oldBox?.dataset.key === key) return;

  oldBox?.remove();
  const gain = findGain(give, get);
  const box = createElement("div", "notifier-trade-values", {
    bottom: "8px",
    left: "75px",
    pointerEvents: "none",
    position: "absolute",
    right: "9px",
    textAlign: "right",
  });
  box.dataset.key = key;
  const percent = createText(formatPercent(gain.percent), {
    color: chooseGainColor(gain.robux),
    display: "block",
    fontSize: "15px",
    fontWeight: "700",
    lineHeight: "18px",
  });
  const amounts = createText(`${formatNumber(give)} for ${formatNumber(get)}`, {
    color: readColors().even,
    display: "block",
    fontSize: "13px",
    lineHeight: "18px",
    marginBottom: "6px",
  });
  box.append(percent, amounts, createBalance(gain.robux));
  details.append(box);
}

function findRows() {
  return [...document.querySelectorAll(".trade-row[data-notifier-trade-id]")];
}

async function saveTrade(tradeId, trade) {
  savedTrades[tradeId] = trade;
  const newestTrades = Object.entries(savedTrades).slice(-MAX_SAVED_TRADES);
  savedTrades = Object.fromEntries(newestTrades);
  await chrome.storage.local.set({ savedTrades });
}

function wait(milliseconds) {
  return new Promise((resolve) => setTimeout(resolve, milliseconds));
}

async function loadMissingTrades() {
  if (isLoading) return;

  isLoading = true;
  for (;;) {
    const row = findRows().find((row) => !savedTrades[row.dataset.notifierTradeId]);
    if (!row) break;

    const tradeId = row.dataset.notifierTradeId;
    try {
      const details = await fetchJson(`${TRADE_URL}/${tradeId}`, { credentials: "include" });
      await saveTrade(tradeId, readTrade(details));
      showSavedTrades();
      await wait(WAIT_BETWEEN_TRADES_MILLISECONDS);
    } catch {
      await wait(WAIT_AFTER_ERROR_MILLISECONDS);
    }
  }
  isLoading = false;
}

function showSavedTrades() {
  for (const row of findRows()) {
    const trade = savedTrades[row.dataset.notifierTradeId];
    if (trade) showTrade(row, trade);
    else row.querySelector(".notifier-trade-values")?.remove();
  }
}

export async function updateTradeList() {
  if (!isShown("trade_list_values")) return;

  savedTrades ??= (await chrome.storage.local.get("savedTrades")).savedTrades ?? {};
  showSavedTrades();
  await loadMissingTrades();
}
