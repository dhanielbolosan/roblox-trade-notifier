import { CARDS, createElement, findItem, imageUrl, isShown, readCard } from "./page.js";

function findFlags(card) {
  const item = readCard(card);
  const itemValue = item && findItem(item);
  const flags = [];
  if (itemValue?.isRare && isShown("rare_flags")) flags.push("rare");
  if (itemValue?.isProjected && isShown("projected_flags")) flags.push("projected");

  return flags;
}

function createFlag(name) {
  const flag = createElement("img", "", { cursor: "help", height: "26px", width: "26px" });
  flag.src = imageUrl(`${name}.png`);
  flag.alt = name;
  flag.title = name;

  return flag;
}

export function updateFlags() {
  for (const card of document.querySelectorAll(CARDS)) {
    const flags = findFlags(card);
    const oldBox = card.querySelector(".notifier-flags");
    if ((oldBox?.dataset.flags ?? "") === flags.join()) continue;

    oldBox?.remove();
    if (flags.length === 0) continue;

    const picture = card.querySelector(".item-card-thumb-container, .thumbnail-2d-container") ?? card;
    picture.style.position = "relative";
    const box = createElement("div", "notifier-flags", {
      display: "flex",
      gap: "4px",
      left: "6px",
      position: "absolute",
      top: "6px",
      zIndex: "2",
    });
    box.dataset.flags = flags.join();
    box.append(...flags.map(createFlag));
    picture.append(box);
  }
}
