// A step of Regent's in words, by the tool it used. The App has the same names
// in nine languages (Desktop/shared/i18n/*/toolNames.ts); the ones left out
// here read well enough as they are.
const WORDS: Readonly<Record<string, string>> = {
  terminal: "Run a command",
  read_file: "Read a file",
  read_document: "Read a document",
  write_file: "Write a file",
  file_edit: "Edit a file",
  apply_patch: "Edit files",
  glob: "Find files",
  ls: "Look in a folder",
  web_fetch: "Read a web page",
  open_url: "Open",
  computer_use: "Screen and mouse",
  control_app: "Control an app",
  vision_analyze: "Look at a picture",
  create_document: "Make a document",
  create_project: "New creation",
  image_generation: "Make a picture",
  video_generation: "Make a clip",
  audio_generation: "Make a sound",
  schedule_task: "Schedule",
  delegate_task: "Agents",
  background_task: "Background job",
  todo_write: "Plan",
  ask_user: "Question",
  load_tools: "Get more tools",
  regent: "Regent's own settings",
  review_3d: "Check 3D work",
  try_page: "Try the page",
};

export function toolWords(tool: string): string {
  if (Object.hasOwn(WORDS, tool)) return WORDS[tool] ?? tool;
  // `mcp__linear__create_issue`: the connector, then what it did.
  const words = tool
    .replace(/^mcp__?/, "")
    .replace(/__/g, ": ")
    .replace(/[_-]+/g, " ")
    .trim();
  return words.charAt(0).toUpperCase() + words.slice(1);
}
