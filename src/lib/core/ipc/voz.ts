/**
 * Los comandos de la voz que **no hacen falta para arrancar**: el estado del
 * modelo neuronal y preparar audio.
 *
 * # Por qué están aparte y no en `index.ts`
 *
 * Porque `index.ts` lo importa la pantalla principal, así que todo lo que hay
 * dentro entra en el paquete de arranque, que tiene un presupuesto de 250 KB
 * (`performance-budgets.md`, sección 4.11). Estos siete comandos no los llama
 * nadie hasta que alguien abre el panel de voz de un documento, y con ellos
 * dentro el arranque se pasaba del presupuesto.
 *
 * **La regla no cambia**: el puente se sigue invocando solo desde `$core/ipc`, que
 * es una carpeta en lugar de un archivo. Lo que cruza el puente pasa
 * por `call`, con su contrato de errores y su registro, exactamente igual.
 *
 * Contrato: `docs/architecture/ipc-contracts.md`.
 */

import type {
  Announcers,
  Audiobook,
  AudiobookLine,
  AudiobookShelf,
  AudioEstimate,
  AudioJob,
  AudioQueued,
  AudioScope,
  Navigation,
  NeuralVoice,
  PreparedAudio,
  SpeedTest
} from '$lib/bindings';

import { call } from './index';

/**
 * La voz neuronal local: qué modelo es, si está instalado y si esta máquina lo
 * mueve.
 *
 * No carga ni mide nada: enseña lo que dio la última prueba de velocidad.
 */
export function neuralVoice(): Promise<NeuralVoice> {
  return call<NeuralVoice>('neural_voice');
}

/** Los locutores: quiénes son, cuáles están instalados y si este equipo los ejecuta. */
export function announcers(): Promise<Announcers> {
  return call<Announcers>('announcers');
}

/** Ejecuta la prueba de velocidad de un modelo instalado, de voz o de IA, y la guarda. */
export function runSpeedTest(id: string): Promise<SpeedTest> {
  return call<SpeedTest>('run_speed_test', { id });
}

/**
 * Lo que costaría preparar el audio de un capítulo o de un libro.
 *
 * Se pide **antes** de ofrecer empezar: quien va a esperar cuarenta minutos tiene
 * que saberlo antes de empezar a esperar.
 */
export function estimateAudio(scope: AudioScope, voice: string | null): Promise<AudioEstimate> {
  return call<AudioEstimate>('estimate_audio', { scope, voice });
}

/**
 * Sintetiza una muestra corta **del propio libro**, y devuelve la ruta del audio.
 *
 * Del libro y no una frase de ejemplo: quien va a esperar merece oír antes cómo
 * suena la voz diciendo sus nombres propios y su puntuación.
 */
export function sampleAudio(scope: AudioScope, voice: string | null): Promise<string> {
  return call<string>('sample_audio', { scope, voice });
}

/** El índice de un libro, para elegir capítulos que preparar sin abrirlo. */
export function audioChapters(editionId: string): Promise<Navigation> {
  return call<Navigation>('audio_chapters', { editionId });
}

/** Empieza a preparar, en segundo plano. El avance llega por `AudioJobProgress`. */
export function startAudio(scope: AudioScope, voice: string | null): Promise<void> {
  return call<void>('start_audio', { scope, voice });
}

/**
 * Encola el libro entero de cada obra de una colección.
 *
 * Devuelve **cuántas entraron**, que no tiene por qué ser cuántas hay: lo que no
 * cabe en el presupuesto de lo derivado no se encola, y eso se enseña.
 */
export function startAudioCollection(collectionId: string, voice: string | null): Promise<number> {
  return call<number>('start_audio_collection', { collectionId, voice });
}

/** Encola en orden los libros de una serie completa. */
export function startAudioSeries(series: string, voice: string | null): Promise<number> {
  return call<number>('start_audio_series', { series, voice });
}

/** Los que esperan turno detrás del que se prepara ahora. */
export function audioQueue(): Promise<AudioQueued[]> {
  return call<AudioQueued[]>('audio_queue');
}

/** Corta la preparación y vacía la cola. No deja nada a medias. */
export function cancelAudio(): Promise<void> {
  return call<void>('cancel_audio');
}

/** Lo que se está preparando ahora, si hay algo. */
export function audioJob(): Promise<AudioJob | null> {
  return call<AudioJob | null>('audio_job');
}

/** El audio preparado de un alcance, con sus marcas para seguir el texto. */
export function preparedAudio(
  scope: AudioScope,
  voice: string | null
): Promise<PreparedAudio | null> {
  return call<PreparedAudio | null>('prepared_audio', { scope, voice });
}

/**
 * Quita el audio preparado de un alcance -un capítulo o el libro entero-. Lo demás
 * de ese libro se queda.
 */
export function forgetAudio(scope: AudioScope): Promise<void> {
  return call<void>('forget_audio', { scope });
}

/** Los audiolibros de este equipo, con la ficha de sus libros. */
export function audiobooks(limit: number, offset = 0): Promise<AudiobookShelf> {
  return call<AudiobookShelf>('audiobooks', { limit, offset });
}

/** Un audiolibro listo para sonar: su archivo, sus capítulos y por dónde se iba. */
export function audiobook(sectionId: string): Promise<Audiobook | null> {
  return call<Audiobook | null>('audiobook', { sectionId });
}

/** Las frases de alrededor de un instante, para seguir lo que suena. */
export function audiobookLines(
  sectionId: string,
  atMs: number,
  limit: number
): Promise<AudiobookLine[]> {
  return call<AudiobookLine[]>('audiobook_lines', { sectionId, atMs, limit });
}

/** Apunta por dónde se va escuchando. */
export function saveListening(sectionId: string, positionMs: number): Promise<void> {
  return call<void>('save_listening', { sectionId, positionMs });
}
