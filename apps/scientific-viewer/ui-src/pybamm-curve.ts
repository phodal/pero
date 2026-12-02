import type { NumericPoint } from './files.ts';

export type DischargeCurve = { experiment: string; points: NumericPoint[] };

/** Keep the original sample order and values from one Worker result. */
export function pybammDischargeCurve(source: string): DischargeCurve | undefined {
  let record;
  try { record = JSON.parse(source); } catch { return; }
  if (!record || typeof record.experiment?.id !== 'string') return;
  const { time_s: time, voltage_v: voltage } = record;
  if (!Array.isArray(time) || !Array.isArray(voltage) || !time.length || time.length !== voltage.length ||
      !time.every(Number.isFinite) || !voltage.every(Number.isFinite)) return;
  return {
    experiment: record.experiment.id,
    // NumericChart numbers its first data row after a header row.
    points: time.map((x: number, i: number) => ({ x, y: voltage[i], row: i + 2 })),
  };
}
