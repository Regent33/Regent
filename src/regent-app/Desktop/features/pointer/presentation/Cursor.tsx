// Regent's cursor, for pointing and for doing: rounder than the user's own, in
// the accent, wearing the shades from the app icon. The tip sits on its
// parent's top-left corner.
export const Cursor = () => (
  <svg
    width="38"
    height="38"
    viewBox="0 0 34 34"
    aria-hidden
    className="-translate-x-[3px] -translate-y-[3px] overflow-visible text-accent drop-shadow-[0_3px_6px_rgb(0_0_0/0.35)]"
  >
    <path
      d="M3 3 8.7 29q.6 2.4 2.2.5l5.8-7.2q.6-.8 1.6-.9l10-1.2q2.4-.3.5-1.9z"
      fill="currentColor"
      stroke="#fff"
      strokeWidth="2.2"
      strokeLinejoin="round"
    />
    <g transform="translate(6.9 12.7)">
      <path d="M-.4-.2h13.8l-.9 5.1H8.9L7.3 2H5.7L4.6 4.9H.5z" fill="#0c0d0f" />
      <path d="M3.3.9h1.2L3 3.9H1.9zM10.6.9h1.1l-1.4 3H9.2z" fill="#fff" opacity=".9" />
    </g>
  </svg>
);
