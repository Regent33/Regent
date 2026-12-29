'use client';
// A clip or a sound in the browser's own player. It asks the shell for the part
// it plays, so a long film is never read whole. WebKit on Linux can't play from
// the shell's address; there a clip of a sensible size is read first.
import { useState } from 'react';
import { t } from '@/shared/i18n/t';
import { MusicIcon } from '@/shared/ui/iconsPages';
import { fileUrl, readStart } from '../../data/artifactFile';
import { useRead } from '../../viewmodels/useRead';
import { CantShow, Waiting } from './CantShow';
import './sound.css';

const READ_LIMIT = 200 * 1024 * 1024;
const TYPES: Record<string, string> = {
  mp4: 'video/mp4',
  m4v: 'video/mp4',
  mov: 'video/mp4',
  webm: 'video/webm',
  mkv: 'video/webm',
  ogv: 'video/ogg',
  mp3: 'audio/mpeg',
  wav: 'audio/wav',
  ogg: 'audio/ogg',
  oga: 'audio/ogg',
  opus: 'audio/ogg',
  m4a: 'audio/mp4',
  aac: 'audio/aac',
  flac: 'audio/flac',
};

interface MediaProps {
  readonly rel: string;
  readonly name: string;
  readonly path: string;
  readonly sound: boolean;
}

function Player({ src, name, sound, onError }: { src: string; name: string; sound: boolean; onError: () => void }) {
  const shared = { src, controls: true, preload: 'metadata', controlsList: 'nodownload', 'aria-label': name, onError } as const;
  if (!sound) {
    return (
      <div className="grid min-h-0 flex-1 place-items-center p-5">
        <video {...shared} playsInline className="max-h-full max-w-full rounded-lg bg-jet" />
      </div>
    );
  }
  return (
    <div className="grid min-h-0 flex-1 place-items-center p-6">
      <div className="card-paper flex w-full max-w-md flex-col items-center gap-5 rounded-xl px-6 pt-9 pb-6">
        <MusicIcon className="size-12 text-text-secondary" strokeWidth={1.1} />
        <audio {...shared} className="sound-player w-full" />
      </div>
    </div>
  );
}

/** Read into memory, for a player that can't ask for parts itself. */
function Held({ rel, name, path, sound }: MediaProps) {
  const [failed, setFailed] = useState(false);
  const read = useRead(
    rel,
    async () => {
      const { bytes, total } = await readStart(rel, READ_LIMIT);
      if (total > READ_LIMIT) throw new Error('too long to hold');
      return URL.createObjectURL(new Blob([bytes], { type: TYPES[name.split('.').pop()!.toLowerCase()] }));
    },
    (url) => URL.revokeObjectURL(url),
  );
  if (failed || read.state === 'failed') return <CantShow why={t().artifacts.cantPlay} path={path} />;
  return read.state === 'loading' ? <Waiting /> : <Player src={read.value} name={name} sound={sound} onError={() => setFailed(true)} />;
}

export function MediaView(props: MediaProps) {
  const [held, setHeld] = useState(false);
  return held ? (
    <Held {...props} />
  ) : (
    <Player src={fileUrl(props.rel)} name={props.name} sound={props.sound} onError={() => setHeld(true)} />
  );
}
