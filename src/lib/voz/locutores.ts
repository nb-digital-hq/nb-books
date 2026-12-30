/**
 * Los locutores: voces naturales y ligeras que se calculan en este equipo.
 *
 * Contrato: `docs/architecture/voice-services.md`, sección 5.5.
 */

import { synthesizeNeuralSpeech } from '$core/ipc';
import type { AnnouncerStyle } from '$lib/bindings';

import { VozDeArchivo } from './archivo';
import type { DeclaracionDeVoz, OpcionesDeVoz, Tramo, VozDisponible } from './contrato';

const SIN_PREGUNTAR: DeclaracionDeVoz = {
  id: 'locutores',
  disponible: false,
  motivo: 'sin-locutores',
  necesitaRed: false,
  marcaPorPalabra: false
};

export class VozDeLocutores extends VozDeArchivo {
  private declaracion: DeclaracionDeVoz = SIN_PREGUNTAR;

  private catalogo: VozDisponible[] = [];

  /** Le pregunta al runtime cuáles hay instalados. No carga ninguno. */
  async preparar(): Promise<DeclaracionDeVoz> {
    try {
      const { announcers } = await import('$core/ipc/voz');
      const vista = await announcers();
      this.catalogo = vista.voices
        .filter((voz) => voz.installed)
        .map((voz) => ({ id: voz.id, nombre: voz.name, idioma: voz.language }));
      const disponible = vista.supported && this.catalogo.length > 0;
      this.declaracion = {
        ...SIN_PREGUNTAR,
        disponible,
        motivo: disponible ? undefined : vista.supported ? 'sin-locutores' : 'sin-recursos'
      };
    } catch {
      this.catalogo = [];
      this.declaracion = SIN_PREGUNTAR;
    }
    return this.declaracion;
  }

  declarar(): DeclaracionDeVoz {
    return this.declaracion;
  }

  voces(): VozDisponible[] {
    return this.catalogo;
  }

  protected pedir(tramo: Tramo, opciones: OpcionesDeVoz): Promise<string> {
    return synthesizeNeuralSpeech(tramo.texto, opciones.voz ?? null, opciones.velocidad);
  }
}

const DE_FABRICA: AnnouncerStyle = { expresion: 'natural', pausas: 'normales', tono: 0 };

/** Cómo leen, tal como está en la preferencia `announcer_style`. */
export function leerEstilo(guardado: string): AnnouncerStyle {
  try {
    return { ...DE_FABRICA, ...(JSON.parse(guardado) as Partial<AnnouncerStyle>) };
  } catch {
    return DE_FABRICA;
  }
}
