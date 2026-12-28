import { useHim } from "@/app/ui/Poster";
import { Title } from "@/app/ui/Step";
import { Button } from "@/shared/ui/Button";
import { paper } from "@/shared/ui/dots/paper";

/** How much of him looks over the bottom edge, in px. */
const PEEK = 232;

export function Removed({ onClose }: { onClose: () => void }) {
  useHim(() => ({ faceTop: (paper.host?.clientHeight ?? 0) - PEEK })); // a last look
  return (
    <section className="pop-page pt-16 text-center">
      <Title className="mx-auto text-[40px] font-[660] tracking-[-0.032em]">Regent is removed</Title>
      <p data-words className="mx-auto mt-3 max-w-105 text-[13.5px] leading-[1.55] text-text-secondary">
        Your settings, keys and memories are still in{" "}
        <span className="font-mono text-[12.5px] select-text">~/.regent</span>, in case you come back. Delete that folder
        if you want them gone too.
      </p>
      <Button data-words className="mt-6 h-10 px-6!" onClick={onClose}>
        Close
      </Button>
    </section>
  );
}
