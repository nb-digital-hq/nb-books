import { describe, expect, it } from 'vitest';

import type { StudyCard } from '$lib/bindings';

import { empezar, minutosDeRepaso, responder, revisar } from './sesion';

const carta = (id: string) => ({ id }) as StudyCard;

describe('la sesión de repaso', () => {
  it('devuelve al final lo que no se recuerda y solo cuenta la primera respuesta', () => {
    let s = empezar([carta('a'), carta('b')]);
    s = responder(s, 'again');
    expect(s.cola.map((t) => [t.tarjeta.id, t.repite])).toEqual([
      ['b', false],
      ['a', true]
    ]);
    s = responder(s, 'good');
    s = responder(s, 'easy');
    expect(s).toMatchObject({ cola: [], total: 2, respondidas: 2, recordadas: 1 });
  });

  it('no se rompe al responder con la cola vacía', () => {
    const vacia = empezar([]);
    expect(responder(vacia, 'good')).toBe(vacia);
  });

  it('nunca dice que se tarda cero minutos', () => {
    expect(minutosDeRepaso(1)).toBe(1);
    expect(minutosDeRepaso(25)).toBe(5);
  });
});

describe('lo que le falta a una tarjeta', () => {
  it('pide las dos caras, y distintas', () => {
    expect(revisar('¿Quién?', '', null, 0)).toBe('faltanCampos');
    expect(revisar('¿Quién?', 'quién', null, 0)).toBe('seContesta');
    expect(revisar('¿Quién?', 'Úrsula', null, 0)).toBeNull();
  });

  it('pide tres opciones distintas y que la correcta esté escrita', () => {
    expect(revisar('¿Quién?', '', ['Uno', 'Dos', '', ''], 0)).toBe('faltanOpciones');
    expect(revisar('¿Quién?', '', ['Uno', 'uno', 'Tres', ''], 0)).toBe('faltanOpciones');
    expect(revisar('¿Quién?', '', ['Uno', 'Dos', 'Tres', ''], 3)).toBe('faltanOpciones');
    expect(revisar('¿Quién?', '', ['Uno', 'Dos', 'Tres', ''], 2)).toBeNull();
  });
});
