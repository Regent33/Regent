'use client';
// The Voice page's two composite fields: the speech-rate slider and the
// curated-plus-custom model picker. Split from VoiceSection (file-size rule).
import { useEffect, useState } from 'react';
import { t } from '@/shared/i18n/t';
import { FieldRow, SelectField, TextField } from '@/features/settings/presentation/primitives';

// Sentinel option value for "Custom…" — never a real model id.
const CUSTOM = '__custom__';

/** Speech-rate slider (0.5×–2×). Drags update a local value; the RPC write
 * happens once on release (pointer up / key up), not per tick. */
export function SpeedSlider({
  label,
  value,
  disabled,
  onCommit,
}: {
  label: string;
  value: string;
  disabled: boolean;
  onCommit: (speed: string) => void;
}) {
  const committed = Number(value) || 1;
  const [live, setLive] = useState(committed);
  // A voice.status reload may bring a fresher value — adopt it when not dragging.
  useEffect(() => setLive(committed), [committed]);
  const commit = () => {
    if (live !== committed) onCommit(String(live));
  };
  return (
    <div className="flex items-center gap-3">
      <input
        type="range"
        min={0.5}
        max={2}
        step={0.05}
        value={live}
        disabled={disabled}
        aria-label={label}
        onChange={(e) => setLive(Number(e.target.value))}
        onPointerUp={commit}
        onKeyUp={commit}
        onBlur={commit}
        className="h-6 w-full accent-accent"
      />
      <span className="w-12 shrink-0 text-right text-xs tabular-nums text-text-secondary">
        {live.toFixed(2)}×
      </span>
    </div>
  );
}

/** Model picker for one kind: ALWAYS a dropdown — the curated options plus
 * the configured value (which may predate the list) plus a Custom… escape
 * that swaps in the free-text field for any model id. Writes voice.set on
 * pick/apply. */
export function VoiceModelField({
  options,
  value,
  hint,
  saving,
  allowEmpty = false,
  onApply,
}: {
  options: readonly string[];
  value: string;
  hint: string;
  saving: boolean;
  allowEmpty?: boolean;
  onApply: (model: string) => void;
}) {
  const s = t().settings.voice;
  const m = t().settings.model;
  const [custom, setCustom] = useState(false);
  // The configured model may predate the curated list — keep it pickable.
  const merged = value !== '' && !options.includes(value) ? [value, ...options] : options;
  return (
    <FieldRow
      label={s.modelLabel}
      description={hint}
      control={
        custom ? (
          <TextField label={s.modelLabel} value={value} applyLabel={s.apply} applying={saving} onApply={onApply} />
        ) : (
          <SelectField
            label={s.modelLabel}
            value={value}
            placeholder={m.selectModel}
            disabled={saving}
            options={[
              ...(allowEmpty ? [{ value: '', label: s.callInherit }] : []),
              ...merged.map((mo) => ({ value: mo, label: mo })),
              { value: CUSTOM, label: m.customModel },
            ]}
            onChange={(mo) => (mo === CUSTOM ? setCustom(true) : onApply(mo))}
          />
        )
      }
    />
  );
}
