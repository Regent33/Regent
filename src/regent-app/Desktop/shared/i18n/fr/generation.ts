export const generation = {
  title: 'Image, vidéo, son',
  description:
    'Qui fait les images, les clips vidéo par IA, la musique et les sons. Ceux de votre propre ordinateur sont gratuits et marchent hors ligne. Ceux en ligne coûtent de l’argent, alors Regent montre le prix et demande d’abord, même en mode Auto. Les vidéos faites avec Regent Create ne coûtent rien et n’ont besoin de rien ici.',
  image: 'Images',
  video: 'Clips vidéo par IA',
  audio: 'Musique et sons',
  provider: 'Fournisseur',
  providers: {
    '': 'Me demander à chaque fois',
    openrouter: 'OpenRouter',
    openai: 'OpenAI',
    chatgpt: 'Forfait ChatGPT (via Codex)',
    higgsfield: 'Higgsfield',
    comfyui: 'ComfyUI (gratuit, sur votre ordinateur)',
    webui: 'Stable Diffusion WebUI (gratuit, sur votre ordinateur)',
    localai: 'LocalAI (gratuit, sur votre ordinateur)',
    custom: 'Ma propre adresse',
  },
  planHint:
    'Faites par Codex, le programme d’OpenAI, sur cet ordinateur, avec ton compte ChatGPT. Les images utilisent une part de la limite Codex de ton forfait et ne coûtent rien de plus. Aucun forfait ChatGPT ne fait de vidéo.',
  model: 'Modèle',
  modelHint: 'Son nom exact dans la liste des modèles du fournisseur.',
  modelPlaceholder: 'éditeur/modèle',
  running: 'En marche sur {address}.',
  notRunning: 'Pas en marche.',
  example: 'ex. {name}',
  checkAgain: 'Revérifier',
  own: {
    comfyui: {
      model: 'Workflow',
      modelHint:
        'Dans ComfyUI, choisissez Export (API), écrivez {{prompt}} là où va le texte ({{lyrics}} pour les paroles d’une chanson), et enregistrez-le en fichier .json dans le dossier workflows du dossier de Regent (.regent). Écrivez ici le nom du fichier, sans .json.',
      addressHint: 'Laissez vide si ComfyUI tourne sur cet ordinateur à son adresse habituelle.',
    },
    webui: {
      model: 'Checkpoint',
      modelHint: 'Son nom tel que la fenêtre WebUI l’affiche. Forge et SD.Next marchent aussi.',
      addressHint:
        'Lancez WebUI avec --api. Laissez vide s’il tourne sur cet ordinateur à son adresse habituelle.',
    },
    localai: {
      model: 'Modèle',
      modelHint: 'Le nom d’un modèle que vous avez installé dans LocalAI pour cela.',
      addressHint: 'Laissez vide si LocalAI tourne sur cet ordinateur à son adresse habituelle.',
    },
  },
  address: 'Adresse',
  addressHint:
    'Un serveur qui accepte les demandes d’images d’OpenAI. S’il faut une clé, enregistrez-la dans Clés API, sous Fournisseurs d’images.',
  keysTitle: 'Clés',
  apply: 'Appliquer',
} as const;
