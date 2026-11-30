import { dispatchRemoteResearchRun, issueWorkerPairing, listProjectWorkers, runProtocolSlice } from './session.mjs';

const origin = document.querySelector('[name=origin]');
origin.value = location.origin;
const result = document.querySelector('#result');
document.querySelector('#session').addEventListener('submit', async (event) => {
  event.preventDefault();
  const data = new FormData(event.currentTarget);
  const file = data.get('pdf');
  const owner = data.get('owner');
  const corpus = {
    project: data.get('project'),
    clientToken: data.get('token'),
    ownerHost: owner,
    localProject: data.get('local'),
    app: 'paper-agent',
    appInstance: 'paper-agent@' + owner,
    appVersion: '1',
    paperId: 'paper-1',
    revision: '34ad712113ddbb4f4c4dc5f46380924a5ff69f53e0e5bc1b63e03c5bb6d44f90',
    evidence: 'pero-paper-evidence-v1',
    pdf: '%PDF-1.1\n1 0 obj<<>>endobj\ntrailer<<>>\n%%EOF\n',
    runId: data.get('run'),
    runOwner: 'control-plane',
  };
  result.textContent = '';
  try {
    const picked = file && file.size ? new Uint8Array(await file.arrayBuffer()) : undefined;
    const slice = await runProtocolSlice({ origin: data.get('origin'), corpus, pdfBytes: picked });
    result.textContent = JSON.stringify({
      role: slice.me.role,
      opened: slice.opened ? slice.opened.digest : '',
      paperId: slice.first.paperId,
      createdAgain: slice.second.created,
      run: slice.observed.outcome,
      disconnect: slice.disconnected.outcome,
      replay: slice.replay.outcome,
    }, null, 2);
  } catch (error) {
    result.textContent = error.code || error.message;
  }
});
const request = document.querySelector('#dispatch [name=request]');
request.value = globalThis.crypto?.randomUUID?.() ?? String(Date.now());
document.querySelector('#dispatch').addEventListener('submit', async (event) => {
  event.preventDefault();
  const data = new FormData(event.currentTarget);
  const output = document.querySelector('#dispatch-result');
  output.textContent = '';
  try {
    const dispatched = await dispatchRemoteResearchRun({
      origin: origin.value,
      token: data.get('token') || document.querySelector('#session [name=token]').value,
      project: data.get('project') || document.querySelector('#session [name=project]').value,
      request: {
        requestId: data.get('request'),
        workerId: data.get('worker'),
        title: data.get('title'),
        prompt: data.get('prompt'),
        acceptance: data.get('acceptance'),
        workspaceKey: data.get('workspace'),
        agentId: data.get('agent'),
      },
    });
    output.textContent = JSON.stringify(dispatched, null, 2);
  } catch (error) {
    output.textContent = error.code || error.message;
  }
});
const token = () => document.querySelector('#session [name=token]').value;
const project = () => document.querySelector('#session [name=project]').value;
document.querySelector('#pair').addEventListener('submit', async (event) => {
  event.preventDefault();
  const output = document.querySelector('#pair-result');
  output.textContent = '';
  try {
    const issued = await issueWorkerPairing({ origin: origin.value, token: token(), projects: [project()] });
    output.textContent = JSON.stringify({
      id: issued.pairing.id,
      status: issued.pairing.status,
      projects: issued.pairing.projects,
      expires_at: issued.pairing.expires_at,
      code: issued.code,
    }, null, 2);
  } catch (error) {
    output.textContent = error.code || error.message;
  }
});
document.querySelector('#machines').addEventListener('submit', async (event) => {
  event.preventDefault();
  const output = document.querySelector('#machines-result');
  output.textContent = '';
  try {
    const workers = await listProjectWorkers({ origin: origin.value, token: token() });
    output.textContent = JSON.stringify(workers.map(worker => ({ id: worker.id, name: worker.name, projects: worker.projects })), null, 2);
  } catch (error) {
    output.textContent = error.code || error.message;
  }
});
