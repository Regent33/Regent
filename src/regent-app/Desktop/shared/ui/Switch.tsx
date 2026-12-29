'use client';
// Toggle switch — a styled native checkbox (keyboard/a11y for free), tokens
// only. The shared on/off primitive for Settings fields and Skills toggles.
// `label` is the accessible name only (aria-label) — the surrounding row
// renders the visible label, so drawing it here too duplicated the text and
// the knob overlapped it (Settings → Code). The knob is pinned with left-0:
// an absolute child relying on its static position drifted in that layout.
export function Switch({
  checked,
  onChange,
  disabled,
  label,
  describedBy,
}: {
  checked: boolean;
  onChange: (value: boolean) => void;
  disabled?: boolean;
  label?: string;
  /** The id of the words that say what it does. */
  describedBy?: string;
}) {
  return (
    <label
      className={`inline-flex select-none items-center ${disabled ? 'opacity-50' : 'cursor-pointer'}`}
    >
      <input
        type="checkbox"
        role="switch"
        aria-label={label}
        aria-describedby={describedBy}
        className="peer sr-only"
        checked={checked}
        disabled={disabled}
        onChange={(e) => onChange(e.target.checked)}
      />
      <span
        aria-hidden
        className={`relative inline-block h-[21px] w-9 shrink-0 rounded-full peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent ${
          checked ? 'foam' : 'bg-text-primary/26 transition-colors'
        }`}
      >
        <span
          className={`absolute top-[3px] left-0 size-[15px] rounded-full transition-transform duration-200 ${
            checked ? 'translate-x-[18px] bg-on-accent' : 'translate-x-[3px] bg-paper'
          }`}
        />
      </span>
    </label>
  );
}
