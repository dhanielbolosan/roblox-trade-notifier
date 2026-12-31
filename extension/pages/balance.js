import { findBarFill } from "../trade-math.js";
import { createElement, isDarkMode } from "./page.js";

const DARK_COLORS = {
  gain: "#45cf82",
  loss: "#ff7d72",
  even: "#a9adb8",
  track: "#3a3d47",
  center: "#f7f7f8",
};
const LIGHT_COLORS = {
  gain: "#0b7a41",
  loss: "#c02a20",
  even: "#5a5f6d",
  track: "#cfd3db",
  center: "#1d1f26",
};

export function readColors() {
  return isDarkMode() ? DARK_COLORS : LIGHT_COLORS;
}

export function chooseGainColor(robux) {
  const colors = readColors();
  if (robux === 0) return colors.even;

  return robux > 0 ? colors.gain : colors.loss;
}

export function createText(text, style) {
  const element = createElement("span", "", style);
  element.textContent = text;

  return element;
}

export function createBalance(robux) {
  const colors = readColors();
  const bar = createElement("div", "", {
    backgroundColor: colors.track,
    borderRadius: "3px",
    height: "6px",
    position: "relative",
  });
  const fill = createElement("div", "", {
    backgroundColor: chooseGainColor(robux),
    height: "100%",
    position: "absolute",
    [robux < 0 ? "right" : "left"]: "50%",
    width: `${findBarFill(robux) * 50}%`,
  });
  const center = createElement("div", "", {
    backgroundColor: colors.center,
    bottom: "-3px",
    left: "calc(50% - 1px)",
    position: "absolute",
    top: "-3px",
    width: "2px",
  });
  bar.append(fill, center);

  return bar;
}
