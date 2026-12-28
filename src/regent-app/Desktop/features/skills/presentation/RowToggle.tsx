'use client';
// The row toggle for Skills & Tools — a real <button role="switch"> with
// aria-pressed, not the checkbox-based shared Switch, per this surface's
// design spec. Same pill visuals/tokens as Switch so it still reads as one
// on/off control language across the app.
export function RowToggle({
  checked,
  onToggle,
  label,
  disabled,
  title,
}: {
  checked: boolean;
  onToggle?: (next: boolean) => void;
  label: string;
  disabled?: boolean;
  title?: string;
}) {
  const inert = disabled === true || onToggle === undefined;
  return (
    <button
      type="button"
      role="switch"
      aria-pressed={checked}
      aria-checked={checked}
      aria-label={label}
      title={title}
      disabled={inert}
      onClick={() => onToggle?.(!checked)}
      className={`relative mt-0.5 h-[21px] w-9 shrink-0 rounded-full p-0 disabled:opacity-50 ${
        inert ? '' : 'cursor-pointer'
      } ${checked ? 'foam' : 'bg-text-primary/26 transition-colors'}`}
    >
      <span
        aria-hidden
        className={`absolute top-[3px] left-0 size-[15px] rounded-full transition-transform duration-200 ${
          checked ? 'translate-x-[18px] bg-on-accent' : 'translate-x-[3px] bg-paper'
        }`}
      />
    </button>
  );
}
