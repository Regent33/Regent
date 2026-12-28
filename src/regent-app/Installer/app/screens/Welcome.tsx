import { Folder } from "@/app/ui/Step";
import { Poster } from "@/app/ui/Poster";
import { Button } from "@/shared/ui/Button";
import { Wordmark } from "@/shared/ui/dots/Wordmark";

export function Welcome({
  onNext,
  existingInstall,
  onUninstall,
}: {
  onNext: () => void;
  /** Set when Regent is already on this machine (macOS and Linux). The offer
   *  under the button is the only door to removing it there, since nothing like
   *  Apps & features exists to open it from. */
  existingInstall: string | null;
  onUninstall: () => void;
}) {
  return (
    <Poster>
      <Wordmark />
      <p data-words className="-mt-3 text-xl tracking-[-0.005em] text-text-secondary">
        Built to serve.
      </p>
      <p data-words className="mt-5 max-w-73 text-[13.5px] leading-[1.55] text-text-secondary">
        This installs the app and the <span className="font-mono text-[12.5px]">regent</span> command. Everything is in
        this file, so there is nothing more to download.
      </p>
      <Button data-words className="mt-7 h-11 px-6! text-[15px]!" onClick={onNext}>
        {existingInstall ? "Install again" : "Set up Regent"}
      </Button>
      {existingInstall && (
        <p data-words className="mt-5 max-w-73 text-xs leading-relaxed text-text-tertiary">
          Regent is already in <Folder dir={existingInstall} />.{" "}
          <button
            type="button"
            onClick={onUninstall}
            className="cursor-pointer font-[550] text-text-secondary underline underline-offset-4 hover:text-text-primary"
          >
            Remove it instead
          </button>
        </p>
      )}
    </Poster>
  );
}
