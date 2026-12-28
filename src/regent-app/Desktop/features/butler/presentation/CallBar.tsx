'use client';
// The bar of a call: microphone, camera, typing, sharing the screen, and the
// end of it. It floats low over the paper, always in the same place.
import { t } from '@/shared/i18n/t';
import { CallButton } from '@/features/butler/presentation/CallButton';
import { CallTyping } from '@/features/butler/presentation/CallTyping';
import { CameraButton } from '@/features/butler/presentation/CameraButton';
import type { CameraView } from '@/features/butler/viewmodels/useCameraControl';
import { HangUpIcon, KeyboardIcon, MicIcon, MicOffIcon, PaperclipIcon, ScreenIcon } from '@/shared/ui/icons';

export function CallBar({ micMuted, onToggleMic, camera, onToggleCamera, onPickCamera, screenShared, onToggleScreen, onPickFiles, typing, onTyping, onSubmit, ready, onEnd }: {
  micMuted: boolean;
  onToggleMic: () => void;
  camera: CameraView;
  onToggleCamera: () => void;
  onPickCamera: (deviceId: string) => void;
  screenShared: boolean;
  onToggleScreen: () => void;
  onPickFiles: () => void;
  /** The box you type in is open. */
  typing: boolean;
  onTyping: (open: boolean) => void;
  onSubmit: (text: string) => void;
  /** The call has begun: it takes what you type. */
  ready: boolean;
  onEnd: () => void;
}) {
  const s = t().butler;
  const keys = typing ? s.keyboardClose : s.keyboardOpen;
  return (
    <>
      <CallTyping open={typing} ready={ready} onClose={() => onTyping(false)} onSubmit={onSubmit} />
      <div role="toolbar" aria-label={s.controls} className="call-bar glass-bar">
        <CallButton
          tone={micMuted ? 'plain' : 'on'}
          aria-pressed={!micMuted}
          aria-label={s.micName}
          title={micMuted ? s.micMuted : s.micOn}
          onClick={onToggleMic}
        >
          {micMuted ? <MicOffIcon /> : <MicIcon />}
        </CallButton>
        <CameraButton camera={camera} onToggle={onToggleCamera} onPick={onPickCamera} />
        <CallButton data-type-button aria-expanded={typing} aria-label={keys} title={keys} onClick={() => onTyping(!typing)}>
          <KeyboardIcon />
        </CallButton>
        <CallButton
          tone={screenShared ? 'on' : 'plain'}
          aria-pressed={screenShared}
          aria-label={s.shareName}
          title={screenShared ? s.shareOff : s.shareOn}
          onClick={onToggleScreen}
        >
          <ScreenIcon />
        </CallButton>
        <CallButton aria-label={s.files.add} title={s.files.add} disabled={!ready} onClick={onPickFiles}>
          <PaperclipIcon />
        </CallButton>
        <CallButton tone="end" aria-label={s.close} title={`${s.close} (Esc)`} onClick={onEnd}>
          <HangUpIcon />
        </CallButton>
      </div>
    </>
  );
}
