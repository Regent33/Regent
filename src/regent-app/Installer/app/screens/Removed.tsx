import { Poster } from "@/app/ui/Poster";
import { DATA_DIR } from "@/app/state";
import { Folder, Title } from "@/app/ui/Step";
import { Button } from "@/shared/ui/Button";

export function Removed({ onClose }: { onClose: () => void }) {
  return (
    <Poster>
      <Title className="text-[40px] leading-[1.08] font-[660] tracking-[-0.032em]">
        Regent
        <br />
        is removed
      </Title>
      <p data-words className="mt-4 max-w-73 text-[13.5px] leading-[1.55] text-text-secondary">
        Your settings, keys, chats and memories are still here, in case you come back. Delete this folder if you want
        them gone too.
      </p>
      <Button data-words className="mt-7 h-11 px-6! text-[15px]!" onClick={onClose}>
        Close
      </Button>
      <p data-words className="mt-6 max-w-73 text-xs leading-relaxed text-text-tertiary">
        Kept in <Folder dir={DATA_DIR} />
      </p>
    </Poster>
  );
}
