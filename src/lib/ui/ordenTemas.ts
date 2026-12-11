/** Orden único de presentación en NB Books: primero NB Books, luego las demás apps y al final los 30 estilos personales. */
export const GRUPOS_TEMAS = [
  'nb_books',
  'nb_hub',
  'nb_selfcare',
  'nb_sound',
  'nb_capital',
  'nb_vault',
  'nb_memory',
  'personal'
] as const;

export type GrupoDeTema = (typeof GRUPOS_TEMAS)[number];
