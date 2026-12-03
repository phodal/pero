import test from "node:test";
import assert from "node:assert/strict";
import { createUiRuntime } from "./ui-test-runtime.mjs";

test("Pages equations render LaTeX as MathML and preserve composed formulas", async t => {
  const { ui, React, render } = await createUiRuntime(t, {
    contents: "export { Equation, Frac } from './pages/index.ts';",
    resolveDir: new URL("../src", import.meta.url).pathname,
  });
  const { Equation, Frac } = ui;
  const h = React.createElement;
  await render(h(React.Fragment, null,
    h(Equation, { label: "Scale factor", latex: String.raw`\frac{1}{\sqrt{d_k}}` }),
    h("p", null, "Dimension ", h(Equation, { latex: "d_k", inline: true })),
    h(Equation, null, h(Frac, { num: 1, den: 2 })),
    h(Equation, { latex: String.raw`\frac{1}` }),
    h(Equation, { latex: String.raw`\href{https://example.com}{x}` }),
    h(Equation, { latex: " " }),
  ));
  const container = document.getElementById("root");
  assert.ok(container.querySelector('math[display="block"] mfrac msqrt msub'));
  assert.ok(container.querySelector("p math msub"));
  assert.equal(container.querySelector("p math").getAttribute("display"), null);
  assert.equal(container.querySelector(".pero-page-fraction").textContent, "12");
  assert.match(container.textContent, /\\frac\{1\}/);
  assert.equal(container.querySelector("a, [href], [src]"), null);
  assert.equal(container.children.length, 5);
});
