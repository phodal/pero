import React, { useId, useMemo, useState } from 'react';
import { defaultNumericColumns, numericSeries, parseTable, type Asset } from './files';
import { Table, Button, Select, Tabs, TabsList, TabsTrigger, TabsContent } from '@pero/app-sdk/ui';
import { NumericChart } from './numeric-chart';
import './table-preview.css';

const PAGE_SIZE = 100;
export function TablePreview({ asset }: { asset: Asset }) {
  const table = useMemo(() => parseTable(new TextDecoder('utf-8', { fatal: true }).decode(asset.bytes)), [asset.bytes]);
  const initialColumns = useMemo(() => defaultNumericColumns(table), [table]);
  const [mode, setMode] = useState<'chart' | 'table'>(initialColumns ? 'chart' : 'table');
  const [xColumn, setXColumn] = useState(initialColumns?.[0] ?? 0), [yColumn, setYColumn] = useState(initialColumns?.[1] ?? Math.min(1, table.headers.length - 1));
  const [page, setPage] = useState(0);
  const fieldId = useId();
  const points = useMemo(() => table.headers.length >= 2 ? numericSeries(table, xColumn, yColumn) : [], [table, xColumn, yColumn]);
  const pageCount = Math.max(1, Math.ceil(table.rows.length / PAGE_SIZE)), start = page * PAGE_SIZE;
  const header = (index: number) => table.headers[index] || `Column ${index + 1}`;
  return <Tabs value={mode} onValueChange={value => setMode(value as 'chart' | 'table')}><section className="numeric-preview" aria-label="Data preview">
    <div className="numeric-toolbar">
      <TabsList aria-label="Preview mode"><TabsTrigger value="chart" disabled={table.headers.length < 2}>Chart</TabsTrigger><TabsTrigger value="table">Table</TabsTrigger></TabsList>
      <p className="numeric-metadata"><span>{table.rows.length} {table.rows.length === 1 ? 'row' : 'rows'}</span><span>{table.headers.length} {table.headers.length === 1 ? 'column' : 'columns'}</span>
        {table.missing > 0 && <span className="numeric-warning">{table.missing} missing {table.missing === 1 ? 'value' : 'values'}</span>}</p>
    </div>
    <TabsContent value="chart">
      <div className="numeric-fields">
        <label htmlFor={`${fieldId}-x`}>X axis<Select id={`${fieldId}-x`} label="X axis" value={String(xColumn)} onChange={value => setXColumn(Number(value))} options={table.headers.map((_, index) => ({value:String(index), label:header(index)}))}/></label>
        <label htmlFor={`${fieldId}-y`}>Y axis<Select id={`${fieldId}-y`} label="Y axis" value={String(yColumn)} onChange={value => setYColumn(Number(value))} options={table.headers.map((_, index) => ({value:String(index), label:header(index)}))}/></label>
      </div>
      <NumericChart points={points} xLabel={header(xColumn)} yLabel={header(yColumn)} />
    </TabsContent><TabsContent value="table">
      <Table label={`${asset.name} data`} density="compact" className="numeric-table-scroll" tableClassName="numeric-table">
          <thead><tr><th scope="col" className="numeric-row-number">Row</th>{table.headers.map((_, index) => <th scope="col" key={index}>{header(index)}</th>)}</tr></thead>
          <tbody>{table.rows.slice(start, start + PAGE_SIZE).map((row, index) => <tr key={start + index}>
            <th scope="row" className="numeric-row-number">{start + index + 1}</th>
            {row.map((value, column) => <td key={column}>{value.trim() ? value : <span className="numeric-missing">Missing</span>}</td>)}
          </tr>)}</tbody>
      </Table>
      {!table.rows.length && <p className="numeric-no-rows">This file has column headers but no data rows.</p>}
      <footer className="numeric-pagination">
        <span>{table.rows.length ? `Rows ${start + 1}–${Math.min(start + PAGE_SIZE, table.rows.length)} of ${table.rows.length}` : '0 rows'}</span>
        {pageCount > 1 && <nav aria-label="Table pages"><Button aria-label="Previous page" disabled={page === 0} onClick={() => setPage(page - 1)}>Previous</Button><span aria-live="polite">Page {page + 1} of {pageCount}</span><Button aria-label="Next page" disabled={page + 1 === pageCount} onClick={() => setPage(page + 1)}>Next</Button></nav>}
      </footer>
    </TabsContent>
  </section></Tabs>;
}
