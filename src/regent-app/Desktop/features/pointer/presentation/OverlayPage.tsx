'use client';
// The overlay window's page (/pointer): Butler Point's arrow, Regent's own
// cursor and Regent anywhere's pill share one click-through, out-of-capture
// window.
import { CompanionPill } from '@/features/companion/presentation/CompanionPill';
import { PointerOverlay } from '@/features/pointer/presentation/PointerOverlay';
import { RegentHand } from '@/features/pointer/presentation/RegentHand';

export function OverlayPage() {
  return (
    <>
      <PointerOverlay />
      <CompanionPill />
      <RegentHand />
    </>
  );
}
