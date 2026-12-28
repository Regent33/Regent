import { useEffect, useState } from "react";
import { launchApp, reason } from "@/app/backend";
import { isWindows, type InstallOptions } from "@/app/state";
import { Poster } from "@/app/ui/Poster";
import { Folder, Title } from "@/app/ui/Step";
import { Button } from "@/shared/ui/Button";
import { paper } from "@/shared/ui/dots/paper";

/** A silent hello: how far his mouth opens, one after the other. */
const HELLO = [1.3, 0.15, 1.15, 0.3, undefined];

export function Finish({ options }: { options: InstallOptions }) {
  const [error, setError] = useState("");
  // Starts the installed app and closes Setup.
  const launch = () => {
    setError("");
    launchApp(options.installDir).catch((e: unknown) => setError(reason(e)));
  };
  useEffect(() => {
    const ids = HELLO.map((open, i) => window.setTimeout(() => paper.dots?.speak(open), 1700 + i * 150));
    return () => ids.forEach(clearTimeout);
  }, []);

  return (
    <Poster>
      <Title className="text-[40px] leading-[1.08] font-[660] tracking-[-0.032em]">
        Regent
        <br />
        is ready
      </Title>
      <p data-words className="mt-4 max-w-73 text-[13.5px] leading-[1.55] text-text-secondary">
        {options.addToPath ? (
          <>
            Open the app to say hello, or type <span className="font-mono text-[12.5px]">regent</span> in a new terminal.
          </>
        ) : (
          "Open the app to say hello."
        )}
        {isWindows && " You can always find it in the Start menu."}
      </p>
      <Button data-words className="mt-7 h-11 px-6! text-[15px]!" onClick={launch}>
        Open Regent
      </Button>
      {error && (
        <p data-words role="alert" className="mt-3 max-w-73 text-[13px] leading-relaxed break-words text-danger select-text">
          Regent is installed, but it did not open: {error}
        </p>
      )}
      <p data-words className="mt-6 max-w-73 text-xs leading-relaxed text-text-tertiary">
        Installed in <Folder dir={options.installDir} />
      </p>
    </Poster>
  );
}
