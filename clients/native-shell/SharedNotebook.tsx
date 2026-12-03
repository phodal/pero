import { t } from 'nsh/i18n';
import { signal, Storage, View } from 'nsh';
import type { NotebookEntry, NotebookFindingReceipt } from '../../protocol/generated/remote.ts';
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
    catch (cause) { error.set(cause instanceof Error ? cause.message : t('could_not_reach_the_notebook_owner')); }
    finally { loading.set(false); }
  }

  async function restore() {
    try { draft.set(storedFinding(await Storage.getItem(key), props.host.origin, props.project)); }
    catch { unreadable.set(true); localError.set(t('the_saved_finding_draft_could_not_be')); }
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
      () => { if (draft() === next) localError.set(t('the_finding_draft_could_not_be_stored')); },
    );
  }

  async function discard() {
    try { await Storage.removeItem(key); }
    catch { localError.set(t('the_saved_finding_draft_could_not_be_label')); return; }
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
      localError.set(t('the_request_could_not_be_stored_on'));
      saving.set(false); return;
    }
    draft.set(submitted);
    try {
      const result = await props.host.saveFinding(props.project, {
        expectedEntry: submitted.entry, baseRevision: submitted.revision, requestId: submitted.requestId,
        claim: submitted.claim, limitations: submitted.limitations, file: findingFile(submitted.source, props.host.origin, props.project),
      });
      receipt.set(result); entry.set(result); draft.set(undefined);
      try { await Storage.removeItem(key); } catch { localError.set(t('finding_saved_this_device_still_has_the')); }
    } catch (cause) {
      if (cause instanceof NotebookOwnerError && [400,403,404,409,422].includes(cause.status)) {
        const editable = { ...submitted, requestId: null };
        draft.set(editable);
        try { await Storage.setItem(key, JSON.stringify(editable)); } catch { localError.set(t('the_changed_request_state_could_not_be')); }
        await refresh();
      }
      error.set(cause instanceof Error ? cause.message : t('receipt_unavailable_check_the_saved_request'));
    } finally { saving.set(false); }
  }

  return <View style={{ gap: 10 }}>
    <If when={loading()}><Label text={t('opening_shared_notebook_busy')} tone="muted" /></If>
    <If when={entry()}>{target => <View style={{ gap: 4 }}>
      <Label text={target().title} bold /><Label text={t('revision_number', { revision: target().revision })} tone="muted" />
      <If when={target().latestFinding}>{claim => <DetailValue label={t('latest_saved_finding')} value={claim()} />}</If>
    </View>}</If>
    <If when={receipt()}>{result => <DetailValue label={t('finding_saved')} value={`${t('revision_number', { revision: result().revision })} · ${result().findingId}`} />}</If>
    <If when={draft()}>{current => <View style={{ gap: 10 }}>
      <DetailValue label={t('source_file')} value={findingFile(current().source, props.host.origin, props.project).fileId} />
      <If when={otherFile()}><Label text={t('this_project_has_a_draft_for_a')} tone="muted" /></If>
      <If when={pending() || saving()} else={<>
        <Field name={t('finding')} multiline value={current().claim} set={claim => edit({claim})} />
        <Field name={t('limitations')} multiline value={current().limitations} set={limitations => edit({limitations})} />
      </>}><DetailValue label={t('finding')} value={current().claim} />
        <If when={current().limitations}><DetailValue label={t('limitations')} value={current().limitations} /></If>
      </If>
      <If when={stale() && !pending()}>
        <Label text={sameEntry() ? t('review_draft_revision', { revision: current().revision }) : t('this_draft_belongs_to_a_different_notebook')} tone="muted" />
        <If when={sameEntry()}><Action text={t('use_revision', { revision: entry()?.revision })} onPress={() => edit({revision: entry()!.revision})} /></If>
      </If>
      <If when={pending()}><Label text={t('the_receipt_is_unconfirmed_retry_to_check')} tone="muted" /></If>
      <Action text={saving() ? t('saving_busy') : pending() ? t('retry_saved_request') : t('save_finding')} primary
        disabled={saving() || loading() || !entry() || !sameEntry() || (!pending() && stale()) || !current().claim.trim()} onPress={() => void submit()} />
    </View>}</If>
    <If when={!draft() && !receipt() && !props.source && entry()}><Label text={t('open_a_run_artifact_and_choose_add')} tone="muted" /></If>
    <If when={error()}><Label text={error()} tone="error" /></If>
    <If when={localError()}><Label text={localError()} tone="error" /></If>
    <If when={!loading() && !saving() && !receipt()}><Action text={t('refresh_notebook')} onPress={() => void refresh()} /></If>
    <If when={(draft() || unreadable()) && !saving()}>
      <If when={confirmDiscard()} else={<Action text={t('discard_device_draft')} onPress={() => confirmDiscard.set(true)} />}>
        <Action text={t('confirm_discard')} onPress={() => void discard()} /><Action text={t('keep_draft')} onPress={() => confirmDiscard.set(false)} />
      </If>
    </If>
  </View>;
}
