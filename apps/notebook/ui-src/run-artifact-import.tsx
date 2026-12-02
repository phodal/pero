import { useState } from 'react';
import { requestAppShell, useAppI18n } from '@pero/app-sdk';
import { Button, Disclosure, Feedback, Input } from '@pero/app-sdk/ui';
import type { ScientificReference } from '@pero/notebook';

const messages = {
  runArtifact: { en: 'Run artifact', zh: 'Run 产物' },
  locator: { en: 'Reference from the research workspace', zh: '研究工作台的产物引用' },
  attach: { en: 'Check source and attach', zh: '核对来源并关联' },
  checking: { en: 'Checking source…', zh: '正在核对来源…' },
  desktop: { en: 'Open Notebook in the connected Desktop Workbench to check a Run reference.', zh: '请在已连接项目的桌面工作台打开 Notebook，核对 Run 引用。' },
  scope: { en: 'The project file and its published digest are checked. Review the finding separately.', zh: '此操作核对项目文件及其发布摘要。研究结论仍需审阅。' },
} as const;

export function RunArtifactImport({ attach }: { attach(label: string, reference: ScientificReference): void }) {
  const { t } = useAppI18n(messages);
  const [locator, setLocator] = useState('');
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState('');
  const check = async () => {
    if (window.parent === window) { setError(t('desktop')); return; }
    setChecking(true);
    setError('');
    try {
      const result = await requestAppShell<{label: string; reference: ScientificReference}>('verify-run-artifact', { locator: locator.trim() });
      attach(result.label, result.reference);
      setLocator('');
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : String(cause));
    } finally { setChecking(false); }
  };
  return <Disclosure variant="inline" summary={t('runArtifact')}>
    <label className="notebook-field">{t('locator')}
      <Input maxLength={1024} value={locator} disabled={checking} onChange={event => { setLocator(event.target.value); setError(''); }} />
    </label>
    <p className="notebook-note">{t('scope')}</p>
    <Button variant="ghost" disabled={!locator.trim() || checking} onClick={() => void check()}>{t(checking ? 'checking' : 'attach')}</Button>
    {error && <Feedback kind="error">{error}</Feedback>}
  </Disclosure>;
}
