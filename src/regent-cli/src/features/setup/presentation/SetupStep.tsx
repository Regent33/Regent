import { nothingAt, type ProviderInfo } from "@features/setup/domain/catalog.ts";
import { palette } from "@shared/ui/tokens/theme.ts";
// The frame of one setup step, and what its line of help says. Split from
// SetupWizard (file-size rule).
import { Box, Text } from "ink";
import type { ReactNode } from "react";

export const Row = ({ name, value }: { name: string; value: string }) => (
  <Text>
    {`  ${name.padEnd(10)}`}
    <Text color={palette.teal}>{value}</Text>
  </Text>
);

/** What was typed so far, or what an empty line stands for. */
export const Typed = ({ value, usual }: { value: string; usual: string }) => (
  <Text>
    {"  "}
    {value === "" ? <Text color={palette.grey}>{usual}</Text> : value}
  </Text>
);

export function Step(props: {
  readonly title: string;
  readonly hint: string;
  readonly filter?: string;
  /** Why what was typed can't be used. */
  readonly problem?: string;
  readonly children: ReactNode;
}) {
  return (
    <Box flexDirection="column" marginTop={1}>
      <Text bold color={palette.teal}>
        {props.title}
        {props.filter ? <Text color={palette.grey}> /{props.filter}</Text> : null}
      </Text>
      {props.children}
      {props.problem ? <Text color={palette.gold}>{`  ${props.problem}`}</Text> : null}
      <Text color={palette.grey}>{props.hint}</Text>
    </Box>
  );
}

/** What a key is, where it is made, and the one that was pasted. */
export const KeyStep = (props: {
  readonly provider: ProviderInfo;
  readonly typed: string;
  readonly problem: string;
}) => (
  <Step
    title={`API key for ${props.provider.name}`}
    hint="paste it, then Enter · without one Regent can't answer; add it later with `regent keys set` · Esc back"
    problem={props.problem}
  >
    <Text>{"  A key lets Regent use your account there. You pay them for what is used."}</Text>
    {props.provider.key_page ? (
      <Text>
        {"  Make one here: "}
        <Text color={palette.teal}>{props.provider.key_page}</Text>
      </Text>
    ) : null}
    <Text>
      {"  "}
      <Text color={palette.tealDim}>{props.provider.key_env}: </Text>
      {props.typed === "" ? (
        <Text color={palette.grey}>(none yet)</Text>
      ) : (
        "•".repeat(props.typed.length)
      )}
    </Text>
  </Step>
);

/** `server`: one you run yourself. `installed`: its models, undefined when it is off. */
export function modelHint(
  some: boolean,
  server: string | undefined,
  installed: readonly string[] | undefined,
  address: string,
): string {
  if (some)
    return "↑↓ choose · type to filter, or type any other model's id · Enter select · Esc back";
  if (server && !installed)
    return `${nothingAt(server, address)} Type the id of its model · Enter accept · Esc back`;
  if (server === "ollama")
    return "Ollama has no models yet: `ollama pull llama3.2` gets one. Type llama3.2 · Enter · Esc back";
  return "type a model's id · Enter accept · Esc back";
}
