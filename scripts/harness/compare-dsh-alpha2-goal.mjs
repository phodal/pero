import assert from 'node:assert/strict';
import { mkdir, readFile, readdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { zstdDecompressSync } from 'node:zlib';

const objective = 'Verify an isolated two-round Goal fixture.';
const optIn = 'pero.goalBackground';

export function createGoalFixture(key) {
  let plan;
  return {
    prepare(stages) { plan = [...stages]; },
    drained() { assert.deepEqual(plan, [], 'Goal scenario left unconsumed expected requests'); },
    async handle(req, res) {
      assert.equal(req.method, 'POST');
      assert.equal(req.url, '/v1/messages');
      assert.equal(req.headers['x-api-key'], key);
      let raw = '';
      for await (const chunk of req) {
        raw += chunk;
        assert.ok(raw.length < 2 * 1024 * 1024);
      }
      const body = JSON.parse(raw);
      const stage = plan?.shift();
      assert.ok(stage, 'unexpected autonomous inference');
      const blocks = body.messages.flatMap(({content}) => typeof content === 'string' ? [{type:'text',text:content}] : content);
      if (stage.round) {
        const text = blocks.findLast(b => b.type === 'text')?.text;
        const round = /^(?:Goal round (\d+)\/2|<goal_round>[\s\S]*?\nRound: (\d+)\/2)/.exec(text);
        assert.equal(Number(round?.[1] ?? round?.[2]), stage.round);
      }
      if (stage.human) {
        assert.equal(blocks.findLast(b => b.type === 'text')?.text, stage.human);
        if (stage.restricted) assert.ok(!body.tools.some(t => t.name === 'create_goal' || t.name === 'update_goal'));
      }
      if (stage.check) {
        const block = blocks.findLast(b => b.type === 'tool_result' && b.tool_use_id === stage.check.id);
        assert.ok(block && !block.is_error, `missing successful ${stage.check.id} result`);
        stage.check.verify(JSON.parse(typeof block.content === 'string' ? block.content : block.content.find(b => b.type === 'text').text));
      }
      if (stage.providerError) {
        res.writeHead(400,{'content-type':'application/json'});
        res.end(JSON.stringify({type:'error',error:{type:'invalid_request_error',message:'Synthetic Goal round rejected'}}));
        return;
      }
      res.writeHead(200, {'content-type':'text/event-stream'});
      const send = v => res.write(`event: ${v.type}\ndata: ${JSON.stringify(v)}\n\n`);
      send({type:'message_start',message:{id:'goal-fixture',type:'message',role:'assistant',model:body.model,content:[],
        usage:{input_tokens:12,output_tokens:0}}});
      if (stage.hold) {
        res.once('close', stage.hold.closed);
        stage.hold.started();
        if (!stage.hold.release) return;
        await stage.hold.release;
      }
      if (stage.tool) {
        assert.ok(body.tools.some(t => t.name === stage.tool));
        send({type:'content_block_start',index:0,content_block:{type:'tool_use',id:stage.tool,name:stage.tool,input:{}}});
        send({type:'content_block_delta',index:0,delta:{type:'input_json_delta',partial_json:JSON.stringify(stage.args ?? {})}});
      } else {
        send({type:'content_block_start',index:0,content_block:{type:'text',text:''}});
        send({type:'content_block_delta',index:0,delta:{type:'text_delta',text:stage.round ? `Round ${stage.round} fixture` : 'Fixture acknowledgement'}});
      }
      send({type:'content_block_stop',index:0});
      send({type:'message_delta',delta:{stop_reason:stage.tool ? 'tool_use' : stage.limit ? 'max_tokens' : 'end_turn'},usage:{output_tokens:3}});
      send({type:'message_stop'});
      res.end();
    },
  };
}

async function readJournal(home, dsh, sessionId) {
  if (!dsh) {
    return (await readFile(join(home,'sessions',sessionId+'.jsonl'),'utf8')).trim().split('\n')
      .map(line => JSON.parse(line).event).filter(Boolean);
  }
  const file = (await readdir(join(home,'dsh','sessions'),{recursive:true})).find(path => path.includes(sessionId) && path.endsWith('.jsonl.zstd'));
  if (!file) return [];
  const content = zstdDecompressSync(await readFile(join(home,'dsh','sessions',file))).toString('utf8');
  return content.trim().split('\n').map(line => JSON.parse(line));
}

export async function compareDSHGoal({root, dshEntry, peroBinary, withAgent, fixture, requestCount}) {
  const results = [];
  for (const dsh of [true,false]) for (const scenario of ['cancel','max-tokens','provider-error','human-followup']) {
    const name = dsh ? 'dsh' : 'pero';
    const home = join(root,`${name}-${scenario}`), workspace = join(home,'workspace');
    const patch = join(home,'goal.yml');
    await mkdir(workspace,{recursive:true});
    if (dsh) await writeFile(patch,'- id: acp\n  config:\n    provider: deepseek-official\n    model: deepseek-flash\n');
    const engine = {name,command:dsh ? process.execPath : peroBinary,args:({endpoint}) => dsh
      ? [dshEntry,'--profile','acp','--patch',patch]
      : ['--endpoint',endpoint+'/v1/messages','--api-format','deepseek-messages','--model','deepseek-flash',
        '--workspace',workspace,'--session-dir',join(home,'sessions'),'--api-key-env','PERO_FIXTURE_API_KEY',
        '--enable-goal','--max-retries','0','--max-tokens','128','--approval','never']};
    const paths = {home,workspace}, params = {cwd:workspace,mcpServers:[]};
    const humanFollowup = scenario === 'human-followup';
    const cancellation = scenario === 'cancel' || humanFollowup;
    const firstRound = Promise.withResolvers(), releaseFirst = Promise.withResolvers();
    const human = 'OPERATOR-FOLLOWUP-218';
    const started = Promise.withResolvers(), closed = Promise.withResolvers();
    const round1 = {round:1,limit:scenario === 'max-tokens',providerError:scenario === 'provider-error',
      ...(humanFollowup && {hold:{started:firstRound.resolve,closed:()=>{},release:releaseFirst.promise}})};
    let goalID, sessionId, rounds;
    fixture.prepare([
      {tool:'create_goal',args:{objective,max_goal_rounds:2}},
      {check:{id:'create_goal',verify(value) {
        assert.equal(value.goal.roundsStarted,0);
        assert.equal(value.goal.phase,'active');
        goalID = value.goal.id;
      }},...(!dsh && round1)},
      ...(dsh ? [round1] : []),
      ...(humanFollowup ? [{human,restricted:!dsh}] : []),
      ...(cancellation ? [{round:2,hold:{started:started.resolve,closed:closed.resolve}}] : []),
    ]);
    await withAgent(engine,paths,async ({request,notify,bounded,capabilities}) => {
      if (!dsh) assert.equal(capabilities._meta[optIn],1);
      ({sessionId} = await request('session/new',params));
      const userText = 'Create the two-round Goal fixture.';
      const ack = await request('session/prompt',{sessionId,prompt:[{type:'text',text:dsh ? userText : '/goal delegate '+userText}],
        ...(!dsh && {_meta:{[optIn]:true}})});
      assert.equal(ack.stopReason,'end_turn','must return the initiating reply independently of Goal rounds');
      if (!dsh) assert.equal(ack._meta[optIn],true);
      if (humanFollowup) {
        await bounded(firstRound.promise,'first round reached model');
        const before = requestCount();
        const reply = request('session/prompt',{sessionId,prompt:[{type:'text',text:human}],...(!dsh&&{_meta:{[optIn]:true}})});
        // In DSH the pending item is journaled; Pero deliberately holds it
        // in the live ACP request until the held round reaches its boundary.
        if (dsh) {
          let observed = false;
          for (let i=0; i<100; i++) {
            let entries;
            try { entries = await readJournal(home,dsh,sessionId); } catch {}
            if (entries?.some(e => e.type === 'agent/inbox/spliced' && JSON.stringify(e).includes(human))) {
              observed = true;
              break;
            }
            await delay(40);
          }
          assert.ok(observed,'DSH did not queue the human turn before releasing round 1');
        } else {
          assert.equal(await Promise.race([reply.then(()=>true),delay(100,false)]),false);
        }
        assert.equal(requestCount(),before,'human inference must wait until the held round ends');
        releaseFirst.resolve();
        assert.equal((await reply).stopReason,'end_turn');
      }
      if (cancellation) {
        await bounded(started.promise,'round two reached model');
        notify('session/cancel',{sessionId});
        await bounded(closed.promise,'second model stream closed');
      }
      const finished = e => {
        if (!dsh) return e.type === 'pero/goal/stopped' && e.data.reason === (cancellation ? 'paused' : scenario);
        return cancellation ? e.type === 'goal/change' && e.data.operation === 'pause'
          : e.type === 'turn/end' && e.data.reason.kind === (scenario === 'provider-error' ? 'error' : 'max-tokens');
      };
      for (let i=0; i<100; i++) {
        let events;
        try { events = await readJournal(home,dsh,sessionId); }
        catch (error) { if (i===99) throw error; }
        if (events?.some(finished)) {
          assert.equal(events.filter(finished).length,1);
          rounds = events.flatMap(e => dsh
            ? e.type==='user/message' && e.data.source?.kind==='goal' && e.data.source.round>0 ? [e.data.source.round] : []
            : e.type==='pero/goal/admitted' ? [e.data.number] : []);
          break;
        }
        await delay(50);
      }
      assert.deepEqual(rounds,cancellation ? [1,2] : [1]);
      await request('session/close',{sessionId});
    });
    fixture.drained();
    await withAgent(engine,paths,async ({request}) => {
      const before = requestCount();
      await request('session/resume',{...params,sessionId});
      assert.equal(requestCount(),before,'opening the journal must not rearm the Goal');
      fixture.prepare([{tool:'get_goal'},{check:{id:'get_goal',verify({goal,activation}) {
        assert.deepEqual([goal.id,goal.revision,goal.roundsStarted,goal.phase,activation],
          [goalID,cancellation ? 2 : 1,rounds.length,cancellation ? 'paused' : 'active','disarmed']);
      }}}]);
      const get = await request('session/prompt',{sessionId,prompt:[{type:'text',text:'Read the Goal checkpoint only.'}]});
      assert.equal(get.stopReason,'end_turn');
      assert.equal(requestCount()-before,2,'only the explicitly requested checkpoint read may call the model');
      await request('session/close',{sessionId});
    });
    fixture.drained();
    results.push({engine:name,scenario,acknowledged:true,rounds,revision:cancellation ? 2 : 1,
      restoredPhase:cancellation ? 'paused' : 'active',...(humanFollowup && {humanBeforeNextRound:true}),activation:'disarmed',autoRequestsOnResume:0});
  }
  return {scope:'Goal over actual ACP processes and synthetic Messages',results};
}
