'use client';
// One persona row editor — persona.get/persona.set {key, content}
// (admin_ops.rs::persona_get/persona_set). Default key is 'soul'; the About
// facets pass 'about.<facet>' (the same keys persona_block renders into the
// prompt). `dirty` compares the live value against the last confirmed save.
import { useCallback, useEffect, useState } from 'react';
import { deaconRead, deaconRequest, deaconRequestRetry, isTauri } from '@/shared/infrastructure/rpc/client';

export interface PersonaState {
  readonly content: string;
  readonly dirty: boolean;
  readonly loading: boolean;
  readonly saving: boolean;
  readonly error?: string;
  readonly setContent: (content: string) => void;
  readonly save: () => void;
}

/** What was typed and not saved, for as long as the App runs: opening another
 *  page threw it away without a word. */
const drafts = new Map<string, string>();

export function usePersona(profile: string, personaKey = 'soul'): PersonaState {
  // Fixed while the page is open: a new name for the same profile keeps the text.
  const [draft] = useState(() => `${profile} ${personaKey}`);
  const [content, setContentState] = useState('');
  const [savedContent, setSavedContent] = useState('');
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string>();

  useEffect(() => {
    if (!isTauri()) {
      setLoading(false);
      return;
    }
    // Retrying load: on first app launch the deacon is still spawning when
    // this fires — a one-shot request left the page permanently empty.
    return deaconRead('persona.get', { key: personaKey }, (result) => {
      if (!result.ok) {
        setError(result.error.message);
        setLoading(false);
        return;
      }
      const value = result.value as Record<string, unknown>;
      const loaded = typeof value.content === 'string' ? value.content : '';
      setContentState(drafts.get(draft) ?? loaded);
      setSavedContent(loaded);
      setError(undefined);
      setLoading(false);
    }, deaconRequestRetry);
  }, [personaKey, draft]);

  const setContent = useCallback((text: string) => {
    drafts.set(draft, text);
    setContentState(text);
  }, [draft]);

  const save = useCallback(() => {
    setSaving(true);
    void deaconRequest('persona.set', { key: personaKey, content }).then((result) => {
      setSaving(false);
      if (!result.ok) {
        setError(result.error.message);
        return;
      }
      setSavedContent(content);
      if (drafts.get(draft) === content) drafts.delete(draft);
      setError(undefined);
    });
  }, [content, personaKey, draft]);

  return {
    content,
    dirty: content !== savedContent,
    loading,
    saving,
    error,
    setContent,
    save,
  };
}
