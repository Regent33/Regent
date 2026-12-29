// A pretend model for the pictures: it speaks the OpenAI way, knows three
// made-up questions, and nothing leaves the computer. bun model.ts 5315
const TRIP = `Here is a plan for three quiet days.

1. **Friday:** arrive before noon, walk along the river, eat early.
2. **Saturday:** the market opens at 8. Buy bread and cheese, then take the 10:40 bus to the lake.
3. **Sunday:** pack first, then the museum. It is free before 11.

| Day | Costs | On foot |
|---|---|---|
| Friday | 45 | 2 h |
| Saturday | 60 | 4 h |
| Sunday | 20 | 1.5 h |

The whole trip comes to **125**. Shall I put it in your calendar?`;
const BREAD = `A good first loaf needs four things: flour, water, salt and time.

- Mix 500 g of flour, 350 g of water, 10 g of salt and 3 g of yeast.
- Let it rest overnight in the fridge.
- Bake it in a hot pot, 30 minutes with the lid and 15 without.

\`\`\`python
flour = 500
print(f"water: {flour * 0.7:.0f} g")
\`\`\`

It is done when it sounds hollow.`;
const STARS = "On a clear evening look south for three stars in a row: that is Orion's belt. Follow it down to the left and you reach Sirius, the brightest star in the sky.";
const KNOWN = [
  { ask: /river|quiet days/i, title: "Three quiet days by the river", say: TRIP },
  { ask: /bread|loaf/i, title: "A first loaf of bread", say: BREAD },
  { ask: /star|sky/i, title: "Stars to look for tonight", say: STARS },
];

const text = (content: unknown) => (typeof content === "string" ? content : JSON.stringify(content ?? ""));

Bun.serve({
  hostname: "127.0.0.1",
  port: Number(process.argv[2] ?? 5315),
  async fetch(request) {
    if (request.method === "GET") return Response.json({ data: [{ id: "quiet-one" }] });
    const { messages = [], stream } = (await request.json()) as { messages?: { role: string; content: unknown }[]; stream?: boolean };
    const all = messages.map((m) => text(m.content)).join("\n");
    const asked = text(messages.findLast((m) => m.role === "user")?.content);
    const topic = KNOWN.find((k) => k.ask.test(asked));
    const say = /ONLY the title/.test(all) ? (topic?.title ?? "A new chat") : (topic?.say ?? "Good to see you. What shall we do?");
    const usage = { prompt_tokens: 900, completion_tokens: 200 };
    if (!stream) return Response.json({ choices: [{ index: 0, message: { role: "assistant", content: say }, finish_reason: "stop" }], usage });
    const line = (value: unknown) => `data: ${typeof value === "string" ? value : JSON.stringify(value)}\n\n`;
    const words = (say.match(/\S+\s*/g) ?? []).map((content) => line({ choices: [{ index: 0, delta: { content }, finish_reason: null }] }));
    const end = line({ choices: [{ index: 0, delta: {}, finish_reason: "stop" }], usage }) + line("[DONE]");
    return new Response(words.join("") + end, { headers: { "content-type": "text/event-stream" } });
  },
});
