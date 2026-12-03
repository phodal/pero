# Pages component reference

Import these components from `@pero/app-sdk/pages`. The tables explain when to use each one and which props to look for. In the Pero repository, follow `packages/app-sdk/src/pages/index.ts` and its re-exports for the exact types.

## Page, layout, and text

| Use case | Components |
| --- | --- |
| Page structure | Set `title`, `summary`, `lang`, and `width` on `Page`. Use `Section` with `heading`, `caption`, and `actions` to organize content. Use `collapsible` for secondary detail readers can expand. |
| Introduction and notes | A leading `PageHero` places the cover above the title. Its `eyebrow` can name a source or category. Use `PageMeta` for brief metadata, `Footnote` for definitions or qualifications, and `Divider` where adjacent sections need a boundary. |
| Text and quotations | Use `Text` for prose, `Quote` with `cite` for quotations, `Code` for inline code, and `CodeBlock` for a multiline snippet with a copy control. |
| Columns and navigation | Use `Grid` for a group of related blocks. Set `plain` for an unframed form layout. `TableOfContents` links to `Section.id` values on the same page. Use explicit IDs for duplicate headings or long-lived links. |
| Lists and summaries | Use `BulletList` for unordered points, `NumberedList` for an ordered list, and `Steps` for titled instructions. `Properties` displays key-value pairs, while `ProsCons` compares tradeoffs. |
| Detailed rows | `Rows` combines a short title, detail, and status. `Table` accepts `columns` and a two-dimensional `rows` array. Override automatic alignment with `align`. Put units in the headers and label status cells in words. |
| Links | Use `TextLink` inline, `LinkButton` for a distinct navigation action, and `LinkCards` for related sources. Use `mark` for a host-provided icon. |
| Disclosure and position | `CollapsibleSection` suits compact detail. Put `Floating` at the end of the page to keep controls at a visible edge. Use `BackToTop` to return to the start of a long Canvas. |

## Controls, feedback, and tasks

| Use case | Components |
| --- | --- |
| Fields and settings | `Input` takes a string `value` and `onChange`. `type="number"` hints at a numeric keyboard and keeps the value a string. `Toggle` changes a boolean setting. `Checkbox` and `Checklist` show recorded status. |
| Selection | Use `Segmented` for a few short view labels and `Select` for a longer list. Both accept strings or options with `value` and `label`. |
| Actions and confirmation | `Button` takes `label`, `onClick`, and `variant`. Use `ConfirmButton` for an action with built-in confirmation and `Confirm` when the page controls visibility. `Stepper` takes `step`, `count`, and a callback, with steps starting at 1. |
| Status and results | Use `Status` for a short state, `Callout` to explain a result, `Metrics` for a group of figures, and `Stat` for a single number. `UsageBar` shows usage against a total. Use `Swatch` as a color key. |
| Changes and tasks | Use `DiffView` for changed lines, `DiffStats` for counts, `TodoList` for task status, and `TodoListCard` for an expandable task group. |
| Host-mediated replies | `ReplyButton`, `Suggestions`, and `WatchCard` depend on the host's draft handler. Check support and report which actions are usable in the target host. |

## Charts, calendars, and relationships

| Reader question | Component and data shape |
| --- | --- |
| Which category is higher? | `Bars` fits long labels. `Columns` takes `label` and `value` points. `ColumnSeries` uses shared `labels` and multiple `series` and supports `stacked`. |
| What makes up the total? | Match `StackedBars` `values` to the order of `series`. Use `Pie` with `parts` for shares of a total. Use `Legend` to explain a palette shared by a group of plots. |
| What is the trend or relationship? | `LineChart` takes `points` and a `ceiling` and supports extra `lines`. `Scatter` uses numeric `x` and `y`, with optional series and point sizes. |
| When or where are values high? | `Heatmap` uses row and column labels with a value matrix. `CalendarHeatmap` maps dates to values. `DayView`, `WeekView`, and `MonthView` show events. Use ISO date strings and express time-of-day positions in hours. |
| How are these objects related? | `Diagram` uses stable node IDs and edges. `Sequence` uses actors, messages, and notes to show order. `Matrix2x2` compares two dimensions and `Venn` explains overlap. |
| How do I express a custom relationship? | `computeDAGLayout` calculates dependency positions and `SvgArrow` draws connections inside SVG. |
| How do I display a formula? | Pass the LaTeX body to `<Equation latex={source} />` for a displayed equation or set `inline` inside prose. Use `String.raw` for literal commands with backslashes. Add a short `label` when the formula needs a descriptive name. `Frac`, `Pow`, `Paren`, `Sum`, and `Sqrt` compose JSX formulas through `Equation` children. |

Align every series to the label positions. Choose an interpretable range, give units, and explain any clipping or omissions.

## Media and object cards

| Use case | Components |
| --- | --- |
| Images, audio, and video | `Image`, `Video`, and `Audio` take a `src` resolved by the host, an `alt` description, and an optional `caption`. Use `ratio` to reserve image dimensions or `poster` to give a video a cover. |
| Multiple images | `Gallery` rotates through `photos` for one subject. `PhotoStrip` displays several image-and-text `items`. |
| Object lists | `ProductCard` presents an object with an image, price, or detail. `ProductRows` is compact for comparisons. `CardGrid` and `CardCarousel` group cards. `RatingSummary` shows the rating and review count. |
| People and sources | `Avatar` and `AvatarStack` identify people by name. `SourceStamp` shows when a source was updated and its refresh state. |

## Theme and state

- `usePageTheme()` exposes `text`, `bg`, `fill`, `border`, `font`, `diff`, and `dataviz`. Use `text.primary` and `text.secondary` for ordinary text, and `dataviz.categorical` for custom chart series. `Page.palette` supplies a page-specific chart palette to both charts and the theme hook inside that page.
- Keep transient interactions in `useState`. Use `useCanvasState` and the host's storage adapter for state that must survive reloads. Calculate derived values from the current inputs.
- `useCanvasAction`, `useSource`, and `refreshSources` depend on [host integration](host-integration.md).
