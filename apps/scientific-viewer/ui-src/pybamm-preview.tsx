import React from 'react';
import { createRoot } from 'react-dom/client';
import { NumericChart } from './numeric-chart';
import { pybammDischargeCurve } from './pybamm-curve';
import './table-preview.css';

const source: string = JSON.parse(document.querySelector('#source')!.textContent!);
const curve = pybammDischargeCurve(source);
const { title, time, voltage, table, empty, original } = JSON.parse(document.querySelector('#labels')!.textContent!);
createRoot(document.querySelector('main')!).render(<>
  {curve ? <>
    <header><h1>{title}</h1><span>{curve.experiment}</span></header>
    <NumericChart points={curve.points} language={document.documentElement.lang} xLabel={time} yLabel={voltage} />
    <details>
      <summary>{table.replace('{count}', String(curve.points.length))}</summary>
      <table><thead><tr><th>{time}</th><th>{voltage}</th></tr></thead>
        <tbody>{curve.points.map(point => <tr key={point.row}><td>{point.x}</td><td>{point.y}</td></tr>)}</tbody>
      </table>
    </details>
  </> : <p role="status">{empty}</p>}
  <details open={!curve}><summary>{original}</summary><pre>{source}</pre></details>
</>);
