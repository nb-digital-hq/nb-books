import { describe, expect, it } from 'vitest';
import {
  analizarEstadoVistas,
  CLAVE_ESTADO_VISTAS,
  guardarEstadoVistas,
  leerEstadoVistas
} from './estadoVistas';

function almacen() {
  const datos = new Map<string, string>();
  return {
    getItem: (k: string) => datos.get(k) ?? null,
    setItem: (k: string, v: string) => void datos.set(k, v),
    datos
  };
}

describe('estado de vistas entre sesiones', () => {
  it('guarda y restaura byte a byte lo que se dejó', () => {
    const a = almacen();
    const estado = {
      destino: 'biblioteca' as const,
      pestanaBiblioteca: 'colecciones' as const,
      orden: 'title' as const,
      ascendente: true,
      filtro: { kind: 'collection' as const, value: 'c1' },
      coleccion: { id: 'c1', name: 'Clásicos' },
      estanteria: null,
      plegada: true,
      seccionDeAjustes: 'acerca',
      vistaDeEstudio: 'tableros'
    };
    guardarEstadoVistas(estado, a);
    expect(a.datos.get(CLAVE_ESTADO_VISTAS)).toBe(JSON.stringify(estado));
    const leido = leerEstadoVistas(a);
    expect(leido).toEqual({ ...estado, estanteria: undefined });
  });

  it('nunca restaura el lector ni la búsqueda', () => {
    expect(analizarEstadoVistas('{"destino":"lector"}').destino).toBeUndefined();
    expect(analizarEstadoVistas('{"destino":"buscar"}').destino).toBeUndefined();
  });

  it('descarta datos dañados o ajenos sin romper el resto', () => {
    for (const crudo of [null, '', '{', '[]', '42', 'null'])
      expect(analizarEstadoVistas(crudo)).toEqual({});
    const r = analizarEstadoVistas(
      '{"orden":"nada","ascendente":"si","plegada":true,"filtro":{"kind":"author"}}'
    );
    expect(r).toEqual({ plegada: true });
  });

  it('un filtro de colección sin su colección vuelve a toda la biblioteca', () => {
    const r = analizarEstadoVistas('{"filtro":{"kind":"collection","value":"x"}}');
    expect(r.filtro).toEqual({ kind: 'all' });
  });
});
