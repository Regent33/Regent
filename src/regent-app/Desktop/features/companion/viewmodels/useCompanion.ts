'use client';
import { holdEverywhereMic } from '@/shared/infrastructure/voice/micHandoff';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useEffect, useRef, useState } from 'react';
import { type CompanionCall, openCompanionCall, openFor } from '@/features/companion/data/companionCall';
import { endEngineSession, openEngine } from '@/features/companion/data/look';
import { holdMic, microphoneWarning, startRecording } from '@/features/companion/data/record';
import { companionNote, heldLongEnough } from '@/features/companion/domain/note';
import { oneShot } from '@/features/companion/domain/oneShot';
import { consentGate } from '@/features/companion/viewmodels/consentGate';
import { type CompanionActions, type CompanionState, IDLE, companionSinks, jobsUnderPill, replyToCard, replyToJob } from '@/features/companion/viewmodels/companionSinks';
import { t } from '@/shared/i18n/t';
import { screenLook } from '@/features/companion/viewmodels/screenLook';
import { wakeWatch } from '@/features/companion/viewmodels/wakeWatch';
import { holdWindow, releaseWindow } from '@/features/pointer/data/overlayWindow';
import type { QuestionnaireAnswer } from '@/shared/kernel/questionnaire';

export type { CompanionPhase, CompanionState } from '@/features/companion/viewmodels/companionSinks';
type Cue = { cue: 'ready' | 'unready' | 'listen' | 'send' | 'cancel' | 'dismiss' | 'type' | 'wake'; x: number; y: number };

const LINGER_MS = 2500;
const VOICE_AUDIBLE = 0.005;
const giveKeyboardBack = () => void invoke('companion_typed').catch(() => undefined);
const screen = () => ({ width: window.innerWidth, height: window.innerHeight });

export function useCompanion(): CompanionState & CompanionActions {
  const [state, setState] = useState<CompanionState>(IDLE);
  const dismiss = useRef<() => void>(() => undefined);
  const typeRef = useRef<() => void>(() => undefined);
  const submitRef = useRef<(text: string) => void>(() => undefined);
  const answerRef = useRef<(allowed: boolean) => void>(() => undefined);
  const replyRef = useRef<(answer: QuestionnaireAnswer) => void>(() => undefined);
  useEffect(() => {
    const patch = (p: Partial<CompanionState>) => setState((s) => ({ ...s, ...p }));
    const mic = holdMic(() => startRecording(() => note(true)));
    let releaseMic: (() => void) | undefined;
    let call: Promise<CompanionCall | null> | null = null;
    let current: CompanionCall | null = null;
    let session = new AbortController();
    let meter = 0;
    let linger = 0;
    let waking = false; // after "Hey Regent", until they have asked
    let active = false;
    let question = 0;
    let typing = false;
    const [asked, fresh] = [oneShot(), oneShot()];
    let at = IDLE.at;
    const note = (ahead = false) => companionNote(at, screen(), ahead ? fresh.peek() : fresh.take());
    const consent = consentGate();
    let card = false;
    const look = screenLook(fresh.set, (error) => patch({ error }));
    const wake = wakeWatch();
    let textOnly = false;
    const openCall = (mine = session, typed = false) =>
      (call ??= openEngine().then(async (ok) => {
        if (mine.signal.aborted) return null;
        if (!ok) throw new Error(t().butler.companion.noEngine);
        const sinks = companionSinks(mine, setState, asked.take, (up) => {
          card = up;
        });
        const opened = await openFor(mine.signal, () =>
          openCompanionCall(sinks, {
            note,
            onSpeech: () => patch({ phase: 'listening', error: null }),
          }, typed).then((made) => {
            if (waking) made.loop.setMuted(true);
            return made;
          }),
          look.ready(),
        );
        if (opened) { current = opened; textOnly = typed; }
        return opened;
      }));
    const unwatch = jobsUnderPill(setState, () => active && !session.signal.aborted,
      (text) => !typing && !waking && !card && !mic.on() && (current?.loop.tell(text) ?? false));
    const finish = (delay = 0) => {
      typing = false;
      session.abort();
      releaseMic?.();
      releaseMic = undefined;
      window.clearInterval(meter);
      wake.drop();
      current?.close();
      current = null;
      call = null;
      endEngineSession();
      look.stop();
      card = false;
      linger = window.setTimeout(() => {
        active = false;
        setState(IDLE);
        releaseWindow('companion');
        wake.inCall(false);
      }, delay);
    };
    const fail = (error: string) => {
      patch({ phase: 'idle', error });
      finish(LINGER_MS);
    };
    const takeOver = () => {
      current?.loop.stop();
      current?.loop.setMuted(true);
    };
    const resume = () => {
      if (!current) return finish();
      current.loop.setMuted(false);
      patch({ phase: 'following' });
    };
    const open = (x: number, y: number) => {
      window.clearTimeout(linger);
      if (active && !session.signal.aborted) return false;
      session = new AbortController();
      holdWindow('companion');
      active = true;
      wake.inCall(true);
      at = { x, y };
      return true;
    };
    const begin = (x: number, y: number, phase: 'listening' | 'typing', keys = false, woke = false) => {
      typing = phase === 'typing';
      releaseMic ??= holdEverywhereMic();
      question += 1;
      if (!woke) wake.drop();
      waking = woke;
      if (!keys) mic.stop();
      takeOver();
      if (open(x, y)) {
        setState({ ...IDLE, phase, at });
        meter = window.setInterval(() => {
          const voice = current?.voiceLevel() ?? 0;
          patch({ level: mic.level() ?? wake.level() ?? (voice > VOICE_AUDIBLE ? voice : (current?.micLevel() ?? 0)) });
        }, 80);
      } else {
        patch({ phase, error: null });
      }
      look.start(session.signal, () => ({ ...at, ...screen() }));
    };
    const ask = async (send: (c: CompanionCall) => void, typed = false) => {
      const mine = session;
      const turn = ++question;
      patch({ phase: 'thinking', caption: '', spec: null, heard: '', error: null });
      asked.set();
      try {
        if (textOnly && !typed) { current?.close(); current = null; call = null; textOnly = false; }
        const c = await openCall(mine, typed);
        if (!c || mine.signal.aborted || turn !== question) return;
        c.loop.setMuted(typed);
        send(c);
      } catch (e) {
        if (!mine.signal.aborted && turn === question) fail(e instanceof Error ? e.message : String(e));
      }
    };
    /** "Hey Regent": the call opens while they ask, and hears nothing until
     * then. The microphone that heard the phrase hears the question too. */
    const woken = async (x: number, y: number) => {
      begin(x, y, 'listening', false, true);
      const turn = question;
      void openCall().catch(() => undefined); // `ask` says why
      const asked = await wake.request();
      if (turn !== question || session.signal.aborted) return;
      waking = false;
      if (!asked) return finish();
      return ask((c) => c.loop.submitAudio(asked.frames, asked.rate, false)); // openWakeStream
    };
    const askConsent = (x: number, y: number) => {
      open(x, y);
      consent.ask();
      setState({ ...IDLE, phase: 'consent', at });
    };
    answerRef.current = (allowed: boolean) =>
      consent.answer(allowed, (notice) => {
        patch({ phase: 'idle', error: notice });
        finish(LINGER_MS);
      });
    const onCue = async ({ cue, x, y }: Cue) => {
      if (cue === 'dismiss') {
        if (!active) return;
        consent.cancel();
        giveKeyboardBack();
        mic.stop();
        window.clearTimeout(linger);
        return finish();
      }
      if (cue === 'unready') return void mic.stop(); // recorded unseen, until the keys were sure
      if (cue === 'ready') return consent.allowed() && !card ? mic.ready() : undefined;
      if (consent.asking() || (cue === 'wake' && active && !session.signal.aborted)) return;
      if (card && !mic.on()) return;
      if (!consent.allowed() && (cue === 'listen' || cue === 'type' || cue === 'wake')) {
        if (cue === 'type') giveKeyboardBack();
        return askConsent(x, y);
      }
      if (cue === 'type') return begin(x, y, 'typing');
      if (cue === 'wake') return woken(x, y);
      if (typing && cue !== 'listen') return;
      if (cue === 'listen') {
        begin(x, y, 'listening', true);
        const turn = question;
        await mic.start().catch(() => {
          if (turn === question && !typing) fail('Microphone unavailable. Check Voice permissions or use Ctrl + Alt + Space.');
        });
        return;
      }
      if (cue === 'cancel') mic.stop();
      if (cue === 'cancel') return resume();
      const turn = question;
      const heard = await mic.finish();
      if (turn !== question || session.signal.aborted) return;
      const warning = microphoneWarning(heard?.frames ?? []);
      if (warning) return fail(warning);
      if (!heard || !heldLongEnough(heard.frames, heard.sampleRate)) return resume();
      await ask((c) => c.loop.submitAudio(heard.frames, heard.sampleRate));
    };
    typeRef.current = () => { if (active && !card && consent.allowed()) begin(at.x, at.y, 'typing'); };
    submitRef.current = (text: string) => {
      typing = false;
      giveKeyboardBack();
      if (!text.trim()) return resume();
      void ask((c) => c.loop.submitText(text.trim()), true);
    };
    replyRef.current = (answer: QuestionnaireAnswer) => {
      void replyToCard(answer, session.signal, setState).then((ok) => { if (ok) card = false; });
    };
    dismiss.current = () => void onCue({ cue: 'dismiss', x: 0, y: 0 });
    const unlisten = listen<Cue>('companion', (e) => void onCue(e.payload));
    return () => {
      releaseMic?.();
      void unlisten.then((stop) => stop());
      unwatch();
      session.abort();
      endEngineSession();
      mic.stop();
      wake.stop();
      current?.close();
      look.stop();
      window.clearInterval(meter);
      window.clearTimeout(linger);
    };
  }, []);
  return {
    ...state,
    close: () => dismiss.current(),
    typeQuestion: () => typeRef.current(),
    submit: (text) => submitRef.current(text),
    answer: (allowed) => answerRef.current(allowed),
    reply: (answer) => replyRef.current(answer),
    answerJob: (answer) => void replyToJob(answer, setState),
    hideMedia: () => setState((s) => ({ ...s, media: null })),
  };
}
