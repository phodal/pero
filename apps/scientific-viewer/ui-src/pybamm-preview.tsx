import React from 'react';
import { createRoot } from 'react-dom/client';
import { NumericChart } from './numeric-chart';
import { pybammDischargeCurve } from './pybamm-curve';
import './table-preview.css';

const source: string = JSON.parse(document.querySelector('#source')!.textContent!);
const curve = pybammDischargeCurve(source);
const time = 'Time (s)';
const voltage = 'Terminal voltage (V)';
createRoot(document.querySelector('main')!).render(<>
  {curve ? <>
    <header><h1>Discharge voltage</h1><span>{curve.experiment}</span></header>
    <NumericChart points={curve.points} xLabel={time} yLabel={voltage} />
    <details>
      <summary>Table ({curve.points.length} samples)</summary>
      <table><thead><tr><th>{time}</th><th>{voltage}</th></tr></thead>
        <tbody>{curve.points.map(point => <tr key={point.row}><td>{point.x}</td><td>{point.y}</td></tr>)}</tbody>
      </table>
    </details>
  </> : <p role="status">The result has no complete time and voltage series.</p>}
  <details open={!curve}><summary>Original JSONL</summary><pre>{source}</pre></details>
</>);
