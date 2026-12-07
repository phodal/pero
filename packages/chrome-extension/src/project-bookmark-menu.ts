import { webOrigin } from './protocol.ts';

export type ProjectDestination = { id: string; title: string; target?: { origin: string; accountId: string } };
export type QuickSource = {
  key: string;
  url: string;
  title: string;
  content: string;
  scope: 'bookmark' | 'selection';
  truncated: boolean;
  capturedAt: number;
};

const defaultKey = 'defaultProjectDestination';
export const quickMenu = 'save-to-pero';
export const quickDraftKey = (tabId: number) => `quickSource:${tabId}`;

export function projectDestinationKey(project: Pick<ProjectDestination, 'id' | 'target'>) {
  return JSON.stringify([project.id, project.target?.origin, project.target?.accountId]);
}

export async function defaultProject(projects: ProjectDestination[]) {
  const key = (await chrome.storage.local.get(defaultKey))[defaultKey];
  if (typeof key === 'string') return projects.find(project => projectDestinationKey(project) === key);
  const locals = projects.filter(project => !project.target);
  return locals.length === 1 ? locals[0] : undefined;
}

export async function setDefaultProject(project: ProjectDestination) {
  await chrome.storage.local.set({ [defaultKey]: projectDestinationKey(project) });
}

export async function registerQuickMenu() {
  await chrome.contextMenus.removeAll();
  chrome.contextMenus.create({ id: quickMenu, title: '收藏到 Pero', contexts: ['page', 'link', 'selection'],
    documentUrlPatterns: ['http://*/*', 'https://*/*'] });
}

export function quickSource(tab: chrome.tabs.Tab, info?: chrome.contextMenus.OnClickData): QuickSource {
  const url = info?.selectionText?.trim() ? info.frameUrl ?? info.pageUrl ?? tab.url
    : info?.linkUrl ?? info?.pageUrl ?? tab.url;
  if (tab.incognito || !url || !webOrigin(url) || url.length > 4096) throw new Error('Choose an HTTP(S) page or link.');
  const address = new URL(url);
  if (address.username || address.password) throw new Error('Choose a URL without credentials.');
  const pageTitle = (!info?.linkUrl || info.selectionText) && tab.title?.replace(/[\p{Cc}]/gu, ' ').trim();
  const candidate = pageTitle || address.hostname + (address.pathname === '/' ? '' : address.pathname);
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const title = decoder.decode(encoder.encode(candidate).slice(0, 160)).replace(/\uFFFD$/u, '');
  const selection = info?.selectionText?.trim().replace(/[\p{Cc}]/gu, char => '\n\r\t'.includes(char) ? char : ' ').trim() ?? '';
  const bytes = encoder.encode(selection);
  // Leave room for the source URL, title and capture metadata within the 16 KiB source limit.
  const budget = 16_384 - encoder.encode(url + title).length - 128;
  const truncated = bytes.length > budget;
  return {
    key: crypto.randomUUID(), url, title, scope: selection ? 'selection' : 'bookmark', capturedAt: Date.now(),
    content: truncated ? decoder.decode(bytes.slice(0, budget)).replace(/\uFFFD$/u, '') : selection,
    truncated,
  };
}

export async function quickFeedback(tabId: number, message: string, saved: boolean) {
  await Promise.allSettled([
    chrome.action.setTitle({ tabId, title: message }),
    chrome.action.setBadgeText({ tabId, text: saved ? '✓' : '!' }),
    chrome.action.setBadgeBackgroundColor({ tabId, color: saved ? '#35704B' : '#8A5D17' }),
  ]);
}
