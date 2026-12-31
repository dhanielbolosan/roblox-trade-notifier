import { formatNumber } from "../trade-math.js";
import { createElement, findItem, imageUrl, isShown, readCard, readItemPath } from "./page.js";

export function createIcon(size, style) {
  return createElement("span", "icon notifier-icon", {
    backgroundImage: `url(${imageUrl("value.svg")})`,
    backgroundColor: "transparent",
    backgroundPosition: "center",
    backgroundSize: "cover",
    display: "inline-block",
    height: size,
    width: size,
    ...style,
  });
}

function addValueLine(parent, layout) {
  const icons = {
    card: () => createIcon("19px", { marginRight: "6px", transform: "translateY(2px)" }),
    inline: () =>
      createIcon("19px", {
        margin: "-4px 3px 0 5px",
        transform: "translateY(2px)",
        verticalAlign: "middle",
      }),
    total: () => createIcon("21px", { marginRight: "6px", transform: "translateY(4px)" }),
  };
  const textClass = layout === "total" ? "text-robux-lg" : "text-robux";
  const value = createElement("span", `notifier-value ${textClass}`, { fontWeight: "700" });
  const parts = [icons[layout](), value];
  if (layout !== "inline") parts.unshift(document.createElement("br"));
  if (layout !== "total") parent.style.height = "44px";

  const link = parent.querySelector(".notifier-item-link");
  if (link) link.before(...parts);
  else parent.append(...parts);
}

export function showValue(parent, value, layout) {
  if (!parent) return;
  if (!parent.querySelector(".notifier-value")) addValueLine(parent, layout);

  const text = formatNumber(value);
  const valueElement = parent.querySelector(".notifier-value");
  if (valueElement.textContent !== text) valueElement.textContent = text;
}

export function updateCardValues() {
  const part = location.pathname.includes("/inventory") ? "profile_values" : "catalog_values";
  if (!isShown(part)) return;

  for (const price of document.querySelectorAll(".item-card-price")) {
    const item = readCard(price.closest(".item-card-container") ?? price.parentElement);
    const itemValue = item && findItem(item);
    if (!itemValue) continue;

    showValue(price, itemValue.value, "card");
    const listItem = price.closest(".list-item");
    if (listItem) listItem.style.marginBottom = "35px";
  }
}

export function updateItemPageValue() {
  const item = readItemPath(location.pathname);
  const itemValue = item && findItem(item);
  const prices = document.querySelector(".price-container-text");
  if (!isShown("catalog_values") || !itemValue || !prices) return;
  if (prices.querySelector(".notifier-value")) return;

  const label = createElement("div", "text-label field-label price-label row-label", { width: "150px" });
  label.textContent = "Value";
  const price = createElement("div", "price-info");
  const line = createElement("div", "icon-text-wrapper clearfix icon-robux-price-container");
  const value = createElement("span", "notifier-value text-robux-lg");
  value.textContent = formatNumber(itemValue.value);
  line.append(createIcon("16px", { float: "left", margin: "4px 4px 0 0" }), value);
  price.append(line);
  prices.append(label, price);

  const firstRow = prices.querySelector(".item-info-row-container");
  if (firstRow) firstRow.style.marginBottom = "5px";
}
