export const generation = {
  title: 'Bild, Video, Ton',
  description:
    'Wer Bilder, KI-Videoclips, Musik und Töne macht. Die auf deinem eigenen Computer sind kostenlos und laufen offline. Die im Netz kosten Geld, deshalb zeigt Regent vorher den Preis und fragt, auch im Auto-Modus. Videos aus Regent Create kosten nichts und brauchen nichts davon.',
  image: 'Bilder',
  video: 'KI-Videoclips',
  audio: 'Musik und Töne',
  provider: 'Anbieter',
  providers: {
    '': 'Jedes Mal fragen',
    openrouter: 'OpenRouter',
    openai: 'OpenAI',
    chatgpt: 'ChatGPT-Abo (über Codex)',
    higgsfield: 'Higgsfield',
    comfyui: 'ComfyUI (kostenlos, auf deinem Computer)',
    webui: 'Stable Diffusion WebUI (kostenlos, auf deinem Computer)',
    localai: 'LocalAI (kostenlos, auf deinem Computer)',
    custom: 'Eigene Adresse',
  },
  planHint:
    'Macht OpenAIs eigenes Programm Codex auf diesem Computer, angemeldet mit deinem ChatGPT-Konto. Bilder verbrauchen etwas vom Codex-Limit deines Abos und kosten nichts extra. Kein ChatGPT-Abo macht Videos.',
  model: 'Modell',
  modelHint: 'Sein genauer Name in der Modellliste des Anbieters.',
  modelPlaceholder: 'Hersteller/Modell',
  running: 'Läuft unter {address}.',
  notRunning: 'Läuft nicht.',
  example: 'z. B. {name}',
  checkAgain: 'Neu prüfen',
  own: {
    comfyui: {
      model: 'Workflow',
      modelHint:
        'Wähle in ComfyUI Export (API), schreibe {{prompt}} an die Stelle für den Text ({{lyrics}} für einen Liedtext) und speichere es als .json-Datei im Ordner workflows im eigenen Ordner von Regent (.regent). Trage hier den Namen der Datei ein, ohne .json.',
      addressHint: 'Lass es leer, wenn ComfyUI auf diesem Computer unter seiner üblichen Adresse läuft.',
    },
    webui: {
      model: 'Checkpoint',
      modelHint: 'Sein Name, wie ihn das WebUI-Fenster zeigt. Forge und SD.Next gehen auch.',
      addressHint:
        'Starte die WebUI mit --api. Lass es leer, wenn sie auf diesem Computer unter ihrer üblichen Adresse läuft.',
    },
    localai: {
      model: 'Modell',
      modelHint: 'Der Name eines Modells, das du dafür in LocalAI installiert hast.',
      addressHint: 'Lass es leer, wenn LocalAI auf diesem Computer unter seiner üblichen Adresse läuft.',
    },
  },
  address: 'Adresse',
  addressHint:
    'Ein Server, der Bildanfragen wie OpenAI annimmt. Braucht er einen Schlüssel, speichere ihn unter API-Schlüssel, Anbieter für Bilder.',
  keysTitle: 'Schlüssel',
  apply: 'Anwenden',
} as const;
