// The one "a job is working" mark, shared by the card, the sidebar row and
// the titlebar chip. A small ring with a teal arc: it turns while motion is
// allowed and holds still under reduced motion, where the ring alone still
// says "working" next to its text.
export function JobSpinner({ className = 'size-3', still = false }: { className?: string; still?: boolean }) {
  return (
    <span
      aria-hidden
      className={`inline-block shrink-0 rounded-full border-[1.5px] border-stroke-primary border-t-accent ${still ? '' : 'motion-safe:animate-spin'} ${className}`}
    />
  );
}
