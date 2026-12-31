import {
  addTotals,
  findGain,
  formatChange,
  formatNumber,
  formatPercent,
  robuxAfterTax,
} from "../trade-math.js";
import { chooseGainColor, createBalance, createText, readColors } from "./balance.js";
import { CARDS, createElement, findItem, isShown, readAmount, readCard } from "./page.js";
import { showValue } from "./values.js";

const STRIP_SPACE = "84px";

function readCardWorth(card) {
  const item = readCard(card);
  if (!item) return null;

  const itemValue = findItem(item);
  const price = card.querySelector(".text-robux-tile, .item-value .text-robux:not(.notifier-value)");
  const rap = price ? readAmount(price) : (itemValue?.rap ?? 0);

  return { rap, value: itemValue?.value ?? rap };
}

function readRobux(offer, items) {
  const input = offer.querySelector('input[name="robux"]');
  if (input) {
    const isInvalid = input.matches("[aria-invalid=true], .form-has-error input");
    return isInvalid ? 0 : Number(input.value.replace(/[^0-9]/g, ""));
  }
  if (offer.dataset.notifierRobux) return Number(offer.dataset.notifierRobux);

  const total = readAmount(offer.querySelector(".text-robux-lg.robux-line-value"));
  return Math.max(0, total - addTotals(items, 0).rap);
}

function readOffer(offer, isReceived) {
  const isEditing = offer.querySelector('input[name="robux"]') !== null;
  const cards = offer.querySelectorAll(isEditing ? ".trade-request-item" : ".item-card-container");
  const items = [...cards].map(readCardWorth).filter(Boolean);
  const robux = readRobux(offer, items);
  const isTaxed = isReceived && isShown("after_tax");

  return { offer, robux, ...addTotals(items, isTaxed ? robuxAfterTax(robux) : robux) };
}

function readOffers() {
  const offers = document.querySelectorAll(".trade-list-detail-offer, .trade-request-window-offer");

  return [...offers].map((offer, position) => readOffer(offer, position === 1));
}

function updateValues(offers) {
  if (!isShown("trade_values")) return;

  for (const card of document.querySelectorAll(CARDS)) {
    const worth = readCardWorth(card);
    if (!worth) continue;
    const layout = card.matches(".trade-request-item") ? "inline" : "card";
    showValue(card.querySelector(".item-card-price, .item-value"), worth.value, layout);
  }
  for (const { offer, value } of offers) {
    const total = offer.querySelector(".text-robux-lg.robux-line-value");
    showValue(total?.parentElement, value, "total");
  }
}

function updateAfterTax(received) {
  document.getElementById("notifier-after-tax")?.remove();
  if (!isShown("after_tax") || !received?.robux) return;

  const notice = createElement("div", "", {
    alignItems: "center",
    display: "flex",
    fontSize: "16px",
    gap: "6px",
    margin: "10px 0",
  });
  notice.id = "notifier-after-tax";
  notice.append(
    createElement("span", "icon-robux-16x16"),
    createText(formatNumber(received.robux), { fontWeight: "700" }),
    createText(`${formatNumber(robuxAfterTax(received.robux))} a/t`, { color: readColors().even }),
  );
  received.offer.after(notice);
}

function createStrip(give, get) {
  const gain = findGain(give.value, get.value);
  const strip = createElement("div", "", {
    display: "grid",
    gap: "8px",
    left: "0",
    position: "absolute",
    right: "0",
    textAlign: "center",
    top: "0",
  });
  const valueChange = createElement("div", "", {
    alignItems: "baseline",
    color: chooseGainColor(gain.robux),
    display: "flex",
    fontSize: "15px",
    gap: "8px",
    justifyContent: "center",
    lineHeight: "24px",
  });
  valueChange.append(
    createText(formatChange(gain.robux), { fontSize: "20px", fontWeight: "700" }),
    createText(formatPercent(gain.percent)),
  );
  strip.append(valueChange, createBalance(gain.robux));
  if (isShown("win_loss_rap")) {
    const rapChange = `RAP ${formatChange(get.rap - give.rap)}`;
    strip.append(createText(rapChange, { color: readColors().even, fontSize: "13px", lineHeight: "18px" }));
  }

  return strip;
}

function updateWinLoss([give, get]) {
  document.getElementById("notifier-win-loss")?.remove();
  if (!isShown("win_loss") || !give || !get) return;

  const divider = document.querySelectorAll(".trade-offer-divider")[1];
  const parent = divider ?? document.querySelectorAll(".trade-inventory-panel")[1];
  if (!parent) return;
  if (divider) {
    divider.style.position = "relative";
    divider.style.overflow = "visible";
    divider.style.setProperty("background-color", "transparent", "important");
  }
  parent.style.paddingTop = STRIP_SPACE;
  parent.style.borderTop = "0";

  const strip = createStrip(give, get);
  strip.id = "notifier-win-loss";
  parent.append(strip);
}

export function updateTradePage() {
  const offers = readOffers();

  updateValues(offers);
  updateWinLoss(offers);
  updateAfterTax(offers[1]);
}
