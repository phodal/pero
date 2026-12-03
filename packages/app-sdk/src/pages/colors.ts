export type Color = "gray" | "purple" | "green" | "yellow" | "cyan" | "pink" | "blue" | "orange" | "red";
export type CategoryPalette = Readonly<Record<Color, string>>;

export const categoryPaletteLight: CategoryPalette = Object.freeze({
  gray: "#667280", purple: "#785cbc", green: "#278054", yellow: "#9d681b", cyan: "#257d8a",
  pink: "#ae4183", blue: "#3276b3", orange: "#b75029", red: "#bf405c",
});

export const categoryPaletteDark: CategoryPalette = Object.freeze({
  gray: "#9199a7", purple: "#ab91ed", green: "#63be8e", yellow: "#e1b669", cyan: "#6ac0cf",
  pink: "#e592c4", blue: "#75ade4", orange: "#ed9a73", red: "#ef879c",
});

export const colorPalette = categoryPaletteLight;
export const usageColorSequence: readonly Color[] = Object.freeze(["gray", "purple", "green", "yellow", "pink", "blue", "orange", "cyan", "red"]);

export function categoryColor(color: Color) {
  return `var(--canvas-category-${color}, ${categoryPaletteLight[color]})`;
}
