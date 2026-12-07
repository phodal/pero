import { request } from './sidebar-client.js';

const node = id => document.getElementById(id);
const destination = node('default-project');
const status = node('toolbar-status');
const error = node('toolbar-error');
const save = node('save-source');
const recover = node('recover-source');
const discard = node('discard-source');
let tab;
let busy = false;
let view;

async function refresh() {
  view = await request({ type: 'quickState', tabId: tab.id });
  const { projects, defaultProject, draftScope, draftTitle, pendingTitle } = view;
  node('pending-actions').hidden = !pendingTitle;
  node('project-field').hidden = !!pendingTitle || !projects?.length;
  destination.replaceChildren(new Option('Choose a Project', ''),
    ...(projects ?? []).map(project => new Option(project.label, project.key)));
  destination.options[0].disabled = true;
  destination.value = defaultProject ?? '';
  save.textContent = draftScope === 'selection' ? 'Save selection' : draftScope ? 'Save link' : 'Save page';
  status.textContent = pendingTitle ? `Unconfirmed save · ${pendingTitle}` :
    projects?.length === 0 ? 'Create a Project in Pero to collect here.' : draftTitle ?? '';
  if (view.error) throw new Error(view.error);
}

async function run(action) {
  if (busy) return;
  busy = true;
  destination.disabled = save.disabled = recover.disabled = discard.disabled = true;
  error.hidden = true;
  try { await action(); }
  catch (failure) {
    error.textContent = failure.message;
    error.hidden = false;
  } finally {
    busy = false;
    destination.disabled = discard.disabled = false;
    recover.disabled = !!view?.error;
    save.disabled = !view?.defaultProject || !!view.pendingTitle;
  }
}

destination.onchange = () => void run(async () => {
  try { await request({ type: 'quickDefault', tabId: tab.id, project: destination.value }); }
  finally { await refresh(); }
});
save.onclick = () => void run(() => saveAction('quickSave'));
recover.onclick = () => void run(() => saveAction('quickRecover'));
discard.onclick = () => void run(async () => {
  try { await request({ type: 'quickDiscard', tabId: tab.id, key: view?.pendingId }); }
  finally { await refresh().catch(() => {}); }
});
async function saveAction(type) {
  status.textContent = 'Saving…';
  try {
    const receipt = await request({ type, tabId: tab.id, key: view?.pendingId });
    await refresh().catch(() => {});
    status.textContent = receipt;
  } catch (failure) {
    await refresh().catch(() => {});
    throw failure;
  }
}

node('open-chat').onclick = () => {
  if (tab?.windowId === undefined) return;
  void chrome.sidePanel.open({ windowId: tab.windowId }).then(() => window.close(), failure => {
    error.textContent = failure.message;
    error.hidden = false;
  });
};
chrome.runtime.onMessage.addListener(message => {
  if (tab && message.type === 'pero.relay.changed') void run(refresh);
});
void run(async () => {
  status.textContent = 'Connecting…';
  [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (!tab?.id) throw new Error('Select a Chrome tab.');
  await refresh();
});
