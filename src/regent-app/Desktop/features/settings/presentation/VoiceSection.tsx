'use client';
// Voice section: devices, Regent anywhere, the call's response model, its
// text-to-speech and speech-to-text (CallVoicePanel, CallListenPanel: the
// providers, keys, voice and model a call uses), then the two engines on
// this computer (Whisper's size and language, Kokoro's voice and speed).
// Whisper size IS a closed set (the sherpa-onnx release bundles
// regent-voice-server downloads), so it's a plain SelectField. Whisper
// changes apply on the next voice-server start; the deacon's note renders
// verbatim.
import { useState } from 'react';
import { Button } from '@/shared/ui/Button';
import { Switch } from '@/shared/ui/Switch';
import { voicePrewarm, setVoicePrewarm } from '@/shared/infrastructure/voice/prewarm';
import { Loader } from '@/shared/ui/Loader';
import { ErrorState } from '@/shared/ui/ErrorState';
import { t } from '@/shared/i18n/t';
import { Section, FieldRow, SelectField } from '@/features/settings/presentation/primitives';
import { CallListenPanel } from '@/features/settings/presentation/CallListenPanel';
import { CallVoicePanel } from '@/features/settings/presentation/CallVoicePanel';
import { SpeedSlider, VoiceModelField } from '@/features/settings/presentation/voiceFields';
import { KOKORO_VOICES, WHISPER_SIZES, whisperLangs } from '@/features/settings/viewmodels/voiceOptions';
import { LiveVoicePanel } from './LiveVoicePanel';
import { MicPicker } from '@/features/settings/presentation/MicPicker';
import { CameraPicker } from '@/features/settings/presentation/CameraPicker';
import { CharacterChoice } from '@/features/settings/presentation/CharacterChoice';
import { AnywhereSwitch } from '@/features/settings/presentation/AnywhereSwitch';
import { useVoiceSettings } from '@/features/settings/viewmodels/useVoiceSettings';

import { DeviceAccess } from './DeviceAccess';

export function VoiceSection({ onJev }: { onJev?: () => void }) {
  const s = t().settings.voice;
  const jev = t().settings.gatekeeper;
  const vm = useVoiceSettings();
  const [warm, setWarm] = useState(voicePrewarm);
  const [saveFailed, setSaveFailed] = useState(false);
  // The character brought another voice: the panel shows it.
  const [picked, setPicked] = useState(0);
  const { status, models } = vm;

  return (
    <Section title={s.title} description={status?.enabled === true ? s.enabled : s.disabled}>
      {/* Device pickers are purely local (localStorage + enumerateDevices) —
          never hide them behind the deacon voice-status fetch. */}
      <h3 className="text-[15px] font-[620] text-text-primary">{s.micTitle}</h3>
      <MicPicker />

      <h3 className="mt-6 text-[15px] font-[620] text-text-primary">{s.cameraTitle}</h3>
      <CameraPicker />
      <DeviceAccess />

      <h3 className="mt-6 text-[15px] font-[620] text-text-primary">{s.anywhereTitle}</h3>
      <AnywhereSwitch />
      {onJev && <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
        <div className="max-w-md">
          <h3 className="text-[15px] font-[620] text-text-primary">{jev.title}</h3>
          <p className="mt-1 text-xs text-text-tertiary">{jev.voiceAbout}</p>
        </div>
        <Button variant="secondary" size="sm" onClick={onJev}>{jev.voiceOpen}</Button>
      </div>}
      <LiveVoicePanel />
      <FieldRow label={s.prewarm} description={s.prewarmHint} control={
        <Switch checked={warm} label={s.prewarm} onChange={(on) => {
          const saved = setVoicePrewarm(on);
          setSaveFailed(!saved);
          if (saved) setWarm(on);
        }} />
      } />
      {saveFailed && <ErrorState description={s.prewarmError} />}

      {vm.loading && <Loader />}
      {vm.error !== undefined && <ErrorState description={vm.error} />}
      {!vm.loading && vm.error === undefined && status !== undefined && (
        <>
          <h3 className="mt-6 text-[15px] font-[620] text-text-primary">{s.callTitle}</h3>
          <VoiceModelField
            options={models.callModels}
            value={status.fastModel ?? ''}
            hint={s.callModelHint}
            saving={vm.saving}
            allowEmpty
            onApply={vm.setFastModel}
          />
          <CharacterChoice
            onPicked={() => {
              vm.reload();
              setPicked((n) => n + 1);
            }}
          />
          <CallVoicePanel key={picked} />
          <CallListenPanel />

          {/* The speech-to-text and text-to-speech a call uses are the two
              panels above. These two set up the engines on this computer;
              the old provider lists here changed nothing a call used, and
              the owner looked there for speech-to-text (2026-10-20). */}
          <h3 className="mt-6 text-[15px] font-[620] text-text-primary">{s.asrTitle}</h3>
          <FieldRow
            label={s.whisperSizeLabel}
            description={s.whisperSizeHint}
            control={
              <SelectField
                label={s.whisperSizeLabel}
                value={status.whisperSize ?? ''}
                disabled={vm.saving}
                options={WHISPER_SIZES.map((size) => ({ value: size, label: size }))}
                onChange={vm.setWhisperSize}
              />
            }
          />
          <FieldRow
            label={s.whisperLangLabel}
            description={s.whisperLangHint}
            control={
              <SelectField
                label={s.whisperLangLabel}
                value={status.whisperLang ?? ''}
                disabled={vm.saving}
                options={whisperLangs()}
                onChange={vm.setWhisperLang}
              />
            }
          />

          <h3 className="mt-6 text-[15px] font-[620] text-text-primary">{s.ttsTitle}</h3>
          <FieldRow
            label={s.kokoroVoiceLabel}
            description={s.kokoroVoiceHint}
            control={
              <SelectField
                label={s.kokoroVoiceLabel}
                value={status.kokoroSpeaker ?? '6'}
                disabled={vm.saving}
                options={KOKORO_VOICES.map((name, i) => ({ value: String(i), label: name }))}
                onChange={vm.setKokoroSpeaker}
              />
            }
          />
          <FieldRow
            label={s.kokoroSpeedLabel}
            description={s.kokoroSpeedHint}
            control={
              <SpeedSlider
                label={s.kokoroSpeedLabel}
                value={status.kokoroSpeed ?? '1'}
                disabled={vm.saving}
                onCommit={vm.setKokoroSpeed}
              />
            }
          />

          {vm.note !== undefined && <p className="mt-3 text-xs text-text-tertiary">{vm.note}</p>}
        </>
      )}
    </Section>
  );
}
