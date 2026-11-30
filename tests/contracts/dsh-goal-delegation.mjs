// Two real Go ACP processes with exact models and disposable local journals.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdir, mkdtemp, readFile, realpath, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { closeLoopback, listenJson, streamCompletion } from '../fixtures/loopback-model.mjs';

const home = await realpath(await mkdtemp(join(tmpdir(), 'pero-goal-delegate-')));
const cwd = join(home, 'workspace');
await mkdir(cwd);
const errors = [], scripts = [];
let count = 0, currentGoal;
const {server, url} = await listenJson(async (request, response, body) => {
  assert.equal(request.url, '/v1/chat/completions');
  assert.equal(request.headers.authorization, 'Bearer goal-fixture');
  const script = scripts.shift();
  assert.ok(script, 'unexpected model request');
  const names = (body.tools ?? []).map(tool => tool.function.name);
  const last = body.messages.at(-1);
  if (script.final) assert.deepEqual(names, [], 'closing reply must not have tools');
  else assert.ok(names.includes('get_goal'));
  assert.equal(names.includes('create_goal'), script.create ?? false, 'create_goal request '+count+' '+JSON.stringify(last));
  assert.equal(names.includes('update_goal'), script.update ?? false, 'update_goal request '+count+' '+JSON.stringify(last));
  if (script.text) assert.match(last.content, script.text);
  if (script.providerError) {
    count++;
    response.writeHead(400, {'content-type':'application/json'}).end(JSON.stringify({
      error:{type:'invalid_request_error',message:'Synthetic Goal round rejected'},
    }));
    return;
  }
  if (script.wait) await script.wait();
  if (script.hold) {
    count++;
    script.hold();
    return; // Leave the request open until ACP cancels it.
  }
  const command = script.call?.(last);
  const finish = command ? 'tool_calls' : (script.finish ?? 'stop');
  const delta = command ? {tool_calls: [{index: 0, id: 'call-'+count, type: 'function',
    function: {name: command[0], arguments: JSON.stringify(command[1])}}]} : {content: script.reply ?? 'Checked current Goal.'};
  streamCompletion(response, {id:'goal-'+ ++count, model:body.model, delta, finish});
}, errors);

async function acp(run) {
  const exe = resolve(process.argv[2] || 'target/debug/pero-agent-acp');
  const child = spawn(exe, ['--endpoint', url+'/v1', '--model', 'fixture-model', '--api-key-env', 'FIXTURE_KEY',
    '--enable-goal', '--max-retries', '0', '--output-limit-recoveries', '1', '--workspace', cwd, '--session-dir', join(home, 'journal')],
  {cwd, env:{PATH:process.env.PATH, HOME:home, USERPROFILE:home, FIXTURE_KEY:'goal-fixture'}, stdio:['pipe','pipe','inherit']});
  const done = once(child, 'close');
  let id = 0, killed = false;
  const waiters = new Map();
  const replies = [], notifications = [];
  child.once('close', () => {
    for (const [id, reply] of waiters) reply({id,error:{message:'ACP process exited'}});
  });
  const lines = createInterface({input:child.stdout});
  lines.on('line', line => {
    const message = JSON.parse(line);
    if (message.method === 'session/update' && message.params.update.sessionUpdate === 'agent_message_chunk')
      replies.push(message.params.update.content.text);
    if (message.method === '_pero/goal/background_finished') notifications.push(message.params);
    waiters.get(message.id)?.(message);
  });
  const rpc = (method, params) => new Promise((ok, fail) => {
    const request = ++id;
    const timer = setTimeout(() => fail(Error('ACP timeout: '+method+'; fixture: '+errors.join('; '))), 10_000);
    waiters.set(request, message => {
      clearTimeout(timer);
      waiters.delete(request);
      if (message.error) fail(Error(JSON.stringify(message.error)+'; fixture: '+errors.join('; ')));
      else ok(message.result);
    });
    child.stdin.write(JSON.stringify({jsonrpc:'2.0', id:request, method, params})+'\n');
  });
  try {
    const init = await rpc('initialize',{protocolVersion:1, clientCapabilities:{}});
    const cancel = sessionId => child.stdin.write(JSON.stringify({jsonrpc:'2.0', method:'session/cancel', params:{sessionId}})+'\n');
    const crash = async () => {
      killed = child.kill('SIGKILL');
      assert.ok(killed, 'the running ACP child must receive SIGKILL');
      await done;
    };
    await run({rpc, replies, notifications, init, cancel, crash, prompt:async (sessionId, text, ...steps) => {
      scripts.push(...steps);
      assert.equal((await rpc('session/prompt',{sessionId, prompt:[{type:'text',text}]})).stopReason, 'end_turn');
      assert.deepEqual(errors, []);
      assert.equal(scripts.length, 0, 'not all required model calls took place');
    }});
  } finally {
    child.stdin.end();
    const timer = setTimeout(() => child.kill('SIGKILL'), 10_000);
    try { assert.deepEqual(await done, killed ? [null,'SIGKILL'] : [0,null]); } finally { clearTimeout(timer); }
  }
}

const read = (observe, exposed={}) => [
  {...exposed, call:() => ['get_goal',{}]},
  {...exposed, call:last => observe(JSON.parse(last.content))},
];
const mutation = (action, fields={}) => ['update_goal',{goal_id:currentGoal.id, revision:currentGoal.revision, action, ...fields}];
const options = {cwd, mcpServers:[]};
const journal = async id => (await readFile(join(home,'journal',id+'.jsonl'),'utf8')).trimEnd().split('\n').map(line => JSON.parse(line).event).filter(Boolean);
async function heldTerminalTurn(rpc, id, action, blocker) {
  const before = count;
  const round = action === 'blocked' ? 3 : 1;
  let notify;
  const held = new Promise(resolve => { notify = resolve; });
  let goalRef, toolCallId;
  for (let n = 1; n < round; n++) scripts.push({update:true,text:new RegExp('Goal round '+n+'/4')});
  if (action) {
    scripts.push(
      {update:true,text:new RegExp('Goal round '+round+'/4'),call:() => ['get_goal',{}]},
      {update:true,call:last => {
        const {goal} = JSON.parse(last.content);
        goalRef = [goal.id,goal.revision,goal.roundsStarted];
        toolCallId = 'call-'+count;
        return ['update_goal',{goal_id:goal.id,revision:goal.revision,action,
          ...(action === 'blocked' ? {blocked_reason:blocker} : {})}];
      }},
      {final:true,text:/write a closing response/i,hold:notify});
  } else {
    scripts.push({update:true,text:/Goal round 1\/4/,hold:notify});
  }
  const turn = rpc('session/prompt',{sessionId:id,prompt:[{type:'text',text:'/goal start 4 Verify interrupted wrap-up'}]});
  await Promise.race([held, turn.then(() => assert.fail('turn ended before the held request'))]);
  assert.equal(count,before+round+(action ? 2 : 0));
  assert.deepEqual(errors,[]);
  return {turn,goalRef,toolCallId};
}

try {
  let sessionId;
  const settled = [];
  const blocker = 'The frozen source is unavailable.';
  await acp(async ({rpc,prompt}) => {
    sessionId = (await rpc('session/new',options)).sessionId;
    await prompt(sessionId, 'Ordinary input has no mutation authority.',
      {call:() => ['create_goal',{objective:'Must not run'}]}, {});
    await prompt(sessionId, '/goal delegate Recover only, without Goal changes.',
      {create:true, update:true, finish:'length'},
      {text:/previous turn reached/i, call:() => ['create_goal',{objective:'Synthetic must not run'}]}, {});
    await prompt(sessionId, 'Read Goal after the negative controls.',
      ...read(value => assert.deepEqual(value, {goal:null})));
    await prompt(sessionId, '/goal delegate Create a two-round verification goal.',
      {create:true, update:true, call:() => ['create_goal',{objective:'Verify the experiment',max_goal_rounds:2}]},
      {update:true, text:/Goal round 1\/2/, call:() => ['get_goal',{}]},
      {update:true, call:last => {
        const state = JSON.parse(last.content);
        currentGoal = state.goal;
        assert.deepEqual([state.activation, currentGoal.revision, currentGoal.roundsStarted], ['armed',1,1]);
        return mutation('blocked',{blocked_reason:'Need a sample'});
      }},
      {update:true, call:last => {
        assert.match(last.content, /at least 3 admitted/);
        return ['pero_goal_stop',{outcome:'paused'}];
      }});
    await prompt(sessionId, '/goal delegate Edit the goal without resuming it.',
      {create:true,update:true,call:() => mutation('edit',{objective:'Verify the revised experiment',max_goal_rounds:3})});
  });
  const before = count;
  await acp(async ({rpc,prompt,replies,cancel}) => {
    await rpc('session/load',{...options,sessionId});
    assert.equal(count,before,'opening a saved Goal did not start it');
    const status = {sessionId,prompt:[{type:'text',text:'/goal status'}]};
    const beforeStatus = replies.length;
    await prompt(sessionId,'/goal status');
    const rawStatus = replies.slice(beforeStatus).join('');
    assert.match(rawStatus,/Verify the revised experiment/);
    const automatic = {type:'text',text:'Host-provided App Use workflow fixture'};
    const merged = {...status,prompt:[...status.prompt,automatic],_meta:{'pero.hostPromptContext':1}};
    const beforeEnriched = replies.length;
    assert.equal((await rpc('session/prompt',merged)).stopReason,'end_turn');
    assert.equal(replies.slice(beforeEnriched).join(''),rawStatus);
    for(const rejected of [
      {...merged,_meta:undefined},
      {...merged,_meta:{'pero.hostPromptContext':2}},
      {...merged,_meta:{'pero.hostPromptContext':0}},
      {...merged,_meta:{'pero.hostPromptContext':'1'}},
      {...merged,prompt:[...status.prompt,{type:'image',data:'AA==',mimeType:'image/png'}]},
    ]) await assert.rejects(rpc('session/prompt',rejected),/no attachments/);
    assert.equal(count,before,'Goal status must never call the model');

    await prompt(sessionId,'Read the retained Goal without mutating.',
      ...read(({goal,activation}) => {
        assert.deepEqual([goal.id,goal.revision,goal.roundsStarted,goal.phase,goal.objective,activation],
          [currentGoal.id,2,1,'paused','Verify the revised experiment','disarmed']);
      }));
    await prompt(sessionId,'/goal delegate Try an old edit and a model resume.',
      {create:true,update:true,call:() => mutation('edit',{objective:'Stale update must not apply'})},
      {create:true,update:true,call:last => {
        assert.match(last.content,/stale or missing Goal reference/);
        return mutation('resume',{revision:2});
      }},
      {create:true,update:true,call:last => assert.match(last.content,/only the operator can resume/)});
    await prompt(sessionId,'/goal resume',
      {update:true,text:/Goal round 2\/3/,call:() => mutation('complete',{revision:2})},
      {final:true,text:/write a closing response/i, reply:'Verification closing receipt.'});
    assert.ok(replies.join('').includes('Verification closing receipt.'));
    await prompt(sessionId,'Read final Goal.',
      ...read(({goal,activation}) => assert.deepEqual([goal.id,goal.revision,goal.roundsStarted,goal.phase,activation],
        [currentGoal.id,2,2,'complete','disarmed'])));
    const other = (await rpc('session/new',options)).sessionId;
    await prompt(other,'Read Goal from an unrelated root.', ...read(value => assert.deepEqual(value, {goal:null})));
    await prompt(other,'/goal start 1 Verify the cap-one closing response',
      {update:true,text:/Goal round 1\/1/,call:() => ['get_goal',{}]},
      {update:true,call:last => {
        currentGoal = JSON.parse(last.content).goal;
        return mutation('complete');
      }},
      {final:true,text:/cap-one closing response.*write a closing response/i,
        call:() => mutation('blocked',{blocked_reason:'Closing step cannot act'})});
    await prompt(other,'Read the cap-one result.',
      ...read(({goal}) => assert.deepEqual([goal.id,goal.roundsStarted,goal.phase],[currentGoal.id,1,'complete'])));
    await prompt(other,'/goal delegate Mark the current Goal complete directly.',
      {create:true,update:true,call:() => ['create_goal',{objective:'Direct-control setup',max_goal_rounds:2}]},
      {update:true,text:/Goal round 1\/2/,call:() => ['get_goal',{}]},
      {update:true,call:last => {
        currentGoal = JSON.parse(last.content).goal;
        return ['pero_goal_stop',{outcome:'paused'}];
      }});
    await prompt(other,'/goal delegate Complete the paused Goal with no autonomous wrap-up.',
      {create:true,update:true,call:() => mutation('complete')});
    const beforeClear = count;
    for(const expected of ['Goal cleared.','No goal to clear.']){
      const last = replies.length;
      await prompt(other,'/goal clear');
      assert.equal(replies.slice(last).join(''),expected);
    }
    assert.equal(count,beforeClear,'clear and repeated clear must not call the model');
    await prompt(other,'Read after the operator cleared the Goal.',
      ...read(value => assert.deepEqual(value, {goal:null})));

    const beforeCap = count;
    const firstCapReply = replies.length;
    await prompt(other,'/goal start 1 Verify the cap checkpoint',
      {update:true,text:/Goal round 1\/1/});
    const capRef = replies.slice(firstCapReply).join('').match(/Ref: ([a-zA-Z0-9_-]+)@1/)?.[1];
    assert.ok(capRef,'the exhausted Goal must report its original reference');
    await prompt(other,`/goal edit ${capRef}@1 2`);
    assert.equal(count,beforeCap+1,'raising the cap must not trigger another round');
    await prompt(other,'/goal delegate Try to rearm the exhausted Goal after raising its cap.',
      {create:true,update:true,call:() => ['update_goal',{goal_id:capRef,revision:2,action:'resume'}]},
      {create:true,update:true,call:last => assert.match(last.content,/only the operator can resume/)});
    assert.equal(count,beforeCap+3,'delegation must not run a Goal round');
    await prompt(other,'/goal resume',
      {update:true,text:/Goal round 2\/2/});
    assert.equal(count,beforeCap+4,'operator resume consumes only the next round');
    await prompt(other,'Read the exhausted Goal after explicit resume.',
      ...read(({goal,activation}) => assert.deepEqual(
        [goal.id,goal.revision,goal.roundsStarted,goal.phase,goal.blockedReason.code,activation],
        [capRef,2,2,'blocked','round-limit','disarmed'])));
    for (const action of ['complete','blocked']) {
      const id = (await rpc('session/new',options)).sessionId;
      const {turn,goalRef} = await heldTerminalTurn(rpc,id,action,blocker);
      const beforeStop = count;
      cancel(id);
      assert.equal((await turn).stopReason,'cancelled','Stop cancels the reply, not the accepted decision');
      assert.equal(count,beforeStop,'Stop must not trigger an extra request');
      settled.push({id,goalRef,action});
    }
  });
  let interrupted;
  for (const action of ['complete','blocked',null]) {
    await acp(async ({rpc,crash}) => {
      const id = (await rpc('session/new',options)).sessionId;
      const {turn,goalRef,toolCallId} = await heldTerminalTurn(rpc,id,action,blocker);
      const rejected = assert.rejects(turn,/ACP process exited/);
      const events = await journal(id);
      assert.equal(events.some(({type,data}) => type === 'tool/result' && data.toolCallId === toolCallId
        && !data.isError && data.meta?.peroGoalReceipt), Boolean(action),'exact successful decision receipt is durable at the held request');
      const admitted = events.findLast(({type}) => type === 'pero/goal/admitted').data;
      await crash();
      await rejected;
      if (action) settled.push({id,goalRef,action});
      else interrupted = {id,goalRef:[admitted.goalId,admitted.revision,admitted.number]};
    });
  }
  const beforeReopen = count;
  await acp(async ({rpc,prompt,replies}) => {
    for (const {id,goalRef,action} of settled) {
      await rpc('session/load',{...options,sessionId:id});
      const offset = replies.length;
      const beforeStatus = count;
      await prompt(id,'/goal status');
      assert.equal(count,beforeStatus);
      assert.match(replies.slice(offset).join(''),action === 'complete' ? /completed by model/ : /blocked by model/);
      await prompt(id,'Read the Goal settled before the interrupted summary.',...read(({goal,activation}) => {
        assert.deepEqual([goal.id,goal.revision,goal.roundsStarted],goalRef);
        assert.equal(goal.phase,action);
        assert.equal(activation,'disarmed');
        if (action === 'blocked') assert.deepEqual(goal.blockedReason,{code:'model-reported',message:blocker});
      }));
    }
    await rpc('session/load',{...options,sessionId:interrupted.id});
    await prompt(interrupted.id,'Read the Goal interrupted before any decision.',...read(({goal,activation}) => {
      assert.deepEqual([goal.id,goal.revision,goal.roundsStarted],interrupted.goalRef);
      assert.equal(goal.phase,'active');
      assert.equal(activation,'disarmed');
    }));
    assert.ok(!(await journal(interrupted.id)).some(({type}) => type === 'pero/goal/stopped'),'no terminal fact without a successful receipt');
    const beforePause = count;
    const offset = replies.length;
    await prompt(interrupted.id,'/goal pause');
    assert.match(replies.slice(offset).join(''),/paused by operator/);
    assert.equal(count,beforePause,'operator pause must not call the model');
    for (const [sessionId,text] of [
      [interrupted.id,'/goal pause'], [interrupted.id,'/goal pause unexpected'],
      [settled[0].id,'/goal pause'], [settled[1].id,'/goal pause'],
      [(await rpc('session/new',options)).sessionId,'/goal pause'],
    ]) {
      await assert.rejects(rpc('session/prompt',{sessionId,prompt:[{type:'text',text}]}), /pause|no goal/);
    }
    assert.equal(count,beforePause,'rejected pauses must not call the model');
  });
  assert.equal(count,beforeReopen+2*(settled.length+1),'loads and statuses do not run Goal rounds');
  const [interruptedGoalID, interruptedRevision, consumedRound] = interrupted.goalRef;
  assert.deepEqual((await journal(interrupted.id)).filter(({type}) => type === 'pero/goal/stopped').map(({data})=>data),
    [{goalId:interruptedGoalID,revision:interruptedRevision,nextRevision:interruptedRevision+1,reason:'paused',by:'operator'}]);
  await acp(async ({rpc,prompt}) => {
    const beforeLoad = count;
    await rpc('session/resume',{...options,sessionId:interrupted.id});
    assert.equal(count,beforeLoad,'reopening the explicitly paused Goal must not run a round');
    await prompt(interrupted.id,'Read the explicitly paused Goal.',...read(({goal,activation}) => {
      assert.deepEqual([goal.id,goal.revision,goal.roundsStarted,goal.phase,activation],
        [interruptedGoalID,interruptedRevision+1,consumedRound,'paused','disarmed']);
    }));
    await prompt(interrupted.id,'/goal delegate Try the pre-pause reference.',
      {create:true,update:true,call:() => ['update_goal',{goal_id:interruptedGoalID,revision:interruptedRevision,action:'complete'}]},
      {create:true,update:true,call:last => assert.match(last.content,/stale or missing Goal reference/)});
    await prompt(interrupted.id,'/goal resume',
      {update:true,text:/Goal round 2\/4/,call:() => ['update_goal',{goal_id:interruptedGoalID,revision:interruptedRevision+1,action:'complete'}]},
      {final:true});
  });
  for (const providerError of [false,true]) {
    let limitedSession, limitedGoal;
    const reason = providerError ? 'provider-error' : 'max-tokens';
    await acp(async ({rpc,replies}) => {
      limitedSession = (await rpc('session/new',options)).sessionId;
      scripts.push({update:true,text:/Goal round 1\/2/,providerError,finish:'length',reply:'Partial Goal output.'});
      const response = rpc('session/prompt',{sessionId:limitedSession,
        prompt:[{type:'text',text:'/goal start 2 Keep the interrupted fixture Goal'}]});
      if (providerError) await assert.rejects(response,/HTTP 400/);
      else assert.equal((await response).stopReason,'max_tokens');
      assert.match(replies.join(''),new RegExp(reason));
      const events = await journal(limitedSession);
      const admitted = events.filter(({type})=>type==='pero/goal/admitted');
      assert.equal(admitted.length,1);
      limitedGoal = admitted[0].data.goalId;
      assert.equal(events.filter(({type,data})=>type==='pero/goal/stopped' && data.reason===reason).length,1);
    });
    await acp(async ({rpc,prompt}) => {
      const beforeLoad = count;
      await rpc('session/resume',{...options,sessionId:limitedSession});
      assert.equal(count,beforeLoad);
      await prompt(limitedSession,'Read the interrupted Goal without rearming it.',...read(({goal,activation}) => {
        assert.deepEqual([goal.id,goal.revision,goal.roundsStarted,goal.phase,activation],
          [limitedGoal,1,1,'active','disarmed']);
      }));
      const beforePause = count;
      await prompt(limitedSession,'/goal pause');
      assert.equal(count,beforePause);
      await prompt(limitedSession,'/goal resume',
        {update:true,text:/Goal round 2\/2/,call:() => ['update_goal',{goal_id:limitedGoal,revision:2,action:'complete'}]},
        {final:true});
    });
  }
  let backgroundID, backgroundGoal;
  await acp(async ({rpc,notifications,init,cancel}) => {
    assert.equal(init.agentCapabilities._meta['pero.goalBackground'],1);
    backgroundID = (await rpc('session/new',options)).sessionId;
    const current = {sessionId:backgroundID, prompt:[{type:'text',text:'/goal status'}]};
    const beforeMalformed = count;
    await assert.rejects(rpc('session/prompt',{...current,_meta:{'pero.goalBackground':'true'}}),/must be a boolean/);
    assert.equal(count,beforeMalformed);
    let roundStarted;
    const admitted = new Promise(resolve => { roundStarted = resolve; });
    scripts.push(
      {create:true,update:true,call:() => ['create_goal',{objective:'Run two detached fixture rounds',max_goal_rounds:2}]},
      {update:true,text:/Goal round 1\/2/,reply:'Round one passed'},
      {update:true,text:/Goal round 2\/2/,hold:roundStarted},
    );
    const start = await rpc('session/prompt',{sessionId:backgroundID,
      prompt:[{type:'text',text:'/goal delegate Create a two-round fixture Goal.'}],
      _meta:{'pero.goalBackground':true}});
    assert.equal(start.stopReason,'end_turn','background admission must respond while round two can still be held');
    assert.equal(start._meta['pero.goalBackground'],true);
    let hardDeadline;
    try {
      await Promise.race([admitted,new Promise((_,reject) => {
        hardDeadline=setTimeout(() => reject(Error('background round did not start')),4000);
      })]);
    } finally { clearTimeout(hardDeadline); }
    const followup = text => rpc('session/prompt',{sessionId:backgroundID,prompt:[{type:'text',text}],_meta:{'pero.goalBackground':true}});
    await assert.rejects(rpc('session/prompt',{sessionId:backgroundID,prompt:[{type:'text',text:'Do not run concurrently'}]}),/active prompt/);
    await assert.rejects(followup('/goal clear'),/not a command/);
    const beforePending = count;
    const queued = followup('Pending human text must not dispatch after cancellation.');
    assert.equal(await Promise.race([queued.then(()=>true),new Promise(resolve=>setTimeout(resolve,80,false))]),false);
    await assert.rejects(followup('An additional pending human turn.'),/already has a human follow-up/);
    assert.equal(count,beforePending);
    cancel(backgroundID);
    assert.deepEqual(await queued,{stopReason:'cancelled'});
    assert.equal(count,beforePending);

    for (let i=0; notifications.length===0 && i<100; i++) await new Promise(resolve => setTimeout(resolve,20));
    assert.equal(notifications.length,1);
    assert.equal(notifications[0].sessionId,backgroundID);
    assert.deepEqual(notifications[0].result,{stopReason:'cancelled'});
    assert.equal(typeof notifications[0].requestId,'number');
    const events = await journal(backgroundID);
    const queuedFact=events.find(e=>e.type==='pero/goal/human-queued').data;
    assert.ok(events.some(e=>e.type==='pero/goal/human-withdrawn' && e.data.id===queuedFact.id));
    assert.ok(!events.some(e=>e.type==='user/message' && e.data.id===queuedFact.id));
    const admittedFacts = events.filter(({type})=>type==='pero/goal/admitted').map(({data})=>data);
    assert.deepEqual(admittedFacts.map(x=>x.number),[1,2]);
    backgroundGoal=admittedFacts[0].goalId;
    assert.deepEqual(events.filter(({type})=>type==='pero/goal/stopped').map(({data})=>data),
      [{goalId:backgroundGoal,revision:1,nextRevision:2,reason:'paused',by:'operator'}]);
  });
  await acp(async ({rpc,prompt}) => {
    const beforeLoad = count;
    await rpc('session/resume',{...options,sessionId:backgroundID});
    assert.equal(count,beforeLoad,'background authority does not survive reconnect');
    await prompt(backgroundID,'Read the paused background Goal.',...read(({goal,activation}) => {
      assert.deepEqual([goal.id,goal.revision,goal.roundsStarted,goal.phase,activation],[backgroundGoal,2,2,'paused','disarmed']);
    }));
  });
  await acp(async ({rpc,notifications}) => {
    const sessionId=(await rpc('session/new',options)).sessionId;
    const first=Promise.withResolvers(),release=Promise.withResolvers();
    scripts.push(
      {create:true,update:true,call:()=>['create_goal',{objective:'Observe operator input before round two',max_goal_rounds:2}]},
      {update:true,text:/Goal round 1\/2/,wait:()=>{first.resolve();return release.promise;}},
      {text:/^Operator input for the next round\.$/},
      {update:true,text:/Goal round 2\/2/},
    );
    const send=text=>rpc('session/prompt',{sessionId,prompt:[{type:'text',text}],_meta:{'pero.goalBackground':true}});
    assert.equal((await send('/goal delegate Create a fixture Goal.')).stopReason,'end_turn');
    await first.promise;
    const pending=send('Operator input for the next round.');
    assert.equal(await Promise.race([pending.then(()=>true),new Promise(resolve=>setTimeout(resolve,80,false))]),false);
    release.resolve();
    assert.equal((await pending).stopReason,'end_turn');
    for(let i=0;notifications.length===0&&i<100;i++)await new Promise(resolve=>setTimeout(resolve,20));
    assert.deepEqual(notifications.map(n=>n.result),[{stopReason:'end_turn'}]);
    const events=await journal(sessionId);
    const timeline=events.filter(e=>e.type==='pero/goal/admitted' || e.type==='user/message' && e.data.content?.some(x=>x.text==='Operator input for the next round.'));
    assert.deepEqual(timeline.map(e=>e.type==='pero/goal/admitted'?e.data.number:'human'),[1,'human',2]);
    assert.equal(timeline[1].data.source?.kind,'user');
  });
  let interruptedID, stagedID;
  const stagedText='Recover this accepted human message exactly once.';
  await acp(async ({rpc,crash}) => {
    interruptedID=(await rpc('session/new',options)).sessionId;
    const running=Promise.withResolvers();
    scripts.push(
      {create:true,update:true,call:()=>['create_goal',{objective:'Hold the Goal while a human turn is queued',max_goal_rounds:2}]},
      {update:true,text:/Goal round 1\/2/,hold:running.resolve},
    );
    const send=text=>rpc('session/prompt',{sessionId:interruptedID,prompt:[{type:'text',text}],_meta:{'pero.goalBackground':true}});
    assert.equal((await send('/goal delegate Create a fixture Goal.')).stopReason,'end_turn');
    await running.promise;
    const pending=assert.rejects(send(stagedText),/ACP process exited/);
    const deadline=Date.now()+3500;
    for (;;) {
      const entry=(await journal(interruptedID)).find(e=>e.type==='pero/goal/human-queued');
      if (entry) {
        stagedID=entry.data.id;
        assert.equal(entry.data.text,stagedText);
        assert.equal(entry.data.owner,interruptedID);
        break;
      }
      assert.ok(Date.now()<deadline,'the follow-up must be durable before the crash');
      await new Promise(resolve=>setTimeout(resolve,15));
    }
    const before=count;
    await crash();
    await pending;
    assert.equal(count,before,'no queued inference runs before the crash');
  });
  await acp(async ({rpc,prompt}) => {
    const before=count;
    await rpc('session/load',{...options,sessionId:interruptedID,_meta:{'pero.quietLoad':1}});
    await prompt(interruptedID,'/goal status');
    assert.equal(count,before,'quiet load and status must not wake the queued prompt');
    await prompt(interruptedID,'Deliberately continue after reconnect.',
      {text:/^Recover this accepted human message exactly once\.$/},
      {text:/^Deliberately continue after reconnect\.$/});
    const entries=(await journal(interruptedID)).filter(e=>e.type==='user/message' && e.data.id===stagedID);
    assert.equal(entries.length,1,'one canonical user admission for the original ID');
    const receipts=(await journal(interruptedID)).filter(e=>e.type==='step/start' && e.data.deferredUser===stagedID);
    assert.equal(receipts.length,1,'first step durably consumes the staged identity');
  });
  await acp(async ({rpc,prompt}) => {
    const before=count;
    await rpc('session/resume',{...options,sessionId:interruptedID});
    await prompt(interruptedID,'Another unrelated turn.',{text:/^Another unrelated turn\.$/});
    assert.equal(count,before+1,'normal resume must not replay a started message');
    assert.equal((await journal(interruptedID)).filter(e=>e.type==='user/message' && e.data.id===stagedID).length,1);
  });
  for (const {id,goalRef,action} of settled) {
    const stops = (await journal(id)).flatMap(({type,data}) => type === 'pero/goal/stopped' ? [data] : []);
    assert.deepEqual(stops,[{
      goalId:goalRef[0],revision:goalRef[1],reason:action === 'complete' ? 'completed' : 'blocked',by:'model',
      ...(action === 'blocked' ? {detail:blocker} : {})
    }],'the original decision settles exactly once without a pause marker');
  }
  assert.deepEqual(errors,[]);
  console.log('DSH Goal delegation passed through real ACP processes: exact tool authority, no synthetic replay mutations, revision and pause preserved, idle operator pause, explicit resume, model completion, operator clear, durable cap blocking and terminal decisions surviving Stop and SIGKILL during the closing reply, and exactly-once human input recovery after SIGKILL before admission.');
} finally {
  await closeLoopback(server);
  await rm(home,{recursive:true,force:true});
}
