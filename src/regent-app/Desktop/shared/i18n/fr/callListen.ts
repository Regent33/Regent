export const callListen = {
  title: 'Voix en texte',
  hint: 'Comment Butler et Regent partout (Ctrl + Alt) vous entendent. Sur cet ordinateur, c’est gratuit et votre voix reste ici. Un service en ligne utilise votre propre clé.',
  providerLabel: 'Vous écoute avec',
  whisperNote: 'Utilise la taille et la langue de Whisper ci-dessous.',
  localLabel: 'Reconnaissance',
  localHint:
    'Automatique entend l’anglais avec Parakeet, plus rapide et moins sujet aux erreurs. Il se télécharge une fois (environ 500 Mo) s’il y a de la place, pendant que Whisper continue d’écouter. Les autres langues passent toujours par Whisper.',
  localAuto: 'Automatique',
  localWhisper: 'Whisper seul',
  privacy: 'Ce que vous dites en appel est envoyé à {provider} pour être mis par écrit.',
  modelLabel: 'Modèle',
  testLabel: 'Test',
  testHint: 'Envoie une demi-seconde de silence à {provider} pour vérifier la clé, et indique le temps mis.',
  testButton: 'Tester',
  fallback:
    'Si {provider} échoue, un autre service dont vous avez une clé entend ce tour à sa place, et cet ordinateur en dernier.',
} as const;
