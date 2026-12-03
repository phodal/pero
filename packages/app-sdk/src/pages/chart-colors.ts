import { createContext, useContext } from "react";
import { chartColor, chartSeriesColors, type ChartTone } from "./chart-model.js";
import type { CategoryPalette } from "./colors.js";

export const PageChartPaletteContext = createContext<readonly string[] | undefined>(undefined);

export function pageChartPalette(category: CategoryPalette, overrides?: readonly string[]): readonly string[] {
  return Array.from({ length: Math.max(overrides?.length ?? 0, chartSeriesColors.length) },
    (_, index) => overrides?.[index] ?? category[chartSeriesColors[index % chartSeriesColors.length]]);
}

export function useChartColor() {
  const palette = useContext(PageChartPaletteContext);
  return (tone: ChartTone | undefined, index: number, pageIndex = index) =>
    tone ? chartColor(tone, index) : palette?.[pageIndex] ?? chartColor(undefined, palette ? pageIndex : index);
}
