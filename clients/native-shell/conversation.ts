import type { ConversationInput, ConversationMessage, ConversationSummary, RunConversation, RunEvent } from '../../protocol/generated/remote.ts';

export type { ConversationInput, ConversationMessage, ConversationSummary, RunConversation };

export function conversationList(value: unknown): ConversationSummary[] {
  const page = value as { runs?: ConversationSummary[] } | null;
  if (!Array.isArray(page?.runs) || page.runs.some(run => !run || typeof run.run_id !== 'string' ||
      !run.run_id || typeof run.task_id !== 'string' || !run.task_id || typeof run.title !== 'string' ||
      !['queued','running','cancel_requested','succeeded','failed','cancelled','reconcile'].includes(run.status))) {
    throw new Error('Invalid project conversations.');
  }
  return page.runs;
}

export function conversationMessage(value: unknown): ConversationMessage {
  const m = value as Partial<ConversationMessage> | null;
  if (!m || typeof m.request_id !== 'string' || !m.request_id || !Number.isSafeInteger(m.turn) || (m.turn ?? 0) < 1 ||
      (m.kind !== 'reply' && m.kind !== 'finish') || typeof m.text !== 'string' ||
      (m.delivery !== 'accepted' && m.delivery !== 'unknown' && m.delivery !== 'delivered')) {
    throw new Error('Invalid conversation receipt.');
  }
  return m as ConversationMessage;
}

export function conversationView(value: unknown): RunConversation {
  const view = value as Partial<RunConversation> | null;
  if (!view || typeof view.session_id !== 'string' || !Number.isSafeInteger(view.turn) || (view.turn ?? -1) < 0 ||
      typeof view.can_reply !== 'boolean' || !Array.isArray(view.messages)) throw new Error('Invalid conversation response.');
  return { ...view, messages: view.messages.map(conversationMessage) } as RunConversation;
}

// Only displayed assistant text is part of the conversation. Run events keep their
// original sequence, which also lets the reader detect a truncated transcript.
export function assistantTurns(events: readonly RunEvent[]): { seq: number; text: string; request: string }[] {
  const turns: { seq: number; text: string; request: string }[] = [];
  let request = '';
  let current: { seq: number; text: string; request: string } | undefined;
  for (const event of events) {
    if (event.kind === 'conversation_input') {
      const data = event.data as { request_id?: unknown } | undefined;
      if (typeof data?.request_id === 'string') request = data.request_id;
    }
    if (event.kind === 'turn_started' || event.kind === 'turn_finished') current = undefined;
    if (event.kind !== 'session_update') continue;
    const update = event.data as { sessionUpdate?: string; content?: { type?: string; text?: string } } | undefined;
    if (update?.sessionUpdate !== 'agent_message_chunk' || update.content?.type !== 'text' || typeof update.content.text !== 'string') continue;
    if (!current) { current = { seq: event.seq, text: '', request }; turns.push(current); }
    current.text += update.content.text;
  }
  return turns;
}

export function matchesReceipt(input: ConversationInput, receipt: ConversationMessage) {
  return input.request_id === receipt.request_id && input.kind === receipt.kind && input.turn === receipt.turn && input.text === receipt.text;
}
