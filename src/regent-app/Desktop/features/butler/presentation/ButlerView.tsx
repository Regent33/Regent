'use client';
// A call with Regent, on the App's own paper: his face or his voice, his words,
// one line at the top, the bar of the call low over the page, and what he shows
// you between them. A map or a diagram takes the page over; the words are
// captions then. Esc or the last button of the bar ends the call, and it ends
// with this view (microphone off, loop disconnected).
import { useEffect, useState } from 'react';
import { addCallFiles, filesInFlight, filesSent, useCallFiles } from '@/features/butler/data/callFiles';
import { useCallKeep } from '@/features/butler/data/callKeep';
import { liveWords } from '@/features/butler/data/speechClient';
import { isWarmingError } from '@/features/butler/domain/phase';
import { ButlerPanels, PANELS, panelReach, panelTitle } from '@/features/butler/presentation/ButlerPanels';
import { CallBar } from '@/features/butler/presentation/CallBar';
import { CallFiles, pickFiles } from '@/features/butler/presentation/CallFiles';
import { CallKeep } from '@/features/butler/presentation/CallKeep';
import { CallNote } from '@/features/butler/presentation/CallNote';
import { CallTop } from '@/features/butler/presentation/CallTop';
import { CallWords } from '@/features/butler/presentation/CallWords';
import { DiagramBackdrop } from '@/features/butler/presentation/DiagramBackdrop';
import { MapBackdrop } from '@/features/butler/presentation/MapBackdrop';
import { MediaLayer } from '@/features/butler/presentation/MediaLayer';
import { VoiceDots } from '@/features/butler/presentation/VoiceDots';
import { useButlerCall } from '@/features/butler/viewmodels/useButlerCall';
import { useCallDrop } from '@/features/butler/viewmodels/useCallDrop';
import { useCallPaper } from '@/features/butler/viewmodels/useCallPaper';
import { useEscapeToClose } from '@/features/butler/viewmodels/useEscapeToClose';
import { useLinger } from '@/features/butler/viewmodels/useLinger';
import { useLiveModel } from '@/features/butler/viewmodels/useLiveModel';
import { useMouth } from '@/features/butler/viewmodels/useMouth';
import { useScreenShare } from '@/features/butler/viewmodels/useScreenShare';
import { useShownWords } from '@/features/butler/viewmodels/useShownWords';
import { useSpokenWords } from '@/features/butler/viewmodels/useSpokenWords';
import { useWindows } from '@/features/butler/viewmodels/useWindows';
import type { PresentSpec } from '@/shared/diagram/presentSpec';
import { t } from '@/shared/i18n/t';
import { warmDrawing } from '@/shared/ui/markdown/SpecDiagram';

const layer = (on: boolean) =>
  `absolute inset-0 transition-opacity duration-700 ease-out starting:opacity-0 ${on ? 'opacity-100' : 'opacity-0'}`;

export function ButlerView({ onClose }: { onClose: () => void }) {
  const s = t().butler;
  const call = useButlerCall({ onExit: onClose });
  const { state, analyserRef, dismissStage, markDiagramReady } = call;
  const { phase, presentation, question, error } = state;
  const stage = presentation.kind;
  const live = useLiveModel();
  const screen = useScreenShare();
  const [typing, setTyping] = useState(false);

  const registry = useWindows(PANELS);
  const { toggle, focus } = registry;
  const windows = registry.windows.filter((w) => w.id !== 'media');
  const open = windows.filter((w) => w.open);

  // The drawings come while the call is still connecting. Left until the first
  // diagram, the voice would wait for them.
  useEffect(warmDrawing, []);
  const places = useLinger(presentation.kind === 'map' ? presentation.places : null);
  const spec = useLinger(presentation.kind === 'diagram' ? (presentation.spec as PresentSpec) : null);

  const { you, him, leaving } = useShownWords(state);
  const noted = question?.id ?? error ?? '';
  const { dragging } = useCallDrop(phase !== 'connecting');
  const { files, problem } = useCallFiles();
  const keep = useCallKeep();
  const over = Number(typing) + Number(files.length > 0 || problem !== undefined);
  const page = useCallPaper(stage, over + Number(keep !== null), `${you}|${noted}`);
  const said = useSpokenWords(noted === '' ? him : '', page, stage !== 'voice');
  useMouth(phase, analyserRef, said.speaking, page.mouth, page.shows ? page.ear : undefined);
  useEscapeToClose(onClose, question !== null);

  // Regent mentioned links: the Results panel opens on its own, and never
  // closes on its own.
  const hasLinks = state.links.length > 0;
  const resultsOpen = windows.find((w) => w.id === 'results')?.open === true;
  useEffect(() => {
    if (hasLinks && !resultsOpen) toggle('results');
    // eslint-disable-next-line react-hooks/exhaustive-deps -- pop on new links only
  }, [hasLinks, state.links]);

  const elsewhere = call.everywhereActive;
  const covered = stage === 'map';
  const warming = isWarmingError(error);
  const failed = phase === 'connecting' && error !== null && !warming;
  return (
    <section ref={page.root} aria-label={s.title} className="call @container absolute inset-0 isolate">
      {places !== null && places.length > 0 && (
        <div className={layer(stage === 'map')}>
          <MapBackdrop places={places} onDismiss={dismissStage} />
        </div>
      )}
      {spec !== null && (
        <div className={layer(stage === 'diagram')}>
          <DiagramBackdrop spec={spec} said={state.reply} onDismiss={dismissStage} onFail={dismissStage} onReady={markDiagramReady} />
        </div>
      )}
      <VoiceDots canvas={page.voice} analyserRef={analyserRef} speaking={phase === 'speaking'} />
      <CallWords
        say={page.say}
        ink={said.ink}
        you={you}
        words={said.words}
        from={said.from}
        leaving={leaving}
        plain={!said.lively}
        onDark={covered}
      >
        {noted === '' ? undefined : (
          <CallNote
            question={question}
            onAnswer={call.answerQuestion}
            error={error ?? ''}
            warming={warming}
            failed={failed}
          />
        )}
      </CallWords>
      <div className="pointer-events-none absolute inset-0 isolate z-10 *:pointer-events-auto">
        <ButlerPanels open={open} api={registry} log={state.log} links={state.links} />
        <MediaLayer
          content={state.content}
          centred={stage === 'windows'}
          panels={panelReach(open)}
          wordsAt={page.wordsAt}
          z={registry.windows.find((w) => w.id === 'media')?.z ?? 1}
          onFocus={() => focus('media')}
          onEmpty={dismissStage}
        />
      </div>
      <CallTop
        windows={windows}
        titleOf={panelTitle}
        onToggle={toggle}
        status={elsewhere ? s.elsewhere : failed ? s.notConnected : s.phases[phase]}
        busy={!elsewhere && !failed && (phase === 'connecting' || phase === 'thinking')}
        detail={live === null || elsewhere ? undefined : live === 'local' ? liveWords(live) : `${liveWords(live)}, ${live}`}
        sharing={screen.shared}
        seen={screen.seen}
        glass={covered}
      />
      <CallFiles typing={typing} dragging={dragging} />
      <CallKeep save={keep} rows={over} />
      <CallBar
        micMuted={call.micMuted}
        onToggleMic={call.toggleMic}
        camera={call.camera}
        onToggleCamera={call.toggleCamera}
        onPickCamera={call.pickCamera}
        screenShared={screen.shared}
        onToggleScreen={screen.toggleShare}
        typing={typing}
        onTyping={setTyping}
        // A picture dropped a moment ago goes first, or its question comes alone.
        onSubmit={(text) => (filesInFlight() ? void filesSent().then(() => call.submitText(text)) : call.submitText(text))}
        onPickFiles={() => pickFiles(addCallFiles)}
        ready={phase !== 'connecting'}
        onEnd={onClose}
      />
    </section>
  );
}
