import type { ClipboardEvent } from "react";

function intersectsCellText(range: Range, cell: HTMLTableCellElement): boolean {
  if (!range.intersectsNode(cell)) return false;

  const overlap = range.cloneRange();
  overlap.selectNodeContents(cell);
  if (range.compareBoundaryPoints(Range.START_TO_START, overlap) > 0) {
    overlap.setStart(range.startContainer, range.startOffset);
  }
  if (range.compareBoundaryPoints(Range.END_TO_END, overlap) < 0) {
    overlap.setEnd(range.endContainer, range.endOffset);
  }
  return !overlap.collapsed && overlap.toString().trim() !== "";
}

function markdownCell(value: string) {
  return value.trim().replaceAll("\\", "\\\\").replaceAll("|", "\\|")
    .replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replace(/\r?\n/g, "<br>");
}

export function copyTableCells(event: ClipboardEvent<HTMLTableElement>) {
  if (event.defaultPrevented) return;
  const table = event.currentTarget;
  const document = table.ownerDocument;
  const selection = document.getSelection();
  if (!selection || selection.isCollapsed || selection.rangeCount !== 1) return;
  const range = selection.getRangeAt(0);
  if (!table.contains(range.commonAncestorContainer)) return;

  const selectedRows = Array.from(table.rows).filter(row => range.intersectsNode(row))
    .map(row => ({ row, cells: Array.from(row.cells).filter(cell => intersectsCellText(range, cell)) }))
    .filter(({ cells }) => cells.length > 0);
  const selectedCells = selectedRows.flatMap(({ cells }) => cells);
  if (selectedCells.length < 2) return;

  const columns = [...new Set(selectedCells.map(cell => cell.cellIndex))].sort((left, right) => left - right);
  const header = table.tHead?.rows[0];
  const alignments = columns.map(column => (header?.cells[column] ?? selectedRows[0].row.cells[column])?.style.textAlign);
  const headerValues = columns.map(column => header?.cells[column]?.innerText ?? "");
  const bodyValues = selectedRows.filter(({ row }) => row !== header).map(({ cells }) => {
    const values = new Map(cells.map(cell => [cell.cellIndex, cell.innerText]));
    return columns.map(column => values.get(column) ?? "");
  });
  const divider = alignments.map(align => align === "center" ? ":---:" : align === "right" ? "---:" : "---");
  const markdown = [
    headerValues.map(markdownCell), divider, ...bodyValues.map(row => row.map(markdownCell)),
  ].map(row => `| ${row.join(" | ")} |`).join("\n");

  const richTable = document.createElement("table");
  if (header) {
    const row = richTable.createTHead().insertRow();
    headerValues.forEach((value, index) => {
      const cell = document.createElement("th");
      cell.scope = "col";
      cell.textContent = value;
      cell.style.textAlign = alignments[index] ?? "";
      row.append(cell);
    });
  }
  const body = richTable.createTBody();
  for (const values of bodyValues) {
    const row = body.insertRow();
    values.forEach((value, index) => {
      const cell = row.insertCell();
      cell.textContent = value;
      cell.style.textAlign = alignments[index] ?? "";
    });
  }
  event.clipboardData.setData("text/plain", markdown);
  event.clipboardData.setData("text/html", richTable.outerHTML);
  event.preventDefault();
}
