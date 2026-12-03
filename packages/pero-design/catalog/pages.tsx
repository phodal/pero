import {
  Button, CanvasHost, createCanvasTheme, Equation, Page, Section, Segmented, Table, Text, useCanvasState,
} from '@pero/app-sdk/pages';
import '@pero/app-sdk/pages.css';

function ReleaseReport() {
  const [view, setView] = useCanvasState<'all' | 'pending'>('checks', 'all');
  const pending = ['窄窗键盘验收', '待核验'];
  const rows = view === 'all' ? [['构建检查', '通过'], pending] : [pending];

  return <Page title="发布验证报告" summary="候选版本 0.1.0">
    <Section heading="验证项目" caption="来源：发布检查记录（示例）" defaultOpen collapsible>
      <Segmented value={view} onChange={setView} options={[
        { value: 'all', label: '全部' },
        { value: 'pending', label: '待核验' },
      ]}/>
      <Table columns={['项目', '结果']} rows={rows}/>
    </Section>
    <Section heading="交接条件">
      <Text>窄窗键盘验收通过后可以交接。</Text>
      <Button label="查看待核验项目" onClick={() => setView('pending')} />
    </Section>
    <Section heading="数学公式">
      <Text>注意力分数按键向量维度 <Equation latex="d_k" inline /> 缩放。</Text>
      <Equation label="缩放点积注意力"
        latex={String.raw`\operatorname{Attention}(Q,K,V)=\operatorname{softmax}\!\left(\frac{QK^\top}{\sqrt{d_k}}\right)V`} />
    </Section>
  </Page>;
}

export function PagesExample({ dark }: { dark: boolean }) {
  return <CanvasHost canvasId="design-catalog-release" theme={createCanvasTheme({ kind: dark ? 'dark' : 'light' })}>
    <ReleaseReport/>
  </CanvasHost>;
}
