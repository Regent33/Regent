'use client';
// Settings → Voice → Call voice: Kokoro on this computer, or a hosted voice
// on the owner's own keys. The deacon fetches voice lists, so a key never
// reaches this page; the choice lands in .env and the call speaks with it
// from its next sentence.
import { useEffect, useState } from 'react';
import { deaconRequest } from '@/shared/infrastructure/rpc/client';
import { askVoice } from '@/shared/state/callFace';
import { type CallChoiceStatus, type CallProvider, useCallChoice } from './callChoice';

export { keyInUse, keyRows, nextKeyVar, testLine } from './callChoice';
export type CallVoiceProvider = CallProvider;

export interface CallVoiceStatus extends CallChoiceStatus {
  readonly voice: string;
}

export interface VoiceOption {
  readonly id: string;
  readonly name: string;
  readonly detail: string;
}

/** A voice in the list: its name, and what it is like for the line under it.
 * ElevenLabs writes both into the name: "Roger - Laid-Back, Casual". */
export function voiceChoice(v: VoiceOption): { value: string; label: string; detail?: string } {
  const [label = v.id, ...like] = (v.name || v.id).split(/ [-–—] /);
  const detail = [...like, v.detail].filter((part) => part !== '').join(' · ');
  return { value: v.id, label, ...(detail !== '' && { detail }) };
}

const RPC = { get: 'voice.call_voice', set: 'voice.call_voice_set', test: 'voice.call_voice_test' };

export function useCallVoice() {
  const choice = useCallChoice<CallVoiceStatus>(RPC);
  const [voices, setVoices] = useState<readonly VoiceOption[]>();
  const { provider, hosted, setError, status } = choice;

  // Every change loads the choice again: Butler's face goes with the voice.
  useEffect(() => {
    if (status !== undefined) void askVoice();
  }, [status]);

  // The chosen hosted provider's voices, once it has a key, and again after
  // its keys change (a replaced key can see other voices).
  const ready = hosted && provider?.has_key === true;
  const id = provider?.id;
  const keySignature = (provider?.keys ?? []).map((k) => `${k.slot}${k.masked ?? ''}`).join();
  useEffect(() => {
    if (!ready || id === undefined) return setVoices(undefined);
    let live = true;
    setVoices(undefined);
    void deaconRequest<{ voices: VoiceOption[] }>('voice.voices', { provider: id }).then((r) => {
      if (!live) return;
      if (r.ok) setVoices(r.value.voices);
      else setError(r.error.message);
    });
    return () => {
      live = false;
    };
  }, [ready, id, keySignature, setError]);

  return { ...choice, voices, setVoice: (voice: string) => choice.set({ voice }) };
}

export type CallVoiceModel = ReturnType<typeof useCallVoice>;
