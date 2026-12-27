'use client';
// The picture of a profile or an agent by name: the photo or character picked
// for it, or its name's own character. The main profile, with nothing picked, is
// Regent: his glasses.
import { type Owner, usePicture } from '@/shared/state/agentLooks';
import { AgentCharacter } from './AgentCharacter';
import { GlassShades } from './GlassShades';
import { BOX, type Picture, defaultLook, isPhoto } from './characters';

/** The profile that is always there: Regent himself. */
export const MAIN = 'default';

interface Size {
  /** One pixel of a character's art; a photo gets the same box. */
  readonly px: number;
  readonly alive?: boolean;
  /** Alone in its room: in the middle of it, not standing on the floor. */
  readonly centred?: boolean;
  readonly className?: string;
}

/** What `name` looks like; `picked` is what somebody chose for it, if they did. */
export function PictureView({ owner, name, picked, px, alive, centred, className = '' }: Size & {
  owner: Owner;
  name: string;
  picked: Picture | undefined;
}) {
  if (picked !== undefined && isPhoto(picked)) {
    const size = BOX * px;
    return <img src={picked.photo} alt="" draggable={false} width={size} height={size} style={{ height: size }} className={`picture-photo shrink-0 object-cover ${className}`} />;
  }
  if (picked === undefined && owner === 'profile' && name === MAIN) {
    return <GlassShades px={px / 2} sweep="none" float={false} className={`picture-glasses ${className}`} />;
  }
  return <AgentCharacter look={picked ?? defaultLook(name)} px={px} alive={alive} centred={centred} className={className} />;
}

export function NamedPicture({ owner, name, ...size }: Size & { owner: Owner; name: string }) {
  return <PictureView owner={owner} name={name} picked={usePicture(owner, name)} {...size} />;
}
