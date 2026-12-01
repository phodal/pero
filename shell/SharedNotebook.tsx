import { signal, Storage, View } from 'nsh';
import type { NotebookEntry, NotebookFindingReceipt } from '../protocol/generated/remote.ts';
import type { AppHost } from './app-host';
import { findingFile, NotebookOwnerError, storedFinding, type FindingDraft } from './notebook-finding';
import { Action, DetailValue, Field, Label } from './ui';

export function SharedNotebook(props: { host: AppHost; project: string; source?: string }) {
  const key = 'notebook-finding.v1:' + JSON.stringify([props.host.origin, props.host.clientId, props.project]);
  const draft = signal<FindingDraft>();
  const entry = signal<NotebookEntry>();
  const receipt = signal<NotebookFindingReceipt>();
  const loading = signal(true);
  const saving = signal(false);
  const error = signal('');
  const localError = signal('');
  const unreadable = signal(false);
  const confirmDiscard = signal(false);
  const sameEntry = () => draft()?.entry === entry()?.id;
  const stale = () => !!draft() && !!entry() && (!sameEntry() || draft()!.revision !== entry()!.revision);
  const otherFile = () => !!props.source && !!draft() && draft()!.source !== props.source;
  const pending = () => !!draft()?.requestId;

  function begin() {
    const target = entry();
    if (draft() || !target || !props.source || unreadable()) return;
    draft.set({ source: props.source, entry: target.id, revision: target.revision, claim: '', limitations: '', requestId: null });
  }

  async function refresh() {
    loading.set(true);
    error.set('');
    entry.set(undefined);
    try { entry.set(await props.host.sharedNotebook(props.project)); begin(); }
    catch (cause) { error.set(cause instanceof Error ? cause.message : 'Could not reach the Notebook owner.'); }
    finally { loading.set(false); }
  }

  async function restore() {
    try { draft.set(storedFinding(await Storage.getItem(key), props.host.origin, props.project)); }
    catch { unreadable.set(true); localError.set('The saved Finding draft could not be read.'); }
    await refresh();
  }
  void restore();

  function edit(change: Partial<Pick<FindingDraft, 'claim' | 'limitations' | 'revision'>>) {
    const previous = draft();
    if (!previous || pending() || saving()) return;
    const next = { ...previous, ...change };
    draft.set(next);
    void Storage.setItem(key, JSON.stringify(next)).then(
      () => { if (draft() === next) localError.set(''); },
      () => { if (draft() === next) localError.set('The Finding draft could not be stored on this device.'); },
    );
  }

  async function discard() {
    try { await Storage.removeItem(key); }
    catch { localError.set('The saved Finding draft could not be removed.'); return; }
    confirmDiscard.set(false); unreadable.set(false); localError.set(''); error.set(''); draft.set(undefined); begin();
  }

  async function submit() {
    const previous = draft();
    if (!previous || !previous.claim.trim() || saving() || !sameEntry() || (!pending() && stale())) return;
    const submitted = { ...previous, requestId: previous.requestId ?? crypto.randomUUID() };
    saving.set(true); error.set(''); localError.set('');
    try {
      await Storage.setItem(key, JSON.stringify(submitted));
    } catch {
      localError.set('The request could not be stored on this device. Save again when storage is available.');
      saving.set(false); return;
    }
    draft.set(submitted);
    try {
      const result = await props.host.saveFinding(props.project, {
        expectedEntry: submitted.entry, baseRevision: submitted.revision, requestId: submitted.requestId,
        claim: submitted.claim, limitations: submitted.limitations, file: findingFile(submitted.source, props.host.origin, props.project),
      });
      receipt.set(result); entry.set(result); draft.set(undefined);
      try { await Storage.removeItem(key); } catch { localError.set('Finding saved. This device still has the request for receipt lookup.'); }
    } catch (cause) {
      if (cause instanceof NotebookOwnerError && [400,403,404,409,422].includes(cause.status)) {
        const editable = { ...submitted, requestId: null };
        draft.set(editable);
        try { await Storage.setItem(key, JSON.stringify(editable)); } catch { localError.set('The changed request state could not be stored.'); }
        await refresh();
      }
      error.set(cause instanceof Error ? cause.message : 'Receipt unavailable. Check the saved request.');
    } finally { saving.set(false); }
  }

  return <View style={{ gap: 10 }}>
    <If when={loading()}><Label text="Opening shared Notebook…" tone="muted" /></If>
    <If when={entry()}>{target => <View style={{ gap: 4 }}>
      <Label text={target().title} bold /><Label text={`Revision ${target().revision}`} tone="muted" />
      <If when={target().latestFinding}>{claim => <DetailValue label="Latest saved Finding" value={claim()} />}</If>
    </View>}</If>
    <If when={receipt()}>{result => <DetailValue label="Finding saved" value={`Revision ${result().revision} · ${result().findingId}`} />}</If>
    <If when={draft()}>{current => <View style={{ gap: 10 }}>
      <DetailValue label="Source file" value={findingFile(current().source, props.host.origin, props.project).fileId} />
      <If when={otherFile()}><Label text="This Project has a draft for a different file." tone="muted" /></If>
      <If when={pending() || saving()} else={<>
        <Field name="Finding" multiline value={current().claim} set={claim => edit({claim})} />
        <Field name="Limitations" multiline value={current().limitations} set={limitations => edit({limitations})} />
      </>}><DetailValue label="Finding" value={current().claim} />
        <If when={current().limitations}><DetailValue label="Limitations" value={current().limitations} /></If>
      </If>
      <If when={stale() && !pending()}>
        <Label text={sameEntry() ? `Your draft uses revision ${current().revision}. Review the current entry before saving.` : 'This draft belongs to a different Notebook entry. Its text is retained on this device.'} tone="muted" />
        <If when={sameEntry()}><Action text={`Use revision ${entry()?.revision}`} onPress={() => edit({revision: entry()!.revision})} /></If>
      </If>
      <If when={pending()}><Label text="The receipt is unconfirmed. Retry to check the original request." tone="muted" /></If>
      <Action text={saving() ? 'Saving…' : pending() ? 'Retry saved request' : 'Save Finding'} primary
        disabled={saving() || loading() || !entry() || !sameEntry() || (!pending() && stale()) || !current().claim.trim()} onPress={() => void submit()} />
    </View>}</If>
    <If when={!draft() && !receipt() && !props.source && entry()}><Label text="Open a Run artifact and choose Add Finding to cite it here." tone="muted" /></If>
    <If when={error()}><Label text={error()} tone="error" /></If>
    <If when={localError()}><Label text={localError()} tone="error" /></If>
    <If when={!loading() && !saving() && !receipt()}><Action text="Refresh Notebook" onPress={() => void refresh()} /></If>
    <If when={(draft() || unreadable()) && !saving()}>
      <If when={confirmDiscard()} else={<Action text="Discard device draft" onPress={() => confirmDiscard.set(true)} />}>
        <Action text="Confirm discard" onPress={() => void discard()} /><Action text="Keep draft" onPress={() => confirmDiscard.set(false)} />
      </If>
    </If>
  </View>;
}
