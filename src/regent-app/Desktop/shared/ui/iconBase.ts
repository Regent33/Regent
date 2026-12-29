// What every inline-SVG icon shares: the 24-unit box and the stroke style.
import type { SVGProps } from 'react';

export type IconProps = SVGProps<SVGSVGElement>;

export const base = (props: IconProps) => ({
  viewBox: '0 0 24 24',
  fill: 'none',
  stroke: 'currentColor',
  strokeWidth: 1.75,
  strokeLinecap: 'round' as const,
  strokeLinejoin: 'round' as const,
  className: props.className ?? 'size-4',
  'aria-hidden': true,
  ...props,
});
