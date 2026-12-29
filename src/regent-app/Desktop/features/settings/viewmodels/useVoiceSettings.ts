'use client';
// Voice settings — voice.status for the live summary, voice.models for the
// picker options (configured + built-in provider names, per
// speech_factory::voice_status/voice_models). voice.set edits config.yaml /
// .env; changes apply on the next deacon/voice-server start, never this
// session — its own `note` field says so, surfaced verbatim.
import { useCallback, useEffect, useState } from 'react';
import { deaconRead, deaconRequest, isTauri } from '@/shared/infrastructure/rpc/client';
import { t } from '@/shared/i18n/t';
import { renewVoiceServer } from '@/shared/infrastructure/voice/ensure';
import { askVoice } from '@/shared/state/callFace';

export interface VoiceStatus {
  readonly enabled: boolean;
  readonly asrProvider?: string;
  readonly asrModel?: string;
  readonly asrAvailable: boolean;
  readonly ttsProvider?: string;
  readonly ttsModel?: string;
  readonly ttsAvailable: boolean;
  /** REGENT_WHISPER_SIZE, effective value (defaults to "small" — see
   *  speech_factory::voice_status on the deacon side). */
  readonly whisperSize?: string;
  /** REGENT_WHISPER_LANG — pinned ASR language; "" (or undefined) = auto-detect. */
  readonly whisperLang?: string;
  /** REGENT_KOKORO_SPEAKER — the local call voice index (6, Michael, until one is picked). */
  readonly kokoroSpeaker?: string;
  /** REGENT_KOKORO_SPEED — local call speech rate, 0.5–2.0 ("1" = normal). */
  readonly kokoroSpeed?: string;
  /** Optional provider/model used for spoken turns; empty = main chat model. */
  readonly fastModel?: string;
}

export interface VoiceModelsState {
  readonly asrBuiltins: readonly string[];
  readonly ttsBuiltins: readonly string[];
  readonly callModels: readonly string[];
}

export interface VoiceSettingsState {
  /** Something else changed the voice. */
  readonly reload: () => void;
  readonly status?: VoiceStatus;
  readonly models: VoiceModelsState;
  readonly loading: boolean;
  readonly error?: string;
  readonly saving: boolean;
  readonly note?: string;
  readonly setAsrModel: (model: string) => void;
  readonly setTtsModel: (model: string) => void;
  readonly setAsrProvider: (provider: string) => void;
  readonly setTtsProvider: (provider: string) => void;
  readonly setWhisperSize: (size: string) => void;
  readonly setWhisperLang: (lang: string) => void;
  readonly setKokoroSpeaker: (index: string) => void;
  readonly setKokoroSpeed: (speed: string) => void;
  readonly setFastModel: (model: string) => void;
}

function toStatus(v: Record<string, unknown>): VoiceStatus {
  const asr = (v.asr ?? {}) as Record<string, unknown>;
  const tts = (v.tts ?? {}) as Record<string, unknown>;
  const call = (v.call ?? {}) as Record<string, unknown>;
  return {
    enabled: v.enabled === true,
    asrProvider: typeof asr.provider === 'string' ? asr.provider : undefined,
    asrModel: typeof asr.model === 'string' ? asr.model : undefined,
    asrAvailable: asr.available === true,
    ttsProvider: typeof tts.provider === 'string' ? tts.provider : undefined,
    ttsModel: typeof tts.model === 'string' ? tts.model : undefined,
    ttsAvailable: tts.available === true,
    whisperSize: typeof v.whisper_size === 'string' ? v.whisper_size : undefined,
    whisperLang: typeof v.whisper_lang === 'string' ? v.whisper_lang : undefined,
    kokoroSpeaker: typeof v.kokoro_speaker === 'string' ? v.kokoro_speaker : undefined,
    kokoroSpeed: typeof v.kokoro_speed === 'string' ? v.kokoro_speed : undefined,
    fastModel: typeof call.fast_model === 'string' ? call.fast_model : undefined,
  };
}

function toStringArray(v: unknown): readonly string[] {
  return Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string') : [];
}

export function useVoiceSettings(): VoiceSettingsState {
  const [status, setStatus] = useState<VoiceStatus>();
  const [models, setModels] = useState<VoiceModelsState>({
    asrBuiltins: [],
    ttsBuiltins: [],
    callModels: [],
  });
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string>();
  const [saving, setSaving] = useState(false);
  const [note, setNote] = useState<string>();
  const [again, setReload] = useState(0);

  useEffect(() => {
    if (!isTauri()) {
      setLoading(false);
      return;
    }
    // Three questions; the page stands as soon as the first is answered. The
    // list of models asks the servers on this computer and may take longer.
    const reads = [
      deaconRead<Record<string, unknown>>('voice.status', {}, (r) => {
        if (r.ok) setStatus(toStatus(r.value));
        setError(r.ok ? undefined : r.error.message);
        setLoading(false);
      }),
      deaconRead<Record<string, { builtins?: unknown }>>('voice.models', {}, (r) => {
        if (!r.ok) return;
        const { asr, tts } = r.value;
        setModels((now) => ({
          ...now,
          asrBuiltins: toStringArray(asr?.builtins),
          ttsBuiltins: toStringArray(tts?.builtins),
        }));
      }),
      deaconRead<readonly { id?: unknown }[]>('model.list', {}, (r) => {
        if (!r.ok || !Array.isArray(r.value)) return;
        const callModels = toStringArray(r.value.map((row) => row?.id));
        setModels((now) => ({ ...now, callModels }));
      }),
    ];
    return () => reads.forEach((stop) => stop());
  }, [again]);

  const setField = useCallback((params: Record<string, unknown>) => {
    setSaving(true);
    setNote(undefined);
    void deaconRequest('voice.set', params).then((result) => {
      setSaving(false);
      if (!result.ok) {
        setError(result.error.message);
        return;
      }
      setNote(t().settings.saved);
      setError(undefined);
      setReload((n) => n + 1);
      void askVoice(); // Butler's face goes with the voice
      if ('whisper_size' in params) void renewVoiceServer();
    });
  }, []);

  const setAsrModel = useCallback((model: string) => setField({ asr_model: model }), [setField]);
  const setTtsModel = useCallback((model: string) => setField({ tts_model: model }), [setField]);
  // Providers are a separate config key from models (speech.<kind>.provider) —
  // the picker lists PROVIDERS, so it must never write into the model field.
  const setAsrProvider = useCallback(
    (provider: string) => setField({ asr_provider: provider }),
    [setField],
  );
  const setTtsProvider = useCallback(
    (provider: string) => setField({ tts_provider: provider }),
    [setField],
  );
  const setWhisperSize = useCallback((size: string) => setField({ whisper_size: size }), [setField]);
  // Empty string clears the pin back to auto-detect (voice_set_ops keeps the
  // present-but-empty read exactly so "Auto" round-trips).
  const setWhisperLang = useCallback((lang: string) => setField({ whisper_lang: lang }), [setField]);
  const setKokoroSpeaker = useCallback(
    (index: string) => setField({ kokoro_speaker: index }),
    [setField],
  );
  const setKokoroSpeed = useCallback(
    (speed: string) => setField({ kokoro_speed: speed }),
    [setField],
  );
  const setFastModel = useCallback(
    (model: string) => setField({ fast_model: model }),
    [setField],
  );

  return {
    status,
    models,
    loading,
    error,
    saving,
    note,
    setAsrModel,
    setTtsModel,
    setAsrProvider,
    setTtsProvider,
    setWhisperSize,
    setWhisperLang,
    setKokoroSpeaker,
    setKokoroSpeed,
    setFastModel,
    reload: () => setReload((n) => n + 1),
  };
}
