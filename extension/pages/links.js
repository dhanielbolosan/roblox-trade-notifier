import {
  buildItemUrl,
  buildPlayerUrl,
  createElement,
  fetchJson,
  findItem,
  imageUrl,
  isDarkMode,
  isShown,
  readCard,
  readItemPath,
} from "./page.js";

const USER_IDS_URL = "https://users.roblox.com/v1/usernames/users";
const ITEM_LINK = "notifier-item-link";
const PLAYER_LINK = "notifier-player-link";

const LINK_STYLE = {
  alignSelf: "center",
  display: "inline-block",
  marginLeft: "0.3em",
  order: "1",
  verticalAlign: "-0.05em",
};

function createLink(className, url) {
  const link = createElement("a", className, LINK_STYLE);
  link.href = url;
  link.target = "_blank";
  link.rel = "noopener noreferrer";
  link.title = "View on Rolimon's";
  link.setAttribute("aria-label", link.title);

  const icon = createElement("span", "", {
    background: `url(${imageUrl(isDarkMode() ? "link-light.svg" : "link-dark.svg")}) center / contain no-repeat`,
    display: "block",
    height: "0.8em",
    transition: "filter 0.2s",
    width: "0.8em",
  });
  icon.onmouseover = () => (icon.style.filter = "brightness(50%)");
  icon.onmouseout = () => (icon.style.filter = "");
  link.append(icon);

  return link;
}

function placeLink(parent, className, url) {
  const oldLink = parent.querySelector(`.${className}`);
  if (oldLink?.href === url) return;

  oldLink?.remove();
  parent.append(createLink(className, url));
}

export function keepLinksClickable() {
  for (const eventName of ["click", "auxclick", "pointerdown", "mousedown"]) {
    const stopAtLink = (event) => {
      if (event.target.closest?.(`.${ITEM_LINK}`)) event.stopPropagation();
    };
    document.addEventListener(eventName, stopAtLink, true);
  }
}

export function updateItemLinks() {
  if (!isShown("item_links")) return;

  for (const price of document.querySelectorAll(".item-card-price, .item-value")) {
    const card = price.closest(".item-card-container, .trade-request-item") ?? price.parentElement;
    const item = readCard(card);
    if (!item || !findItem(item)) {
      price.querySelector(`.${ITEM_LINK}`)?.remove();
      continue;
    }
    price.style.overflow = "visible";
    placeLink(price, ITEM_LINK, buildItemUrl(item));
  }

  const item = readItemPath(location.pathname);
  const title = document.querySelector(".item-name-container h1");
  if (item && title && findItem(item)) {
    placeLink(title, ITEM_LINK, buildItemUrl(item));
  }
}

const userIds = new Map();
function findUserId(username) {
  if (!userIds.has(username)) {
    const search = fetchJson(USER_IDS_URL, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ usernames: [username], excludeBannedUsers: false }),
    });
    userIds.set(
      username,
      search.then((response) => response.data[0]?.id),
    );
  }

  return userIds.get(username);
}

export async function updateTradePlayerLink() {
  const header = [...document.querySelectorAll(".trades-header-nowrap")].at(-1);
  const name = header?.querySelector(".paired-name");
  if (!isShown("player_links") || !name) return;

  const username = name.children[2]?.textContent.trim().replace(/^@/, "");
  const pathUserId = location.pathname.match(/\/users\/(\d+)\/trade/)?.[1];
  const userId = pathUserId ?? (username && (await findUserId(username)));
  if (!userId) return;

  placeLink(name, PLAYER_LINK, buildPlayerUrl(userId));
}

export function updateProfileLink(userId) {
  const title = document.querySelector("#profile-header-title-container-name");
  if (!isShown("player_links") || !title?.textContent.trim()) return;

  placeLink(title, PLAYER_LINK, buildPlayerUrl(userId));
}
