// A box to tick, in the look of the switch: a teal pearl when it's on. The browser's
// own checkbox lies invisible on top, so keys and screen readers work by themselves.
interface Props {
  checked: boolean;
  /** Some of what it stands for are on: a dash instead of a tick. */
  some?: boolean;
  disabled?: boolean;
  /** Only when no words stand beside it in the same <label>. */
  label?: string;
  className?: string;
  onChange: (on: boolean) => void;
}

export function Checkbox({ checked, some = false, disabled = false, label, className = '', onChange }: Props) {
  const dash = some && !checked;
  const on = checked || dash;
  return (
    <span
      className={`relative inline-block size-[18px] shrink-0 rounded-[6px] border-[1.5px] has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-accent ${
        on ? 'foam border-transparent bg-origin-border' : 'border-text-tertiary/70 bg-well transition-[border-color,scale] duration-150'
      } ${disabled ? 'opacity-50' : `active:scale-90 ${on ? '' : 'hover:border-accent in-[label:hover]:border-accent'}`} ${className}`}
    >
      <input
        type="checkbox"
        aria-label={label}
        className="absolute -inset-[1.5px] cursor-pointer opacity-0 disabled:cursor-default"
        checked={checked}
        disabled={disabled}
        ref={(box) => {
          if (box !== null) box.indeterminate = dash;
        }}
        onChange={(e) => onChange(e.target.checked)}
      />
      <svg aria-hidden viewBox="0 0 18 18" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round"
        className={`pointer-events-none absolute -inset-[1.5px] text-on-accent ${on ? '' : 'opacity-0'}`}>
        <path d={dash ? 'M5.6 9h6.8' : 'M4.9 9.5l2.7 2.6 5.5-5.8'} pathLength={1} strokeDasharray={1} strokeDashoffset={on ? 0 : 1}
          className="transition-[stroke-dashoffset] duration-200 ease-out" />
      </svg>
    </span>
  );
}
