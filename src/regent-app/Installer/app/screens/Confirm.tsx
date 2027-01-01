import { DATA_DIR, isWindows } from "@/app/state";
import { CARD, Folder, Step } from "@/app/ui/Step";
import { Button } from "@/shared/ui/Button";

// Removing is destructive and one click from Apps & features, so it asks first,
// and says what stays as well as what goes. "Will it delete my keys?" is the
// only question worth answering here.
export function Confirm({
  installDir,
  onCancel,
  onUninstall,
}: {
  installDir: string;
  onCancel: () => void;
  onUninstall: () => void;
}) {
  return (
    <Step
      title="Remove Regent?"
      lead="This closes Regent and takes the program off this computer."
      footer={
        <>
          <Button data-words variant="ghost" onClick={onCancel}>
            Cancel
          </Button>
          <Button variant="danger" onClick={onUninstall}>
            Remove Regent
          </Button>
        </>
      }
    >
      <div className="grid grid-cols-[1.2fr_1fr] gap-3.5">
        <div className={`${CARD} p-5`}>
          <h2 className="text-[15px] font-[620]">What goes</h2>
          <p className="mt-1.5 text-[13px] leading-[1.55] text-text-secondary">
            The app, its engine and the regent command, with{" "}
            {isWindows ? "their shortcuts, PATH entry and place in Installed apps" : "their menu and PATH entries"}.
          </p>
          <p className="mt-3 text-xs leading-relaxed text-text-tertiary">
            <Folder dir={installDir} />
          </p>
        </div>
        <div className="rounded-xl bg-jet p-5 text-on-jet">
          <h2 className="text-[15px] font-[620]">What stays</h2>
          <p className="mt-1.5 text-[13px] leading-[1.55] opacity-80">
            Your settings, keys, chats and memories. Delete the folder yourself if you want them gone.
          </p>
          <p className="mt-3 text-xs leading-relaxed opacity-70">
            <Folder dir={DATA_DIR} />
          </p>
        </div>
      </div>
    </Step>
  );
}
