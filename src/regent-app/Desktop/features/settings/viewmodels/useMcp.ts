'use client';
import { useCallback, useEffect, useRef, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { syncMcp } from '../data/mcp';
import { parseServer, serverPreview, type McpCatalog, type McpChange, type McpDraft } from '../domain/mcp';

interface Prompt {
  readonly title: string;
  readonly description: string;
  readonly confirmLabel: string;
  readonly safe: boolean;
}

export function mcpPrompt(change: McpChange, catalog: McpCatalog): Prompt | undefined {
  const s = t().settings.mcp;
  const c = s.confirm;
  const name = change.params.name;
  const prompt = (label: string, title: string, ...lines: string[]): Prompt => ({
    title: title.replace('{name}', name), confirmLabel: label, description: lines.filter(Boolean).join('\n\n'),
    safe: !['remove', 'disconnect', 'set'].includes(change.method),
  });
  const access = (tools: readonly string[]) => tools.length ? c.only.replace('{tools}', tools.join(', ')) : c.all;

  if (change.method === 'add') {
    const params = change.params;
    const transport = 'url' in params ? 'http' : 'stdio';
    const target = serverPreview({ ...params, transport });
    if (!target || catalog.servers.some(server => server.name === name)) return;
    return prompt(s.add, c.add, c.addHint, target, access(params.allow_tools));
  }
  const server = catalog.servers.find(item => item.name === name);
  if (!server) return;
  switch (change.method) {
    case 'edit': {
      if (!catalog.editable || change.params.revision !== server.revision) return;
      const p = change.params;
      const target = serverPreview({ ...p, transport: 'url' in p ? 'http' : 'stdio' });
      if (!target) return;
      return prompt(s.save, s.edit + ' · ' + name, s.editHint, p.new_name, target, access(p.allow_tools));
    }
    case 'credential': {
      const target = serverPreview(server);
      if (catalog.vault !== true || change.params.revision !== server.revision || !target || server.enabled) return;
      if (server.transport === 'stdio' && server.name !== 'trello') return;
      return prompt(s.saveToken, s.saveToken + ' · ' + name, target, server.transport === 'stdio' ? s.passKeys : s.passToken);
    }
    case 'authorize': {
      const target = serverPreview(server);
      if (catalog.oauth !== true || change.params.revision !== server.revision || !target?.startsWith('https://')) return;
      return prompt(s.signIn, s.signIn + ' · ' + name, target, s.authHint);
    }
    case 'connect': {
      if (change.params.revision !== server.revision) return;
      const target = serverPreview(server);
      if (!target) return;
      return prompt(server.status === 'reconnect_required' ? s.reconnect : s.connect, c.connect,
        server.transport === 'stdio' ? c.run : c.request, target,
        access(server.allow_tools), server.allow_chat ? c.chatRisk : '');
    }
    case 'disconnect': return prompt(s.disconnect, c.disconnect, c.disconnectHint);
    case 'remove': return prompt(s.remove, c.remove, c.removeHint);
    case 'set':
      if ('allow_tools' in change.params) {
        return prompt(s.changeTools, c.tools, access(change.params.allow_tools), server.allow_chat ? c.chatRisk : '');
      }
      if ('without_asking' in change.params) {
        return change.params.without_asking
          ? prompt(s.trust, c.trustOn, c.trustRisk, access(server.allow_tools))
          : prompt(s.save, c.trustOff, c.trustAsk);
      }
      return change.params.allow_chat
        ? prompt(s.enableChat, c.chatOn, c.chatRisk, access(server.allow_tools))
        : prompt(s.disableChat, c.chatOff, c.revoke);
  }
}

export interface McpState {
  readonly catalog?: McpCatalog;
  readonly busy: boolean;
  readonly error?: string;
  /** Just added or connected: its row comes into view with the tools to choose from. */
  readonly added?: string;
  readonly cancelLogin?: () => void;
  readonly draft?: McpDraft;
  readonly draftError?: string;
  readonly edit: (draft?: McpDraft) => void;
  readonly addCustom: () => void;
  readonly refresh: () => void;
  readonly request: (change: McpChange) => void;
  readonly pending?: Prompt;
  readonly confirm: () => void;
  readonly cancel: () => void;
}

export function useMcp(): McpState {
  const s = t().settings.mcp;
  const [catalog, setCatalog] = useState<McpCatalog>();
  const [added, setAdded] = useState<string>();
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState<string>();
  const [draft, setDraft] = useState<McpDraft>();
  const [draftError, setDraftError] = useState<string>();
  const [pending, setPending] = useState<{ change: McpChange; prompt: Prompt }>();
  const login = useRef<AbortController | undefined>(undefined);
  useEffect(() => () => { login.current?.abort(); }, []);
  const inFlight = useRef(false);

  const submit = useCallback(async (change?: McpChange) => {
    if (inFlight.current) return;
    inFlight.current = true;
    setBusy(true);
    setError(undefined);
    try {
      if (change?.method === 'authorize') login.current = new AbortController();
      const result = await syncMcp(change, undefined, login.current?.signal);
      if (result.ok) {
        setCatalog(result.value);
        setAdded(change?.method === 'add' || change?.method === 'connect' ? change.params.name : change?.method === 'edit' ? change.params.new_name : undefined);
        if (change?.method === 'add' || change?.method === 'edit') setDraft(undefined);
      } else {
        // A lost acknowledgement or failed follow-up read can hide a successful edit.
        if (result.error.kind !== 'rejected') setCatalog(undefined);
        if (result.error.kind === 'invalid-list') setError(s.invalidCatalog);
        else if (result.error.kind === 'unconfirmed') setError(s.unconfirmed);
        else setError(result.error.message);
      }
    } finally {
      login.current = undefined;
      inFlight.current = false;
      setBusy(false);
    }
  }, [s]);

  useEffect(() => { void submit(); }, [submit]);

  function request(change: McpChange) {
    if (!catalog || busy || pending) return;
    const prompt = mcpPrompt(change, catalog);
    if (prompt) {
      if (catalog.editable && (change.method === 'remove' || change.method === 'disconnect' || change.method === 'set')) {
        const revision = catalog.servers.find(server => server.name === change.params.name)?.revision;
        if (!revision) return setError(s.unconfirmed);
        change.params.revision = revision;
      }
      setPending({ change, prompt });
    }
    else setError(s.unconfirmed);
  }

  function addCustom() {
    if (!draft || !catalog) return;
    const parsed = parseServer(draft);
    if (!parsed.ok) return setDraftError(s.invalid[parsed.error]);
    if (catalog.servers.some(server => server.name === parsed.value.name && server.name !== draft.original?.name)) {
      return setDraftError(s.duplicate);
    }
    if (draft.original) {
      const { name, allow_chat: _, ...target } = parsed.value;
      return request({ method: 'edit', params: { ...target, ...draft.original, new_name: name } });
    }
    request({ method: 'add', params: parsed.value });
  }

  return {
    cancelLogin: login.current ? () => login.current?.abort() : undefined,
    added, catalog, busy, error, draft, draftError, request, addCustom, pending: pending?.prompt,
    edit: next => { setDraft(next); setDraftError(undefined); },
    refresh: () => { if (!pending) void submit(); },
    cancel: () => setPending(undefined),
    confirm: () => {
      if (!pending) return;
      setPending(undefined);
      void submit(pending.change);
    },
  };
}
