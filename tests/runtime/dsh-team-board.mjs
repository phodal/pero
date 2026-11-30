// Real Rust Host, real Go ACP, and a deterministic loopback model.
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {EventEmitter,once} from 'node:events';
import {mkdir,mkdtemp,realpath,rm,writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {createInterface} from 'node:readline';
import Ajv2020 from 'ajv/dist/2020.js';
import schema from '../../protocol/generated/host.schema.json' with {type:'json'};
import {closeLoopback,listenJson,streamCompletion} from '../fixtures/loopback-model.mjs';

const [host,agent]=process.argv.slice(2,4).map(path=>resolve(path));
const withElectron=process.argv.includes('--electron');
const repo=resolve(import.meta.dirname,'../..');
assert.ok(host && agent,'supply the built pero-host and pero-agent-acp');
const root=await realpath(await mkdtemp(join(tmpdir(),'pero-team-board-')));
let serial=0, modelRequests=0;
const modelErrors=[];
const additionalTasks=Array.from({length:5},(_,i)=>`Team display task ${i+3}`);
const fixtureSubjects=new Set(['Task from team-a','Task from team-b','Other root live task','Active root live task',...additionalTasks]);
const descriptionFor=subject=>`Evidence for ${subject}.\nIndependent second line.`;
const editPrompt='Revise the description of the selected active task';
const editedDescription='Revised evidence for A.\nCompare both receipts.';
const statePrompts=new Map([
  ['Claim the first Team display task',{task_id:'1',expected_revision:2,action:'claim'}],
  ['Complete the first Team display task',{task_id:'1',expected_revision:3,action:'complete'}],
]);
const goalObjective='Verify the saved Desktop Goal';
const goalRoundReply='Recorded the seeded Goal round.';
const goalProbe='Check retained Goal conversation';
const goalProbeReply='Ordinary follow-up reached the model.';
const created=new Map();
const {server,url}=await listenJson((_req,res,body)=>{
  modelRequests++;
  const last=body.messages.at(-1);
  const id='team-fixture-'+(++serial);
  if(last.role==='user'){
    // Desktop appends its App Use context to the first user line. That context
    // is not a task subject and would exceed the tool's 200-character limit.
    assert.equal(typeof last.content,'string');
    const subject=last.content.split('\n',1)[0];
    if(subject.startsWith('Goal round 1/1.') && subject.includes(goalObjective)){
      streamCompletion(res,{id,model:body.model,finish:'stop',delta:{content:goalRoundReply}});
      return;
    }
    if(subject===goalProbe){
      const history=JSON.stringify(body.messages);
      assert.ok(history.includes(goalRoundReply),'the seeded model turn must survive reconnection');
      assert.doesNotMatch(history,/\/goal status|\/goal start|Rounds: 1\/1 \(round-limit\)|Ref: [a-zA-Z0-9_-]+@1/,
        'local slash commands and status receipts are not model history');
      streamCompletion(res,{id,model:body.model,finish:'stop',delta:{content:goalProbeReply}});
      return;
    }
    const edit=subject===editPrompt;
    const state=statePrompts.get(subject);
    assert.ok(edit || state || fixtureSubjects.has(subject),'unexpected user prompt for the fixture');
    const name=edit || state?'team_task_update':'team_task_create';
    assert.ok(body.tools?.some(tool=>tool.function.name===name));
    const description=edit || state?editedDescription:descriptionFor(subject);
    created.set(id,{subject:edit || state?'Task from team-a':subject,description});
    const input=state ?? (edit?{task_id:'1',expected_revision:1,action:'edit',description}:{subject,description});
    streamCompletion(res,{id,model:body.model,finish:'tool_calls',delta:{tool_calls:[{
      index:0,id,type:'function',function:{name,
        arguments:JSON.stringify(input)},
    }]}});
  }else{
    assert.equal(last.role,'tool');
    assert.ok(created.has(last.tool_call_id),'tool reply must belong to the current fixture call');
    const {subject,description}=JSON.parse(last.content);
    assert.deepEqual({subject,description},created.get(last.tool_call_id),'task mutation must succeed');
    created.delete(last.tool_call_id);
    streamCompletion(res,{id,model:body.model,finish:'stop',delta:{content:'task recorded'}});
  }
},modelErrors);
const registry=join(root,'agents.json');
await writeFile(registry,JSON.stringify([{id:'team-fixture',name:'Team fixture',command:agent,
  args:['--endpoint',url+'/v1','--model','fixture-model','--api-key-env','FIXTURE_KEY',
    '--selectable-model','other-fixture-model','--enable-subagents','--enable-team','--enable-goal','--session-dir',join(root,'acp'),'--max-retries','0'],
  env:{FIXTURE_KEY:'team-fixture'},
}]));
const inherited=Object.fromEntries(Object.entries(process.env).filter(([name])=>
  !/^(PERO_|XDG_|HOME$|USERPROFILE$)/.test(name) && !/(KEY|TOKEN|SECRET|PASSWORD|CREDENTIAL|PROXY)/i.test(name)));
const fixtureEnv={...inherited,HOME:root,USERPROFILE:root,PERO_AGENTS_FILE:registry,
  PERO_SETTINGS_PATH:join(root,'settings.json'),PERO_HISTORY_PATH:join(root,'history.jsonl'),
  PERO_ENV_FILE:join(root,'no-env'),PERO_BUILTIN_APPS_ROOT:'',PERO_BUILTIN_APPS:'',PERO_REQUIRED_APPS:'',
};
const peer=spawn(host,['--stdio'],{cwd:root,env:fixtureEnv,
  stdio:['pipe','pipe','pipe']});
let stderr='';
peer.stderr.on('data',data=>{stderr+=data});
const events=[];
const signal=new EventEmitter();
createInterface({input:peer.stdout}).on('line',line=>{
  const event=JSON.parse(line);
  events.push(event);
  signal.emit('event',event);
});
const exit=once(peer,'close');
void exit.catch(()=>{});
let peerStopped=false;
async function stopPeer(){
  if(peerStopped)return;
  peerStopped=true;
  peer.stdin.end();
  const kill=setTimeout(()=>peer.kill('SIGKILL'),15_000);
  try { assert.deepEqual(await exit,[0,null],stderr); } finally { clearTimeout(kill); }
}
const send=value=>peer.stdin.write(JSON.stringify(value)+'\n');
function waitFor(label,predicate,after=0){
  const existing=events.slice(after).find(predicate);
  if(existing)return Promise.resolve(existing);
  return new Promise((done,reject)=>{
    const receive=event=>{if(predicate(event)){clearTimeout(timer);signal.off('event',receive);done(event);}};
    const timer=setTimeout(()=>{
      signal.off('event',receive);
      reject(Error(`waiting for ${label}: ${stderr}\n${JSON.stringify(events.slice(-7))}`));
    },12_000);
    signal.on('event',receive);
  });
}
const waitKind=(thread,kind,after=0)=>waitFor(thread+': '+kind,
  event=>event.thread_id===thread && event.kind===kind,after);
const ajv=new Ajv2020({strict:true,strictTypes:false}).addSchema(schema);
async function read(thread,incarnation,kind='team_board',task){
  const request_id='board-'+(++serial);
  send({action:'read_team_board',thread_id:thread,incarnation,request_id,task});
  const event=await waitFor(request_id,e=>e.request_id===request_id);
  assert.equal(event.kind,kind,JSON.stringify(event));
  assert.equal(event.thread_id,thread);
  assert.equal(event.data.incarnation,incarnation);
  const name=kind==='team_board'?'TeamBoardEvent':kind==='team_task_detail'?'TeamTaskDetailEvent':'TeamBoardErrorEvent';
  const validate=ajv.getSchema(`${schema.$id}#/$defs/${name}`);
  assert.ok(validate(event),JSON.stringify(validate.errors));
  return event.data.board ?? event.data.task ?? event.data.reason;
}
function assertHint(event, incarnation, revision) {
  const validate=ajv.getSchema(`${schema.$id}#/$defs/TeamBoardChangedEvent`);
  assert.ok(validate(event),JSON.stringify(validate.errors));
  assert.deepEqual(event.data,{incarnation,revision});
}
async function configure(thread,value){
  const after=events.length;
  send({action:'configure',thread_id:thread,config_id:'team',value});
  await waitKind(thread,'configuration_changed',after);
}
async function checkElectron(boards, sessionIds, savedGoalStatus){
  const {expect}=await import('@playwright/test');
  const {electron}=await import('../e2e/electron.mjs');
  const out=join(repo,'test-results/dsh-team-board');
  await mkdir(out,{recursive:true});
  const app=await electron.launch({
    args:[...(process.platform==='darwin'?['--use-mock-keychain']:[]),join(repo,'desktop')],
    cwd:repo,env:{...fixtureEnv,PERO_HOST_EXECUTABLE:host,PERO_DESKTOP_DATA_DIR:join(root,'profile'),PERO_LOCALE:'en'},
  });
  let page, snapshot, phase='load Electron';
  const rendererErrors=[], receipts=[];
  const poll={timeout:30_000};
  const originalRequests=modelRequests;
  try {
    page=await app.firstWindow();
    page.on('pageerror',error=>rendererErrors.push(error.message));
    await page.waitForFunction(()=>!document.getElementById('loading') && window.peroDiagnostics);
    snapshot=()=>page.evaluate(()=>JSON.parse(window.peroDiagnostics.snapshot()));
    await page.exposeFunction('captureTeamReceipt',receipt=>receipts.push(receipt));
    await page.evaluate(()=>{
      window.pero.onEvent(event=>{
        if(['team_board','team_board_error','team_board_changed','team_task_detail','configuration_changed','model_changed','session_ready','turn_finished','session_error','command_rejected','acp_prompt_receipt'].includes(event.kind)){
          void window.captureTeamReceipt({thread:event.thread_id,id:event.request_id,kind:event.kind,data:event.data,text:event.text});
        }
      });
    });
    const click=async locate=>{
      await page.evaluate(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(done))));
      let bounds;
      await expect.poll(async()=>{
        bounds=locate(await snapshot());
        return !!bounds && [bounds.x,bounds.y,bounds.width,bounds.height].every(Number.isFinite)
          && bounds.width>0 && bounds.height>0;
      },poll).toBe(true);
      await page.mouse.click(bounds.x+bounds.width/2,bounds.y+bounds.height/2);
    };
    const active=state=>state.chats[state.activeChat];
    const team=chat=>chat?.settings?.options.find(option=>option.id==='team');
    const command=value=>page.evaluate(command=>window.pero.sessionCommand(command),value);
    const focusTeamMenu=async value=>{
      const options=active(await snapshot()).settings.options.filter(option=>option.category!=='thought_level');
      const index=options.findIndex(option=>option.id==='team');
      assert.ok(index>=0);
      await click(state=>state.composerBounds?.permissions);
      const frames=()=>page.evaluate(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(done))));
      await frames();
      if(options.length>1){
        for(let i=0;i<=index;i++) await page.keyboard.press('ArrowDown');
        await page.keyboard.press('Enter');
        await frames();
      } else await page.keyboard.press('ArrowDown');
      if(value==='on') await page.keyboard.press('ArrowDown');
      await page.keyboard.press('Enter');
    };
    const responses=()=>receipts.filter(e=>e.kind==='team_board' || e.kind==='team_board_error');
    const readBoard=async (thread,bounds)=>{
      const before=responses().length;
      await click(state=>state[bounds]);
      await expect.poll(()=>responses().length,poll).toBe(before+1);
      const receipt=responses()[before];
      assert.equal(receipt.kind,'team_board');
      assert.equal(receipt.thread,thread);
      assert.ok(receipt.id && !responses().slice(0,before).some(old=>old.id===receipt.id));

      await expect.poll(async()=>{
        const view=(await snapshot()).teamBoard;
        return view?.open && !view.pending && !view.failed ? view.board : null;
      },poll).toEqual(boards[thread]);
    };
    const taskDetail=state=>state.teamBoard?.expanded?.detail;
    const disclose=async (thread,task)=>{
      assert.equal((await snapshot()).teamBoard.expanded,null,'descriptions load only after clicking');
      const before=receipts.length;
      await click(state=>state.teamTaskBounds);
      await expect.poll(async()=>taskDetail(await snapshot()),poll).toEqual({
        id:task.id,revision:task.revision,description:descriptionFor(task.subject),
      });
      assert.deepEqual(receipts.slice(before).filter(e=>e.kind==='team_task_detail').map(e=>e.thread),[thread]);
    };
    await click(state=>state.sidebarButtonBounds?.sessions);
    // An untouched, closed draft is deliberately omitted from Desktop's saved
    // conversation catalog. Exercise it live, without faking a first message.
    const fresh='team-fresh';
    phase='open a live unused root in Electron';
    await command({action:'new_session',thread_id:fresh,agent_id:'team-fixture'});
    await expect.poll(()=>receipts.find(e=>e.kind==='session_ready' && e.thread===fresh)?.data.sessionId,poll).toEqual(expect.any(String));
    await click(state=>state.sessionRowBounds?.[fresh]);
    await expect.poll(async()=>(await snapshot()).activeContent,poll).toEqual({kind:'conversation',value:fresh});
    await command({action:'model',thread_id:fresh,model_id:'other-fixture-model'});
    await expect.poll(async()=>active(await snapshot())?.model,poll).toBe('other-fixture-model');
    await focusTeamMenu('on');
    await expect.poll(async()=>team(active(await snapshot()))?.current,poll).toBe('on');
    phase='turn off a model-selected but unused root from the real menu';
    const freshOff=receipts.length;
    assert.equal(team(active(await snapshot())).confirm_team_disable,undefined);
    await focusTeamMenu('off');
    await expect.poll(async()=>team(active(await snapshot()))?.current,poll).toBe('off');
    await expect.poll(()=>receipts.slice(freshOff).filter(e=>e.kind==='configuration_changed').map(e=>e.thread),poll).toEqual([fresh]);
    assert.equal((await snapshot()).composerBounds.teamDisableConfirm,null);

    phase='resolve a Goal command locally with Desktop App Use enabled';
    for(const hasSelection of [false,true]){
      const before=receipts.length;
      const selection={id:'goal-selected',kind:'selection',label:'Explicit context',source:'fixture:selection',
        content:{type:'text',text:'This is a user selection, not automatic Host context.'}};
      await command({action:'prompt',thread_id:fresh,text:'/goal status',...(hasSelection?{contexts:[selection]}:{})});
      await expect.poll(()=>receipts.slice(before).find(e=>e.kind==='session_error' && e.thread===fresh)?.text,poll)
        .toMatch(hasSelection ? /no attachments/ : /no goal in this session/);
      const assembly=receipts.slice(before).find(e=>e.kind==='acp_prompt_receipt' && e.thread===fresh);
      assert.deepEqual(assembly?.data.blocks.map(block=>block.source),
        hasSelection ? ['user','user_selected','app_use'] : ['user','app_use']);
      assert.equal(modelRequests,originalRequests,'Goal status must not call the model');
    }
    console.log('Electron Goal status: App Use context is accepted; explicit selection is rejected; no inference');


    const connected=new Set();
    for(const thread of ['team-a','team-b','team-a']){
      phase='select '+thread;
      await click(state=>state.sessionRowBounds?.[thread]);
      await expect.poll(async()=>(await snapshot()).activeContent,poll).toEqual({kind:'conversation',value:thread});
      assert.ok(!(await snapshot()).teamBoard?.open,'switching roots must close the old panel');
      if(!connected.has(thread)){
        phase='reconnect '+thread;
        await expect.poll(async()=>(await snapshot()).reconnectEligibility?.allowed,poll).toBe(true);
        await click(state=>state.retryButtonBounds);
        await expect.poll(async()=>active(await snapshot())?.state,poll).toBe('idle');
        connected.add(thread);
      }
      assert.equal(active(await snapshot())?.session_id,sessionIds[thread]);
      assert.equal(team(active(await snapshot())).confirm_team_disable,true,'reconnect retains model-use confirmation');
      phase='open Team board '+thread;
      await readBoard(thread,'teamButtonBounds');
      phase='refresh Team board '+thread;
      await readBoard(thread,'teamRefreshBounds');
      phase='expand saved task #1 for '+thread;
      await disclose(thread,boards[thread].tasks[0]);
      await page.screenshot({path:join(out,thread+'.png')});
    }
    assert.equal(modelRequests,originalRequests,'desktop reconnect and board reads cannot run inference');

    const live=async (value, expected)=>{
      const before=receipts.length;
      await command(value);
      const hints=()=>receipts.slice(before).filter(e=>e.kind==='team_board_changed' && e.thread===value.thread_id);
      await expect.poll(()=>{
        assert.deepEqual(modelErrors,[]);
        assert.deepEqual(receipts.slice(before).filter(e=>e.kind==='session_error' || e.kind==='command_rejected'),[]);
        return hints().length;
      },poll).toBe(1);
      const hint=hints()[0].data;
      if(value.thread_id==='team-a')expected={...expected,revision:hint.revision};
      await expect.poll(async()=>{
        const view=(await snapshot()).teamBoard;
        return view?.open && !view.pending && !view.failed ? view.board : null;
      },poll).toMatchObject(expected);
      return hint;
    };
    phase='live mode-only changes, without closing the Team board';
    const a='team-a', b='team-b';
    const beforeDisable=receipts.length;
    const changes=()=>receipts.slice(beforeDisable).filter(e=>['configuration_changed','team_board_changed'].includes(e.kind));
    phase='cancel the real Team off confirmation on restored root A';
    await focusTeamMenu('off');
    await expect.poll(async()=>(await snapshot()).composerBounds.teamDisableCancel,poll).toMatchObject({width:expect.any(Number)});
    await page.screenshot({path:join(out,'team-confirm-disable.png')});
    await click(state=>state.composerBounds?.teamDisableCancel);
    assert.equal(team(active(await snapshot())).current,'on');
    assert.deepEqual(changes(),[]);
    phase='confirm Team off on restored root A';
    await focusTeamMenu('off');
    await click(state=>state.composerBounds?.teamDisableConfirm);
    await expect.poll(async()=>{
      const state=await snapshot();
      return team(active(state))?.current==='off' && !state.teamBoard?.pending && state.teamBoard?.board?.enabled===false;
    },poll).toBe(true);
    assert.deepEqual(changes().filter(e=>e.kind==='configuration_changed').map(e=>e.thread),[a]);
    assert.deepEqual(changes().filter(e=>e.kind==='team_board_changed').map(e=>e.thread),[a]);
    assert.deepEqual((await snapshot()).teamBoard.board.tasks,[]);
    assert.equal((await snapshot()).teamBoard.expanded,null,'Team mode off closes the description');
    phase='turn Team on again and retain the original task versions';
    await focusTeamMenu('on');
    await expect.poll(async()=>{
      const state=await snapshot();
      return team(active(state))?.current==='on' ? state.teamBoard?.board?.tasks : null;
    },poll).toEqual(boards[a].tasks);
    assert.equal(modelRequests,originalRequests,'live mode changes cannot run inference');

    phase='mutate inactive root B while root A remains open';
    const before=responses().length;
    const hintB=await live({action:'prompt',thread_id:b,text:'Other root live task'}, {enabled:true,tasks:boards[a].tasks});
    // Read B explicitly after its hint to prove it really changed. The reader
    // remains on A; this tagged test request is not a renderer auto-refresh.
    const request_id='confirm-inactive-team-b';
    await command({action:'read_team_board',thread_id:b,incarnation:hintB.incarnation,request_id});
    await expect.poll(()=>responses().find(e=>e.id===request_id),poll).toMatchObject({
      kind:'team_board',thread:b,data:{board:{revision:hintB.revision,tasks:[
        boards[b].tasks[0],expect.objectContaining({subject:'Other root live task'}),
      ]}},
    });
    assert.ok(hintB.revision>boards[b].revision);
    phase='refresh active root A after its own task mutation';
    await live({action:'prompt',thread_id:a,text:'Active root live task'}, {
      enabled:true,tasks:[boards[a].tasks[0],expect.objectContaining({subject:'Active root live task'})],
    });
    await expect.poll(()=>receipts.filter(e=>e.kind==='turn_finished').length,poll).toBe(2);
    phase='refresh only the selected description after its own task revision changes';
    await disclose(a,boards[a].tasks[0]);
    const detailReads=receipts.filter(e=>e.kind==='team_task_detail').length;
    const revised={...boards[a].tasks[0],revision:2};
    await live({action:'prompt',thread_id:a,text:editPrompt}, {
      enabled:true,tasks:[revised,expect.objectContaining({subject:'Active root live task'})],
    });
    await expect.poll(async()=>taskDetail(await snapshot()),poll).toEqual({
      id:revised.id,revision:revised.revision,description:editedDescription,
    });
    await expect.poll(()=>receipts.filter(e=>e.kind==='turn_finished').length,poll).toBe(3);
    assert.equal(receipts.filter(e=>e.kind==='team_task_detail').length,detailReads+1);
    assert.deepEqual(responses().slice(before).filter(e=>e.id!==request_id).map(e=>e.thread),[a,a],'inactive hints must not issue board reads');
    assert.equal(modelRequests,originalRequests+6,'only the three explicit live fixture turns can run inference');
    await page.screenshot({path:join(out,'team-live.png')});

    const rows=async()=>(await snapshot()).teamBoard?.rows;
    const nextTurn=async (text, expected)=>{
      const finished=receipts.filter(e=>e.thread===a && e.kind==='turn_finished').length;
      await live({action:'prompt',thread_id:a,text},expected);
      await expect.poll(()=>receipts.filter(e=>e.thread===a && e.kind==='turn_finished').length,poll).toBe(finished+1);
    };
    phase='six tasks display in full; seven tasks fold without losing counts';
    for(const [i,text] of additionalTasks.entries()){
      const total=3+i;
      await nextTurn(text,{tasks: Array.from({length:total},(_,index)=>expect.objectContaining({id:String(index+1)}))});
      if(total===6) await expect.poll(rows,poll).toEqual({
        ids:['1','2','3','4','5','6'],completed:0,running:0,pending:6,hiddenWhenFolded:0,showAll:false,
      });
    }
    await expect.poll(rows,poll).toEqual({
      ids:['1','2','3','4','5'],completed:0,running:0,pending:7,hiddenWhenFolded:2,showAll:false,
    });
    await click(state=>state.teamFoldBounds);
    await expect.poll(rows,poll).toMatchObject({ids:['1','2','3','4','5','6','7'],showAll:true});
    await page.screenshot({path:join(out,'team-unfolded.png')});

    phase='keep the fold choice within the selected session';
    await click(state=>state.teamButtonBounds);
    await expect.poll(async()=>(await snapshot()).teamBoard?.open,poll).toBe(false);
    await click(state=>state.teamButtonBounds);
    await expect.poll(rows,poll).toMatchObject({showAll:true});
    await click(state=>state.sessionRowBounds?.[b]);
    await expect.poll(async()=>(await snapshot()).activeContent,poll).toEqual({kind:'conversation',value:b});
    await click(state=>state.teamButtonBounds);
    await expect.poll(rows,poll).toMatchObject({ids:['1','2'],showAll:false});
    await click(state=>state.sessionRowBounds?.[a]);
    await expect.poll(async()=>(await snapshot()).activeContent,poll).toEqual({kind:'conversation',value:a});
    await click(state=>state.teamButtonBounds);
    await expect.poll(rows,poll).toMatchObject({ids:['1','2','3','4','5','6','7'],showAll:true});

    phase='keep the expanded task identity when completion moves it to the end';
    await click(state=>state.teamTaskBounds);
    await expect.poll(async()=>taskDetail(await snapshot()),poll).toEqual({id:'1',revision:2,description:editedDescription});
    await nextTurn('Claim the first Team display task',{enabled:true});
    await expect.poll(rows,poll).toMatchObject({running:1,pending:6});
    await nextTurn('Complete the first Team display task',{enabled:true});
    await expect.poll(rows,poll).toMatchObject({
      ids:['2','3','4','5','6','7','1'],completed:1,running:0,pending:6,
    });
    await expect.poll(async()=>taskDetail(await snapshot()),poll).toEqual({id:'1',revision:4,description:editedDescription});
    await click(state=>state.teamFoldBounds);
    await expect.poll(rows,poll).toMatchObject({ids:['2','3','4','5','6'],showAll:false});
    await page.screenshot({path:join(out,'team-folded.png')});
    assert.equal(modelRequests,originalRequests+20,'only the ten explicit fixture turns can run inference');
    assert.deepEqual(rendererErrors,[]);
    console.log('Electron Team board: real clicks on two saved roots, live mode and task updates, no extra inference');

    phase='type and submit saved Goal status in the actual composer';
    await click(state=>state.teamButtonBounds);
    await expect.poll(async()=>(await snapshot()).teamBoard?.open,poll).toBe(false);
    const typeAndSend=async text=>{
      await click(state=>state.composerBounds?.input);
      await expect.poll(async()=>(await snapshot()).composerFocused,poll).toBe(true);
      await page.keyboard.type(text);
      await expect.poll(async()=>(await snapshot()).composer,poll).toBe(text);
      await page.keyboard.press('Enter');
    };
    const finished=()=>receipts.filter(event=>event.thread===a && event.kind==='turn_finished').length;
    const messages=async()=>active(await snapshot()).messages.map(message=>message.text);
    const priorStatusCount=(await messages()).filter(text=>text===savedGoalStatus).length;
    const beforeStatus=finished();
    const beforeGoalRequests=modelRequests;
    await typeAndSend('/goal status');
    await expect.poll(finished,poll).toBe(beforeStatus+1);
    await expect.poll(async()=>(await messages()).filter(text=>text===savedGoalStatus).length,poll).toBe(priorStatusCount+1);
    assert.deepEqual((await messages()).slice(-2),['/goal status',savedGoalStatus]);
    assert.equal(modelRequests,beforeGoalRequests,'checking a saved Goal must not call the model');
    await page.screenshot({path:join(out,'goal-saved-status.png')});

    phase='send the next ordinary chat without leaking local Goal command or status';
    await typeAndSend(goalProbe);
    await expect.poll(finished,poll).toBe(beforeStatus+2);
    await expect.poll(async()=>(await messages()).at(-1),poll).toBe(goalProbeReply);
    assert.equal(modelRequests,beforeGoalRequests+1);
    assert.deepEqual(modelErrors,[]);
    console.log('Electron saved Goal: real composer input, exact persisted status, no inference or model-history leakage');

  } catch(error) {
    const state=await snapshot?.().catch(()=>null);
    await Promise.allSettled([
      writeFile(join(out,'failure.json'),JSON.stringify({phase,activeContent:state?.activeContent,
        chatState:state?.chats[state.activeChat]?.state,teamBoard:state?.teamBoard,
        teamButtonBounds:state?.teamButtonBounds,modelRequests,modelErrors,receipts,rendererErrors,error:error.message},null,2)),
      page?.screenshot({path:join(out,'failure.png'),timeout:5_000}),
    ]);
    throw error;
  } finally {
    await app.close();
  }
}

try{
  await waitFor('Host ready',e=>e.kind==='ready');
  for(const thread of ['team-a','team-b'])send({action:'new_session',thread_id:thread,agent_id:'team-fixture'});
  const readyA=(await waitKind('team-a','session_ready')).data;
  const readyB=(await waitKind('team-b','session_ready')).data;
  const a=readyA.peroTeamBoard.incarnation;
  const b=readyB.peroTeamBoard.incarnation;
  assert.notEqual(a,b);
  assert.deepEqual(await read('team-a',a),{revision:0,enabled:false,tasks:[]});
  assert.equal(await read('team-b',a,'team_board_error'),'stale');
  assert.equal(modelRequests,0,'reads of a board cannot cause model inference');
  for(const [thread,incarnation] of [['team-a',a],['team-b',b]]){
    const configStart=events.length;
    await configure(thread,'on');
    const modeHint=await waitKind(thread,'team_board_changed',configStart);
    const empty=await read(thread,incarnation);
    assert.deepEqual(empty.tasks,[]);
    assertHint(modeHint,incarnation,empty.revision);
    const after=events.length;
    send({action:'prompt',thread_id:thread,text:`Task from ${thread}`});
    const taskHint=await waitKind(thread,'team_board_changed',after);
    await waitKind(thread,'turn_finished',after);
    const firstUse=await waitKind(thread,'configuration_changed',after);
    assert.equal(firstUse.data.options.find(option=>option.id==='team').confirm_team_disable,true);
    assert.ok(ajv.getSchema(`${schema.$id}#/$defs/ConfigurationChangedEvent`)(firstUse));
    const current=await read(thread,incarnation);
    assert.ok(current.revision>empty.revision);
    assertHint(taskHint,incarnation,current.revision);
  }
  const first=await read('team-a',a);
  const second=await read('team-b',b);
  assert.equal(first.tasks[0].id,second.tasks[0].id,'equal task ids are scoped to separate roots');
  assert.equal(first.tasks[0].subject,'Task from team-a');
  assert.equal(second.tasks[0].subject,'Task from team-b');
  assert.ok(!('description' in first.tasks[0]));
  assert.equal(readyA.peroTeamBoard.details,true);
  const firstRef={id:first.tasks[0].id,revision:first.tasks[0].revision};
  const secondRef={id:second.tasks[0].id,revision:second.tasks[0].revision};
  assert.deepEqual(await read('team-a',a,'team_task_detail',firstRef),
    {...firstRef,description:descriptionFor(first.tasks[0].subject)});
  assert.deepEqual(await read('team-b',b,'team_task_detail',secondRef),
    {...secondRef,description:descriptionFor(second.tasks[0].subject)});
  assert.equal(await read('team-a',b,'team_board_error',firstRef),'stale');
  await configure('team-a','off');
  assert.deepEqual((await read('team-a',a)).tasks,[]);
  assert.equal(await read('team-a',a,'team_board_error',firstRef),'unavailable');
  await configure('team-a','on');
  assert.deepEqual((await read('team-a',a)).tasks,first.tasks);
  const closed=events.length;
  send({action:'close',thread_id:'team-a'});
  await waitKind('team-a','session_closed',closed);
  assert.equal(await read('team-a',a,'team_board_error'),'unavailable');
  assert.deepEqual(await read('team-b',b),second);
  const resumed=events.length;
  send({action:'reconnect_session',thread_id:'team-a'});
  const rebound=(await waitKind('team-a','session_ready',resumed)).data.peroTeamBoard.incarnation;
  assert.notEqual(a,rebound);
  assert.equal(await read('team-a',a,'team_board_error'),'stale');
  const recovered=await read('team-a',rebound);
  assert.deepEqual(recovered.tasks,first.tasks);
  assert.equal(modelRequests,4,'only the two seeded turns can run inference');
  if(withElectron){
    const seedStart=events.length;
    send({action:'prompt',thread_id:'team-a',text:`/goal start 1 ${goalObjective}`});
    const seeded=await waitFor('seeded Goal status',event=>event.thread_id==='team-a' &&
      event.kind==='session_update' && event.data?.content?.text?.startsWith('Goal: '+goalObjective),seedStart);
    await waitKind('team-a','turn_finished',seedStart);
    const savedGoalStatus=seeded.data.content.text;
    assert.match(savedGoalStatus,/^Goal: Verify the saved Desktop Goal\nRounds: 1\/1 \(round-limit\)\nRef: [a-zA-Z0-9_-]+@1$/);
    assert.equal(modelRequests,5,'seeding a one-round Goal adds exactly one provider request');
    for(const thread of ['team-a','team-b']){
      const after=events.length;
      send({action:'close',thread_id:thread});
      await waitKind(thread,'session_closed',after);
    }
    await stopPeer();
    await checkElectron({'team-a':recovered,'team-b':second},
      {'team-a':readyA.sessionId,'team-b':readyB.sessionId},savedGoalStatus);
  }
  assert.deepEqual(modelErrors,[]);
  assert.equal(created.size,0);
  console.log('Host Team board: overlap-safe roots, off/on persistence, close and exact reconnect passed');
} finally {
  try { await stopPeer(); } finally {
    await closeLoopback(server);
    await rm(root,{recursive:true,force:true});
  }
}
