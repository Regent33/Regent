import { BrandHeader } from "@shared/ui/brand/BrandHeader.tsx";
import { SelectList } from "@shared/ui/components/SelectList.tsx";
import { palette } from "@shared/ui/tokens/theme.ts";
// The interactive first-run wizard: staged arrow-key pickers (provider →
// model → key → confirm) with type-to-filter and Esc-to-go-back, like the chat's.
// The address is asked for a server you run only; every other provider's is
// encoded in the deacon (`regent setup --base-url` covers the rare override).
import { Box, Text, useApp, useInput } from "ink";
import { useState } from "react";
import { localModels, oddKey, PLAN, type ProviderInfo, serverAddress } from "../domain/catalog.ts";
import { modelChoices, providerChoices } from "../domain/choices.ts";
import { ownFolder, typedFolder, whyNot } from "../domain/ownFolder.ts";
import { LOCAL_PROVIDERS } from "../domain/providerKeys.ts";
import { KeyStep, modelHint, Row, Step, Typed } from "./SetupStep.tsx";

export interface WizardResult {
  readonly provider: string;
  /** Empty for the ChatGPT plan: its models are known after the sign-in. */
  readonly model: string;
  readonly key: string;
  /** Where a server you run is, unless it is at its usual place. */
  readonly baseUrl: string;
  /** Free-text self-introduction — persisted to the `about` persona row. */
  readonly about: string;
  /** Chosen data directory (defaults to the resolved home). */
  readonly home: string;
}

interface SetupWizardProps {
  readonly catalog: readonly ProviderInfo[];
  /** The home the CLI resolved (default target + shown as the placeholder). */
  readonly defaultHome: string;
  /** The server that is set up now: its address stands there to be kept. */
  readonly now?: { readonly kind: string; readonly address: string } | undefined;
  readonly onDone: (result: WizardResult | null) => void;
}

type Stage = "provider" | "address" | "model" | "key" | "home" | "about" | "confirm";

export function SetupWizard({ catalog, defaultHome, now, onDone }: SetupWizardProps) {
  const { exit } = useApp();
  const [stage, setStage] = useState<Stage>("provider");
  const [idx, setIdx] = useState(0);
  const [filter, setFilter] = useState("");
  const [provider, setProvider] = useState<ProviderInfo | null>(null);
  const [model, setModel] = useState("");
  const [key, setKey] = useState("");
  const [home, setHome] = useState("");
  const [about, setAbout] = useState("");
  const [address, setAddress] = useState("");
  const [problem, setProblem] = useState("");
  // The models a server you run has; undefined when it doesn't answer.
  const [installed, setInstalled] = useState<readonly string[] | undefined>([]);

  const finish = (result: WizardResult | null) => {
    onDone(result);
    exit();
  };

  const folder = ownFolder(typedFolder(home, defaultHome), defaultHome);
  const server = LOCAL_PROVIDERS.has(provider?.name ?? "") ? provider?.name : undefined;
  const plan = provider?.name === PLAN.name;
  const providerRows = providerChoices(catalog, filter);
  const models = server ? (installed ?? []) : (provider?.models ?? []);
  const modelRows = modelChoices(provider?.name ?? "", models, filter);

  useInput((input, keyev) => {
    const rows = stage === "provider" ? providerRows.length : modelRows.length;
    if (keyev.upArrow) return setIdx((i) => Math.max(0, i - 1));
    if (keyev.downArrow) return setIdx((i) => Math.min(Math.max(0, rows - 1), i + 1));
    setProblem("");
    if (keyev.escape) {
      if (stage === "provider") return finish(null);
      setFilter("");
      setIdx(0);
      if (stage === "model") setStage(server ? "address" : "provider");
      else if (stage === "address") setStage("provider");
      else if (stage === "key") setStage("model");
      else if (stage === "home") setStage(provider?.needs_key ? "key" : "model");
      else if (stage === "about") setStage(plan ? "provider" : "home");
      else setStage("about");
      return;
    }
    if (keyev.return) {
      if (stage === "provider") {
        const row = providerRows[idx];
        if (!row) return;
        setProvider(row.provider);
        setAddress(row.label === now?.kind ? now.address : "");
        setFilter("");
        setIdx(0);
        // The plan's sign-in belongs to the usual folder, so that isn't asked.
        if (row.label === PLAN.name) setHome("");
        if (row.label === PLAN.name) setStage("about");
        else setStage(LOCAL_PROVIDERS.has(row.label) ? "address" : "model");
      } else if (stage === "address" && server) {
        const base = serverAddress(server, address);
        if (!base) return setProblem("That is no address. One looks like http://localhost:8080");
        setInstalled([]);
        void localModels(server, base).then(setInstalled);
        setStage("model");
      } else if (stage === "model") {
        // A filtered pick — or, with no matching row, the typed text itself
        // (free-text model ids; also the whole flow for ollama's empty list).
        const picked = modelRows[idx]?.label ?? filter.trim();
        if (picked === "") return;
        setModel(picked);
        setFilter("");
        setStage(provider?.needs_key ? "key" : "home");
      } else if (stage === "key") {
        const odd = oddKey(provider, key);
        if (odd && problem === "") return setProblem(odd);
        setStage("home");
      } else if (stage === "home") {
        const why = whyNot(folder);
        if (why) return setProblem(`${why}. Type another one.`);
        setStage("about");
      } else if (stage === "about") {
        setStage("confirm");
      } else if (provider) {
        finish({
          provider: provider.name,
          model: plan ? "" : model,
          key: provider.needs_key ? key : "",
          baseUrl: server && address.trim() ? (serverAddress(server, address) ?? "") : "",
          about: about.trim(),
          home: folder,
        });
      }
      return;
    }
    if (keyev.backspace || keyev.delete) {
      if (stage === "key") setKey((k) => k.slice(0, -1));
      else if (stage === "address") setAddress((a) => a.slice(0, -1));
      else if (stage === "home") setHome((h) => h.slice(0, -1));
      else if (stage === "about") setAbout((a) => a.slice(0, -1));
      else setFilter((f) => f.slice(0, -1));
      setIdx(0);
      return;
    }
    if (input && !keyev.ctrl && !keyev.meta) {
      if (stage === "key") setKey((k) => k + input);
      else if (stage === "address") setAddress((a) => a + input);
      else if (stage === "home") setHome((h) => h + input);
      else if (stage === "about") setAbout((a) => a + input);
      else if (stage !== "confirm") {
        setFilter((f) => f + input);
        setIdx(0);
      }
    }
  });

  return (
    <Box flexDirection="column" paddingX={1}>
      {/* The list of providers needs the room in an ordinary 80x24 window. */}
      {(process.stdout.rows ?? 24) >= 28 ? <BrandHeader /> : null}
      <Box borderStyle="round" borderColor={palette.teal} paddingX={1} alignSelf="flex-start">
        <Text bold>♚ Regent Setup</Text>
      </Box>
      {stage === "provider" && (
        <Step
          title="Provider"
          filter={filter}
          hint="↑↓ choose · type to filter · Enter select · Esc cancel"
        >
          <SelectList rows={providerRows} selected={idx} />
          {providerRows.length === 0 ? <Text>{"  nothing by that name"}</Text> : null}
        </Step>
      )}
      {stage === "address" && server && (
        <Step
          title={`Where ${server} runs`}
          hint="its address · Enter keeps the usual one · Esc back"
          problem={problem}
        >
          <Typed value={address} usual={serverAddress(server, "") ?? ""} />
        </Step>
      )}
      {stage === "model" && provider && (
        <Step
          title={`Model from ${provider.name}`}
          filter={filter}
          hint={modelHint(
            modelRows.length > 0,
            server,
            installed,
            (server && serverAddress(server, address)) || "",
          )}
        >
          <SelectList rows={modelRows} selected={idx} />
        </Step>
      )}
      {stage === "key" && provider && <KeyStep provider={provider} typed={key} problem={problem} />}
      {stage === "home" && (
        <Step
          title="Where Regent keeps his things"
          hint="your settings, keys, chats and memory · Enter keeps the default · Esc back"
          problem={problem}
        >
          <Typed value={home} usual={defaultHome} />
        </Step>
      )}
      {stage === "about" && (
        <Step
          title="Tell me about yourself"
          hint="name, what you do, how you like to be helped · Enter continues · empty skips · Esc back"
        >
          <Typed value={about} usual={'e.g. "I\'m Sam, I make games, and I like short answers"'} />
        </Step>
      )}
      {stage === "confirm" && provider && (
        <Step
          title="Review"
          hint={
            plan
              ? "Enter saves and opens the sign-in in your browser · Esc goes back"
              : "Enter saves · Esc goes back"
          }
        >
          <Row name="provider" value={provider.name} />
          {server ? <Row name="address" value={serverAddress(server, address) ?? ""} /> : null}
          <Row name="model" value={plan ? "the first one your plan has" : model} />
          <Text>
            {"  api key   "}
            {key === "" ? (
              <Text color={provider.needs_key ? palette.gold : palette.grey}>
                {provider.needs_key
                  ? "none yet: Regent can't answer until you add one with `regent keys set`"
                  : "not needed"}
              </Text>
            ) : (
              "set"
            )}
          </Text>
          <Row name="folder" value={folder} />
        </Step>
      )}
    </Box>
  );
}
