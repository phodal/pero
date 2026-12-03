import type { CSSProperties, ReactNode } from "react";
import { Card, CardBody, CardHeader } from "./surfaces.js";
import { copyTableCells } from "./table-copy.js";

export type TableColumnAlign = "left" | "center" | "right";
export type TableRowTone = "success" | "danger" | "warning" | "info" | "neutral";

export type TableProps = {
  headers?: ReactNode[];
  rows?: ReactNode[][];
  columnAlign?: Array<TableColumnAlign | undefined>;
  rowTone?: Array<TableRowTone | undefined>;
  framed?: boolean;
  striped?: boolean;
  stickyHeader?: boolean;
  style?: CSSProperties;
  emptyMessage?: ReactNode;
};

export function Table({ headers = [], rows = [], columnAlign, rowTone, framed = true, striped, stickyHeader, style,
  emptyMessage = "暂无数据" }: TableProps) {
  const columnCount = headers.length || rows.reduce((length, row) => Math.max(length, row.length), 0);
  const columns = Array.from({ length: columnCount }, (_, index) => index);
  const trackAlign = (index: number) => ({ textAlign: columnAlign?.[index] });

  return (
    <div className="pero-canvas-table-frame" data-framed={framed || undefined} style={style}
      role="region" aria-label="数据表" tabIndex={0}>
      <table className="pero-canvas-table" data-striped={striped || undefined} data-sticky={stickyHeader || undefined}
        onCopy={copyTableCells}>
        {headers.length > 0 && <thead><tr>
          {headers.map((header, index) => <th scope="col" key={index} style={trackAlign(index)}>{header}</th>)}
        </tr></thead>}
        <tbody>
          {rows.length === 0 && <tr><td colSpan={columnCount || 1} className="pero-canvas-table-empty">{emptyMessage}</td></tr>}
          {rows.map((row, index) => <tr key={index} data-tone={rowTone?.[index]}>
            {columns.map(column => <td key={column} style={trackAlign(column)}>
              {column === 0 && rowTone?.[index] ? (
                <div className="pero-canvas-table-toned">
                  <span className="pero-canvas-table-dot" aria-hidden="true" />
                  <div>{row[column]}</div>
                </div>
              ) : row[column]}
            </td>)}
          </tr>)}
        </tbody>
      </table>
    </div>
  );
}

export type DiffStatsProps = { additions?: number; deletions?: number; style?: CSSProperties };

export function DiffStats({ additions, deletions, style }: DiffStatsProps) {
  if (!additions && !deletions) return null;
  return (
    <span className="pero-canvas-diff-stats" style={style}>
      {!!additions && <span data-type="added" aria-label={`新增 ${additions} 行`}>+{additions}</span>}
      {!!deletions && <span data-type="removed" aria-label={`删除 ${deletions} 行`}>-{deletions}</span>}
    </span>
  );
}

export type DiffLineType = "added" | "removed" | "unchanged";
export type DiffLineData = { type: DiffLineType; content: string; lineNumber?: number };
export type DiffViewProps = {
  lines?: DiffLineData[];
  path?: string;
  language?: string;
  showLineNumbers?: boolean;
  coloredLineNumbers?: boolean;
  showAccentStrip?: boolean;
  style?: CSSProperties;
};

const changeLabels: Record<DiffLineType, string | undefined> = {
  added: "新增",
  removed: "删除",
  unchanged: undefined,
};

export function DiffView({ lines = [], path, language, showLineNumbers = true, coloredLineNumbers = true,
  showAccentStrip = true, style }: DiffViewProps) {
  const gutter = showLineNumbers
    ? lines.reduce((length, line) => Math.max(length, String(line.lineNumber ?? "").length), 4)
    : undefined;
  const bodyStyle = gutter == null ? undefined : { "--canvas-diff-number-width": `${gutter}ch` } as CSSProperties;

  return (
    <div className="pero-canvas-diff" role="region" tabIndex={0} aria-label={path ? `${path} 的变更` : "代码变更"}
      data-language={language} data-colored={coloredLineNumbers || undefined} data-accent={showAccentStrip || undefined} style={style}>
      <pre className="pero-canvas-diff-body" style={bodyStyle}>
        {lines.map((line, index) => (
          <span className="pero-canvas-diff-line" data-type={line.type} key={index}
            role={changeLabels[line.type] ? "group" : undefined} aria-label={changeLabels[line.type]}>
            {showLineNumbers && <span className="pero-canvas-diff-number" aria-hidden="true">{line.lineNumber}</span>}
            <code>{line.content}</code>
          </span>
        ))}
      </pre>
    </div>
  );
}

export type TodoStatus = "pending" | "in_progress" | "completed" | "cancelled";
export interface TodoItem {
  readonly id: string;
  readonly content: string;
  readonly status: TodoStatus;
}

export type TodoListProps = {
  todos?: readonly TodoItem[];
  dimmedTodoIds?: ReadonlySet<string>;
  onTodoClick?: (todo: TodoItem) => void;
  style?: CSSProperties;
};

const todoStatus = {
  pending: { mark: "", name: "待处理" },
  in_progress: { mark: "→", name: "进行中" },
  completed: { mark: "✓", name: "已完成" },
  cancelled: { mark: "×", name: "已取消" },
} satisfies Record<TodoStatus, { mark: string; name: string }>;

export function TodoList({ todos = [], dimmedTodoIds, onTodoClick, style }: TodoListProps) {
  if (todos.length === 0) return null;
  return (
    <ul className="pero-canvas-todos" style={style}>
      {todos.map(todo => {
        const { mark, name } = todoStatus[todo.status];
        const content = <>
          <span className="pero-canvas-todo-mark" role="img" aria-label={name}>{mark}</span>
          <span className="pero-canvas-todo-content">{todo.content}</span>
        </>;
        return (
          <li key={todo.id} data-status={todo.status} data-dimmed={dimmedTodoIds?.has(todo.id) || undefined}>
            {onTodoClick ? <button type="button" onClick={() => onTodoClick(todo)}>{content}</button> : <span>{content}</span>}
          </li>
        );
      })}
    </ul>
  );
}

export type TodoListCardProps = TodoListProps & { defaultExpanded?: boolean };

export function TodoListCard({ todos = [], dimmedTodoIds, defaultExpanded = true, onTodoClick, style }: TodoListCardProps) {
  if (todos.length === 0) return null;
  const finished = todos.filter(todo => todo.status === "completed" || todo.status === "cancelled").length;
  return (
    <Card collapsible defaultOpen={defaultExpanded} style={style}>
      <CardHeader style={{ fontSize: 13 }}>{`${finished} / ${todos.length} 已结束`}</CardHeader>
      <CardBody style={{ padding: "8px 16px" }}>
        <TodoList todos={todos} dimmedTodoIds={dimmedTodoIds} onTodoClick={onTodoClick} />
      </CardBody>
    </Card>
  );
}
