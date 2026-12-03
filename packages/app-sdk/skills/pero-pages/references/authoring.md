# Authoring and verification

Use named imports from `@pero/app-sdk/pages` and default-export a React page. In the Pero repository, check `packages/app-sdk/src/pages/index.ts` and its re-exports for the public types.

## Turn requirements into page state

| Rule | Implementation and feedback |
| --- | --- |
| Input validation | Use a controlled `Input` to retain the original string. Validate the accepted format before converting the value. `type="number"` hints at a numeric keyboard and still returns text. Explain missing values, invalid formats, and out-of-range numbers. |
| Choices and branches | Use `Select` or `Segmented` with stable option values. Verify that changing the selection changes the result. Give each option a label that describes its actual effect. |
| Multi-step flows | Use `Stepper` for the current step. Verify the first and last steps, and check which fields retain their values when going back. |
| Risky actions | Use `ConfirmButton` or controlled `Confirm` to explain the consequence. Tie pending, failure, and retry states to the actual operation. |
| State persistence | Use `useState` for transient interaction. Use `useCanvasState` with host-provided storage when the requirement calls for persistence across reloads. |

Write the expected outcomes before implementing branches. Derive the tests directly from the requirement when it specifies an amount, permission, date, or count.

## Prototype a threshold

```tsx
import { Callout, Input, Page, Section, useState } from "@pero/app-sdk/pages";

export default function ShippingPreview() {
  const [amount, setAmount] = useState("");
  const amountText = amount.trim();
  const subtotal = Number(amountText);
  const valid = /^(?:\d+(?:\.\d*)?|\.\d+)$/.test(amountText) && Number.isFinite(subtotal);

  return (
    <Page title="Shipping costs" lang="en">
      <Section heading="Check free shipping">
        <Input label="Order subtotal (USD)" value={amount} onChange={setAmount} type="number" />
        <Callout tone={valid && subtotal >= 120 ? "success" : "info"}>
          {!valid ? "Enter a valid subtotal." : subtotal >= 120 ? "Free shipping." : "Shipping fees apply."}
        </Callout>
      </Section>
    </Page>
  );
}
```

Check that 119 incurs a shipping fee, 120 qualifies for free shipping, and empty, negative, or non-decimal input shows a validation message. Say when the result comes from sample data or prototype rules.

## Report a comparison

```tsx
import { LineChart, Page, Section } from "@pero/app-sdk/pages";

export default function CheckoutLatency() {
  return (
    <Page title="Checkout API latency" lang="en">
      <Section heading="Daily P95 latency (ms)" caption="Source: sample load test, December 1–3">
        <LineChart
          points={[{ label: "Dec 1", value: 420 }, { label: "Dec 2", value: 370 }, { label: "Dec 3", value: 315 }]}
          labels={["P95 latency"]}
          ceiling={500}
          unit=" ms"
        />
      </Section>
    </Page>
  );
}
```

Use bars to compare categories and lines to show change over time. Align series on the same category order. Try long labels and a narrow viewport. Test how the report presents missing values. For exact lookup or accessible detail, offer a table backed by the same data.

## Record acceptance checks

- For each important action, record the input, expected result, and observed result. An outcome can be visible copy, a data change, or a host receipt.
- Use a browser to check the visible result and error feedback. For media, live data, and host actions, record whether the preview used a fixture, a host snapshot, or the integrated service.
- Check that every interactive control is reachable by keyboard. On narrow screens, confine horizontal scrolling to the chart, wide table, or diagram that needs it.
