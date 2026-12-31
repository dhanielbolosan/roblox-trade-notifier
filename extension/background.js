import { EXTENSION_KEY, NOTIFIER_URL } from "./config.js";
import {
  findCounteredTrade,
  findEndedTrades,
  findNewTrades,
  forgetOldCounters,
  readEnding,
  watchTrades,
} from "./trade-changes.js";
import { findNewSales, readSale } from "./sales.js";

const CHECK_ALARM = "check";
const CHECK_INTERVAL_MINUTES = 0.5;
const SETTINGS_MAX_AGE_MILLISECONDS = 50 * 1000;
const ITEM_VALUES_MAX_AGE_MILLISECONDS = 5 * 60 * 1000;
const ITEM_VALUES_URL = "https://api.rolimons.com/items/v3/itemdetails";
const SIGNED_IN_USER_URL = "https://users.roblox.com/v1/users/authenticated";
const MAX_REPORTED_SALES = 50;
const TRADES_URL = "https://trades.roblox.com";
const SALES_URL = "https://economy.roblox.com/v2/users";
const AUTHORIZATION = { Authorization: `Bearer ${EXTENSION_KEY}` };

async function fetchJson(url, options) {
  const response = await fetch(url, options);
  if (!response.ok) throw new Error(`${new URL(url).host} answered ${response.status}`);

  return response.json();
}

function fetchFromRoblox(url) {
  return fetchJson(url, { credentials: "include" });
}

async function fetchTrades(tab) {
  const response = await fetchFromRoblox(`${TRADES_URL}/v1/trades/${tab}?limit=100&sortOrder=Desc`);

  return response.data;
}

async function refresh(name, maxAge, url, options) {
  const timeName = `${name}FetchedAt`;
  const saved = await chrome.storage.local.get(timeName);
  if (Date.now() - (saved[timeName] ?? 0) < maxAge) return;

  const answer = await fetchJson(url, options);
  await chrome.storage.local.set({ [name]: answer, [timeName]: Date.now() });
}

async function report(url, message) {
  const response = await fetch(url, {
    method: "POST",
    headers: { ...AUTHORIZATION, "Content-Type": "application/json" },
    body: JSON.stringify(message),
  });
  if (!response.ok) throw new Error(`The notifier answered ${response.status}`);
}

async function sendAlert(alert, tradeId, partnerId, expiration) {
  const details = await fetchFromRoblox(`${TRADES_URL}/v2/trades/${tradeId}`);
  await report(NOTIFIER_URL, { alert, tradeId: Number(tradeId), partnerId, expiration, details });
}

async function checkEndedTrade(tradeId, watchedTrades, closedTrades) {
  const trade = watchedTrades[tradeId];
  const status = closedTrades.find((closedTrade) => String(closedTrade.id) === tradeId)?.status;
  const ending = readEnding(status, trade.direction);

  if (ending === "open") return;
  if (ending === "countered") {
    trade.counteredAt = Date.now();
    return;
  }
  if (ending !== "quiet") await sendAlert(ending, tradeId, trade.partnerId);
  delete watchedTrades[tradeId];
}

async function checkNewTrade(trade, watchedTrades) {
  const counteredTradeId = findCounteredTrade(watchedTrades, trade.user.id);
  const alert = counteredTradeId ? "countered" : "inbound";
  await sendAlert(alert, trade.id, trade.user.id, trade.expiration);

  watchedTrades[trade.id] = { partnerId: trade.user.id, direction: "inbound" };
  delete watchedTrades[counteredTradeId];
}

async function checkSales(userId) {
  const url = `${SALES_URL}/${userId}/transactions?transactionType=Sale&limit=25`;
  const { data: sales } = await fetchFromRoblox(url);
  const { reportedSaleTimes = [] } = await chrome.storage.local.get("reportedSaleTimes");

  for (const sale of findNewSales(sales, reportedSaleTimes, Date.now())) {
    await report(`${NOTIFIER_URL}/sales`, readSale(sale));
    reportedSaleTimes.push(sale.created);
    await chrome.storage.local.set({ reportedSaleTimes: reportedSaleTimes.slice(-MAX_REPORTED_SALES) });
  }
}

async function checkTrades(userId) {
  const inboundTrades = await fetchTrades("inbound");
  const outboundTrades = await fetchTrades("outbound");

  const { watched } = await chrome.storage.local.get("watched");
  const save = (trades) => chrome.storage.local.set({ watched: { userId, trades } });
  if (watched?.userId !== userId) {
    await save(watchTrades(inboundTrades, outboundTrades));
    return;
  }

  const watchedTrades = { ...watchTrades([], outboundTrades), ...watched.trades };
  forgetOldCounters(watchedTrades, Date.now());
  const endedTradeIds = findEndedTrades(watchedTrades, inboundTrades, outboundTrades);
  const closedTrades = endedTradeIds.length
    ? [...(await fetchTrades("completed")), ...(await fetchTrades("inactive"))]
    : [];
  const checks = [
    ...endedTradeIds.map((tradeId) => () => checkEndedTrade(tradeId, watchedTrades, closedTrades)),
    ...findNewTrades(watchedTrades, inboundTrades).map((trade) => () => checkNewTrade(trade, watchedTrades)),
  ];

  for (const check of checks) {
    await check().catch((error) => console.warn("Couldn't report a trade:", error.message));
    await save(watchedTrades);
  }
  await save(watchedTrades);
}

async function checkEverything() {
  const refreshes = await Promise.allSettled([
    refresh("settings", SETTINGS_MAX_AGE_MILLISECONDS, NOTIFIER_URL, { headers: AUTHORIZATION }),
    refresh("itemValues", ITEM_VALUES_MAX_AGE_MILLISECONDS, ITEM_VALUES_URL),
  ]);
  for (const { reason } of refreshes) {
    if (reason) console.warn("Couldn't refresh:", reason.message);
  }

  const { settings } = await chrome.storage.local.get("settings");
  const { id: userId } = await fetchFromRoblox(SIGNED_IN_USER_URL);
  if (settings?.isCheckingSales) {
    await checkSales(userId).catch((error) => console.warn("Couldn't check sales:", error.message));
  }
  if (settings?.isCheckingTrades === false) {
    await chrome.storage.local.remove("watched");
    return;
  }
  await checkTrades(userId);
}

let isChecking = false;
async function check() {
  if (isChecking) return;

  isChecking = true;
  await checkEverything().catch((error) => console.warn("Couldn't check Roblox:", error.message));
  isChecking = false;
}

chrome.alarms.onAlarm.addListener(check);
chrome.alarms.get(CHECK_ALARM).then((alarm) => {
  if (!alarm) chrome.alarms.create(CHECK_ALARM, { periodInMinutes: CHECK_INTERVAL_MINUTES });
});
chrome.runtime.onInstalled.addListener(check);
chrome.runtime.onStartup.addListener(check);
