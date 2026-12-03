// GENERATED from tokens by generate.mjs. Do not edit by hand.
export const THEMES = Object.freeze(([
  {
    "id": "pero-light",
    "label": "Pero Light",
    "colorScheme": "light"
  },
  {
    "id": "pero-dark",
    "label": "Pero Dark",
    "colorScheme": "dark"
  },
  {
    "id": "pero-high-contrast",
    "label": "Pero High Contrast (verification)",
    "colorScheme": "dark"
  }
] as const).map(entry => Object.freeze(entry)));
export const BASE_THEME = "pero-light";
export const SYSTEM_THEMES = Object.freeze({"light":"pero-light","dark":"pero-dark"});
export const STYLES = Object.freeze([
  {
    "id": "comfortable",
    "label": "Comfortable",
    "description": "Larger radii, softer shadows and roomier spacing and text."
  },
  {
    "id": "compact",
    "label": "Compact",
    "description": "Smaller radii, thinner borders, tighter spacing and one step smaller text (never below the usability floors)."
  },
  {
    "id": "pero-default",
    "label": "Pero",
    "description": "Current look: the structure.json dimension values, unchanged."
  }
].map(entry => Object.freeze(entry)));
export const BASE_STYLE = "pero-default";
