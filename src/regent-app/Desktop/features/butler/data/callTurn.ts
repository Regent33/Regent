// Turn transport: WAV/text POST to the speech server and consumption of the
// streamed NDJSON reply (heard/reply/audio/error/noise lines).
import { t } from '@/shared/i18n/t';
import { SPEECH_URL } from '@/shared/infrastructure/voice/ensure';
import { answerTimer, type AnswerStarted } from './responseTime';
import { liveCaptions } from './liveCaptions';
import { LivePlayback } from './livePlayback';
import { microphoneRoute } from './microphoneRoute';
import type { CallSinks, PlaybackSink } from '@/features/butler/data/callTypes';
import { clearNotes, isPoint, releasePointer } from '@/features/butler/data/pointer';
import { PointPacer } from '@/features/butler/data/pointPacer';
import { filesTaken } from '@/features/butler/data/callFiles';
import { keepLine } from '@/features/butler/data/callKeep';
import { toMedia } from '@/features/butler/data/links';
import { type TurnLine, isQuestionnaire } from '@/features/butler/data/turnLine';
import { type Playing, callHeaders, liveModel, playPcm, wavBytes } from '@/features/butler/data/speechClient';

export type TurnOutcome = 'normal' | 'noise';

export async function runTurn(
  frames: Float32Array[],
  sampleRate: number,
  playback: PlaybackSink,
  sinks: CallSinks,
  signal: AbortSignal,
  playing: Playing,
  onProgress: () => void,
  note?: string,
  /** Join a continuation to the preceding utterance. */
  continues = false,
): Promise<TurnOutcome> {
  const timer = answerTimer(frames, sampleRate);
  const live = liveModel();
  sinks.setPhase('thinking');
  let res: Response;
  try {
    const headers = await callHeaders();
    if (signal.aborted || live !== liveModel()) return 'normal';
    const url = microphoneRoute(SPEECH_URL, live, note, continues);
    res = await fetch(url, {
      method: 'POST',
      body: wavBytes(frames, sampleRate),
      headers, redirect: 'error',
      signal,
    });
  } catch (e) {
    if ((e as Error).name === 'AbortError') return 'normal'; // barged over
    sinks.setError(t().butler.problems.noServer);
    sinks.setPhase('listening');
    return 'normal';
  }
  return consumeTurnResponse(res, playback, live ? liveCaptions(sinks) : sinks, signal, playing, onProgress, timer);
}

export async function runTextTurn(
  text: string,
  playback: PlaybackSink,
  sinks: CallSinks,
  signal: AbortSignal,
  playing: Playing,
  onProgress: () => void,
  note?: string,
  verified?: { continues: boolean },
): Promise<TurnOutcome> {
  const timer = answerTimer();
  sinks.setPhase('thinking');
  let res: Response;
  try {
    const url = new URL(`${SPEECH_URL}/call/text`);
    if (note) url.searchParams.set('note', note);
    if (verified) url.searchParams.set('spoken', '1');
    if (verified?.continues) url.searchParams.set('continues', '1');
    res = await fetch(url, {
      method: 'POST',
      body: text,
      headers: await callHeaders({ 'content-type': 'text/plain; charset=utf-8' }),
      signal,
    });
  } catch (e) {
    if ((e as Error).name === 'AbortError') return 'normal';
    sinks.setError(t().butler.problems.noServer);
    sinks.setPhase('listening');
    return 'normal';
  }
  return consumeTurnResponse(res, playback, sinks, signal, playing, onProgress, timer);
}

async function consumeTurnResponse(
  res: Response,
  playback: PlaybackSink,
  sinks: CallSinks,
  signal: AbortSignal,
  playing: Playing,
  onProgress: () => void,
  timer: AnswerStarted,
): Promise<TurnOutcome> {
  if (res.status === 401 || res.status === 403) {
    // A server whose token this App can't read (another REGENT_HOME, or an
    // older build that never wrote it).
    sinks.setError(t().butler.problems.noAccess);
    sinks.setPhase('listening');
    return 'normal';
  }
  if (!res.ok) {
    const failure = (await res.json().catch(() => ({}))) as { error?: string };
    sinks.setError(failure.error || t().butler.problems.rejected(res.status));
    sinks.setPhase('listening');
    return 'normal';
  }
  if (!res.body) {
    sinks.setPhase('listening');
    return 'normal';
  }
  sinks.setError(null);
  releasePointer(); // a new turn: the last answer's arrow has done its job

  const reader = res.body.getReader();
  const decoder = new TextDecoder();
  let acc = '';
  let spokeYet = false;
  let replySeen = false;
  let visualAwaited = false;
  let noiseRejected = false;
  // Keep reading while ordered audio plays. This is essential when a filler
  // arrives before the completed diagram spec: the later reply can still be
  // consumed and render/release the visual instead of deadlocking the stream.
  let audioQueue = Promise.resolve();
  let livePlayer: LivePlayback | undefined;
  // The mark goes first, then its words, on screen and aloud (plan E).
  const pace = new PointPacer(signal);
  try {
    for (;;) {
      if (signal.aborted) return 'normal';
      const { done, value } = await reader.read();
      if (signal.aborted) return 'normal';
      acc += done ? decoder.decode() + '\n' : decoder.decode(value, { stream: true });
      let nl: number;
      while ((nl = acc.indexOf('\n')) >= 0) {
        const line = acc.slice(0, nl);
        acc = acc.slice(nl + 1);
        if (!line.trim()) continue;
        let msg: TurnLine;
        try {
          msg = JSON.parse(line);
        } catch {
          continue;
        }
        onProgress(); // any valid line (incl. keepalives) proves the turn is alive
        // Empty ASR is an ambient/noise miss, not something the caller said.
        if (typeof msg.heard === 'string' && msg.heard.trim() !== '') {
          clearNotes();
          sinks.setHeard(msg.heard);
        }
        if (typeof msg.reply === 'string') {
          replySeen = true;
          if (msg.live === true) sinks.setReply(msg.reply);
          else pace.caption(msg.reply, (text) => sinks.setReply(text));
        }
        // Not a reply — `replySeen` stays false so the visual gate still treats
        // the audio that follows as the thinking filler.
        if (typeof msg.filler === 'string') sinks.setFiller(msg.filler);
        if (msg.error) sinks.setError(msg.error);
        // Not reply text — a paused turn waiting on an answer. It never goes
        // through the caption or the sentence splitter; the server speaks the
        // prompt itself so a caller who isn't looking can still answer.
        if (isQuestionnaire(msg.question)) sinks.setQuestion(msg.question);
        // The card was answered out loud: the paused turn carries on.
        if (msg.answered) sinks.setQuestion(null);
        keepLine(msg);
        // Butler Point: never spoken or captioned.
        if (isPoint(msg.point)) pace.point(msg.point);
        const media = toMedia(msg.media);
        if (media) sinks.setMedia?.(media);
        if (typeof msg.drawn === 'string') sinks.setDrawn?.(msg.drawn);
        const yours = filesTaken(msg.files);
        if (yours.length > 0) sinks.setMedia?.(...yours);
        if (msg.noise) noiseRejected = true;
        if (typeof msg.audio === 'string') {
          const audio = msg.audio;
          const say = typeof msg.say === 'string' ? msg.say : '';
          const first = !spokeYet;
          spokeYet = true;
          // Only agent replies can have a visual. Do not delay live audio or fillers.
          const awaitVisual = !msg.live && replySeen && !visualAwaited;
          if (awaitVisual) visualAwaited = true;
          audioQueue = audioQueue.then(async () => {
            if (signal.aborted) return;
            if (awaitVisual) {
              await sinks.waitForVisual();
              if (signal.aborted) return;
            }
            if (first) sinks.setPhase('speaking');
            // Keep the current sentence gapless. Wait for it to finish before
            // advancing a pointer, speaking a filler or switching engines.
            if (livePlayer && (say || (!msg.live && !msg.stream))) {
              await livePlayer.drain();
              livePlayer = undefined;
              if (signal.aborted) return;
            }
            if (say) {
              await pace.beforeSentence(say);
              if (signal.aborted) return;
              pace.wordsAfterVoice(sinks.setSpoken); // the voice first, then its words
            }
            if (msg.live || msg.stream) {
              livePlayer ??= new LivePlayback(playback.ctx, playback.out, playing, signal);
              return livePlayer.queue(audio, timer);
            }
            await playPcm(playback.ctx, playback.out, audio, signal, playing, say ? timer : undefined);
          });
        }
      }
      if (done) break;
    }
  } catch {
    if (signal.aborted) return 'normal';
    // A broken connection is different from an intentional interruption.
    // Finish any queued voice and show the available text before listening.
    if (!replySeen) sinks.setError(t().butler.problems.replyBroken);
  } finally {
    reader.releaseLock();
  }
  if (noiseRejected) {
    if (!signal.aborted) sinks.setPhase('listening');
    return 'noise';
  }
  // A cancelled verification must not release the active turn’s visual gate.
  if (!signal.aborted) await sinks.finalizeVisual();
  await audioQueue.catch(() => {
    if (!signal.aborted) sinks.setError(t().butler.problems.playback);
  });
  await livePlayer?.drain();
  if (signal.aborted) return 'normal';
  pace.allWords(sinks.setSpoken);
  await pace.drain(); // marks the reply never named, in order (plan E3)
  if (!signal.aborted) releasePointer();
  if (!signal.aborted) sinks.setPhase('listening');
  return 'normal';
}
