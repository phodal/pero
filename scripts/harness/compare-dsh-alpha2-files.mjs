// Synthetic PNG swatches. The fixture never reads a project attachment.
import assert from 'node:assert/strict';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

export const swatches = [
  'iVBORw0KGgoAAAANSUhEUgAAACAAAAAgAQMAAABJtOi3AAAAA1BMVEX/AAAZ4gk3AAAADElEQVQI12NgGNwAAACgAAFhJX1HAAAAAElFTkSuQmCC',
  'iVBORw0KGgoAAAANSUhEUgAAACEAAAAgCAIAAAAT2oadAAAAJUlEQVR4nO3NMQ0AAAwEofNv+quiGwk71f45HA6Hw+FwOBwORzuppRwdpq0zbwAAAABJRU5ErkJggg==',
];
const beta = 'files-api-2025-04-14';

// Fixture PNGs have different widths so we can identify each normalized
// raster without assuming the encoder's compressed bytes or POST order.
export function assertFilesSwatchOrder(sources, uploads) {
  const byID = new Map(uploads.map(({id, image}) => [id, image]));
  assert.deepEqual(sources.map(source => {
    assert.equal(source.type, 'file');
    const raster = byID.get(source.file_id);
    assert.ok(raster, `Unknown fixture file ID: ${source.file_id}`);
    assert.equal(raster.subarray(0, 8).toString('hex'), '89504e470d0a1a0a');
    assert.equal(raster.subarray(12, 16).toString('ascii'), 'IHDR');
    return [raster.readUInt32BE(16), raster.readUInt32BE(20)];
  }), [[32, 32], [33, 32]]);
}

export function createFilesFixture(key) {
  let beforeReceipt;
  const uploads = [];
  const inference = [];
  return {uploads, inference, setReceiptGate(gate) { beforeReceipt = gate; }, async handle(req, res) {
    assert.equal(req.method, 'POST');
    const credential = req.headers['x-api-key'];
    assert.ok([key, key+'-new'].includes(credential));
    const chunks = [];
    let length = 0;
    for await (const chunk of req) {
      length += chunk.length;
      assert.ok(length <= 2 * 1024 * 1024);
      chunks.push(chunk);
    }
    const raw = Buffer.concat(chunks);
    if (req.url === '/v1/files') {
      const boundary = /^multipart\/form-data; boundary=(.+)$/.exec(req.headers['content-type'])?.[1];
      assert.ok(boundary);
      assert.equal(req.headers['anthropic-beta'], beta);
      assert.ok(raw.includes('name="expires_after[seconds]"'));
      const part = raw.toString('latin1').split('--' + boundary).find(s => s.includes('name="file"'));
      assert.ok(part);
      const [headers, ...body] = part.split('\r\n\r\n');
      const image = Buffer.from(body.join('\r\n\r\n').slice(0, -2), 'latin1');
      const mime = /content-type: (image\/[^\r]+)/i.exec(headers)?.[1];
      assert.match(mime, /^image\/(png|jpeg)$/);
      const id = `file-fixture-${uploads.length + 1}`;
      const upload = {id, credential, image};
      uploads.push(upload);
      if (beforeReceipt) await beforeReceipt(upload);
      res.setHeader('content-type', 'application/json');
      if (credential !== key && uploads.length === 4) {
        res.statusCode = 400;
        res.end(JSON.stringify({error:{message:'synthetic upload rejection'}}));
      } else {
        res.end(JSON.stringify({
          id, type:'file', created_at:new Date().toISOString(), mime_type:mime,
          size_bytes:image.length, filename:id+(mime==='image/png'?'.png':'.jpeg'),
        }));
      }
      return;
    }
    assert.equal(req.url, '/v1/messages');
    const body = JSON.parse(raw);
    assert.equal(body.model, 'deepseek-flash');
    const sources = body.messages.flatMap(m => Array.isArray(m.content)
      ? m.content.filter(b => b.type === 'image').map(b => b.source) : []);
    assert.equal(sources.length, 2);
    const latest = body.messages.findLast(m => m.role === 'user')?.content;
    const userText = typeof latest === 'string' ? latest
      : (latest ?? []).filter(b => b.type === 'text').map(b => b.text).join('\n');
    inference.push({credential, sources, userText, beta:req.headers['anthropic-beta']});
    res.writeHead(200, {'content-type':'text/event-stream'});
    const send = obj => res.write(`event: ${obj.type}\ndata: ${JSON.stringify(obj)}\n\n`);
    send({type:'message_start',message:{id:'fixture',type:'message',role:'assistant',model:body.model,content:[],usage:{input_tokens:3,output_tokens:0}}});
    send({type:'content_block_start',index:0,content_block:{type:'text',text:''}});
    send({type:'content_block_delta',index:0,delta:{type:'text_delta',text:'synthetic response'}});
    send({type:'content_block_stop',index:0});
    send({type:'message_delta',delta:{stop_reason:'end_turn'},usage:{output_tokens:1}});
    send({type:'message_stop'});
    res.end();
  }};
}

export async function compareDSHFiles({root, dshEntry, key, withAgent, fixture}) {
  const home = join(root,'dsh-files');
  const workspace = join(home,'workspace');
  const patch = join(home,'vision.yml');
  await mkdir(workspace,{recursive:true});
  // Alpha.2's stock ACP model ID is not the image-capable catalog entry.
  await writeFile(patch, '- id: acp\n  config:\n    provider: deepseek-official\n    model: deepseek-flash\n- id: llm-deepseek\n  config:\n    fileUploadConcurrency: 1\n');
  const engine = {name:'dsh',command:process.execPath,args:() => [dshEntry,'--profile','acp','--patch',patch]};
  const {uploads, inference} = fixture;
  const run = createImageSessions(withAgent, {home, workspace}, fixture);
  return verifyFileReplay(run, engine, {uploads, inference}, key, 'DSH-only loopback Files baseline');
}


function createImageSessions(withAgent, paths, fixture) {
  const params = {cwd:paths.workspace, mcpServers:[]};
  const {uploads,inference} = fixture;
  return (agent, originalID) => withAgent(agent, paths,async ({request,capabilities}) => {
    assert.equal(capabilities.promptCapabilities.image,true);
    let sessionId = originalID;
    if (sessionId) {
      const before = [uploads.length, inference.length];
      await request('session/resume', {...params, sessionId});
      assert.deepEqual([uploads.length, inference.length], before, 'resume alone sent provider traffic');
    } else {
      ({sessionId} = await request('session/new',params));
    }
    const prompt = [{type:'text', text:'Describe the two synthetic swatches.'}];
    if (!originalID) prompt.push(...swatches.map(data => ({type:'image',mimeType:'image/png',data})));
    assert.equal((await request('session/prompt',{sessionId,prompt})).stopReason,'end_turn');
    await request('session/close',{sessionId});
    return sessionId;
  });
}

export async function comparePeroImages({root, peroBinary, withAgent, fixture, files, key}) {
  const home = join(root, 'pero-images');
  const workspace = join(home, 'workspace');
  await mkdir(workspace, {recursive:true});
  const engine = {name:'pero', files, command:peroBinary, args:({endpoint}) => [
    '--endpoint', endpoint+'/v1/messages', '--api-format', 'deepseek-messages',
    '--model', 'deepseek-flash', '--image-input', '--max-tokens', '128',
    '--api-key-env', 'PERO_FIXTURE_API_KEY', '--session-dir', join(home,'sessions'),
    ...(files ? ['--messages-files-key-env','PERO_FIXTURE_FILES_KEY'] : []),
  ]};
  const {uploads, inference} = fixture;
  const run = createImageSessions(withAgent, {home, workspace}, fixture);
  if (files) {
    const evidence = await verifyFileReplay(run, engine, fixture, key, 'Pero opt-in loopback Files');
    assertFilesSwatchOrder(inference[0].sources, uploads.slice(0, 2));
    assertFilesSwatchOrder(inference[1].sources, uploads.slice(0, 2));
    return {...evidence, concurrentCache: await verifyConcurrentFiles({root, engine, withAgent, fixture})};
  }
  const id = await run(engine);
  await run(engine, id);
  assert.equal(uploads.length, 0);
  assert.equal(inference.length, 2);
  for (const row of inference) {
    assert.ok(!row.beta?.includes(beta));
    assert.deepEqual(row.sources.map(s => s.type), ['base64', 'base64']);
    assert.ok(row.sources.every(s => /^image\/(png|jpeg)$/.test(s.media_type) && s.data));
    assert.notEqual(row.sources[0].data, row.sources[1].data);
  }
  assert.deepEqual(inference[1].sources, inference[0].sources);
  return {scope:'Pero-only inline Messages images', uploads:0, inference:2, sameImagesAfterRestart:true};
}


async function verifyFileReplay(run, engine, {uploads, inference}, key, scope) {
  const id = await run(engine);
  assert.equal(uploads.length,2);
  assert.notDeepEqual(uploads[0].image,uploads[1].image);
  assert.deepEqual(inference[0].sources.map(s => s.file_id).sort(),uploads.map(u => u.id).sort());
  const rasterByID = new Map(uploads.map(u => [u.id, u.image]));
  const fileRasters = inference[0].sources.map(source => rasterByID.get(source.file_id));
  assert.ok(inference[0].beta?.includes(beta));
  await run(engine,id);
  assert.equal(uploads.length,2);
  assert.deepEqual(inference[1].sources,inference[0].sources);
  await run({...engine,credential:key+'-new'},id);
  assert.deepEqual(uploads.map(u => u.credential),[key,key,key+'-new',key+'-new']);
  assert.equal(inference.length,3);
  assert.equal(inference[2].credential,key+'-new');
  assert.ok(!inference[2].beta?.includes(beta));
  assert.deepEqual(inference[2].sources.map(s => s.type),['base64','base64']);
  const inlineRasters = inference[2].sources.map(s => Buffer.from(s.data,'base64'));
  // Upload arrival order can vary. Compare original wire order by resolving
  // each file ID to its exact bytes, then compare against the inline path.
  assert.deepEqual(inlineRasters, fileRasters);
  const unorderedBytes = rasters => rasters.map(raster => raster.toString('base64')).sort();
  assert.deepEqual(unorderedBytes(inlineRasters), unorderedBytes(uploads.slice(2).map(u => u.image)));
  return {scope,uploads:uploads.length,
    inference:inference.map(r => r.sources.map(i => i.type)),sameIdsAfterRestart:true};
}

// The owner's shared upload stays unresolved until the second process
// reaches the same server with its independent raster. No timing sleep is
// needed: the two ACP prompts necessarily overlap before either can infer.
async function verifyConcurrentFiles({root, engine, withAgent, fixture}) {
  const home = join(root, 'pero-concurrent-files');
  const workspace = join(home, 'workspace');
  const paths = {home, workspace};
  await mkdir(workspace, {recursive:true});
  const overlap = {...engine, args: paths => {
    const args = engine.args(paths);
    args[args.indexOf('--session-dir') + 1] = join(home, 'sessions');
    return args;
  }};
  const uploadStart = fixture.uploads.length;
  const inferenceStart = fixture.inference.length;
  const ownerUploading = Promise.withResolvers();
  const contenderUploading = Promise.withResolvers();
  fixture.setReceiptGate(({image}) => {
    if (image.readUInt32BE(16) === 33) contenderUploading.resolve();
    else {
      ownerUploading.resolve();
      return contenderUploading.promise;
    }
  });
  const run = (imageIndices, budget, afterStart) => withAgent({...overlap, args: args => [
    ...overlap.args(args), '--max-requests', String(budget),
  ]}, paths, async ({request, bounded}) => {
    const {sessionId} = await request('session/new', {cwd:workspace, mcpServers:[]});
    if (afterStart) await bounded(afterStart, 'owner upload');
    const prompt = [{type:'text', text:'Describe the swatches.'},
      ...imageIndices.map(i => ({type:'image', mimeType:'image/png', data:swatches[i]}))];
    assert.equal((await request('session/prompt', {sessionId, prompt})).stopReason, 'end_turn');
    await request('session/close', {sessionId});
  });
  try {
    // Each process can afford its private HTTP POST and inference, but
    // the contender cannot afford a duplicate POST for the shared raster.
    const results = await Promise.allSettled([
      run([0, 0], 2),
      run([0, 1], 2, ownerUploading.promise),
    ]);
    // Assert POSTs before RPC outcomes so an old binary gives a useful
    // regression failure even when the duplicate spent its final attempt.
    const uploaded = fixture.uploads.slice(uploadStart);
    assert.deepEqual(uploaded.map(({image}) => image.readUInt32BE(16)).sort(), [32, 33],
      'overlapping ACP processes must upload each raster once');
    for (const result of results) if (result.status === 'rejected') throw result.reason;
    await run([0, 1], 1);
    assert.equal(fixture.uploads.length - uploadStart, 2, 'fresh ACP process uploaded a cached raster');
    const recorded = fixture.inference.slice(inferenceStart);
    const ids = new Map(uploaded.map(({id, image}) => [image.readUInt32BE(16), id]));
    const expected = [[ids.get(32), ids.get(32)], [ids.get(32), ids.get(33)]];
    assert.ok(recorded.every(row => row.beta?.includes(beta)));
    assert.ok(recorded.every(row => row.sources.every(source => source.type === 'file')));
    assert.deepEqual(recorded.slice(0, 2).map(row => row.sources.map(s => s.file_id)).sort(), expected.sort());
    assert.deepEqual(recorded[2].sources.map(source => source.file_id), [ids.get(32), ids.get(33)]);
    return {processes:3, uploads:2, sharedRasterPosts:1, inference:3, sameSharedID:true};
  } finally {
    fixture.setReceiptGate(undefined);
  }
}
