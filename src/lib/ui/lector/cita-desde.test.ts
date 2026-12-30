import { describe, expect, it } from 'vitest';

import { citaDesde } from './estado';

describe('citaDesde', () => {
  it('un párrafo largo se basta solo', () => {
    expect(citaDesde(['  Al día siguiente salió el sol. ', 'Otro.'])).toBe(
      'Al día siguiente salió el sol.'
    );
  });

  it('un capítulo titulado con un número se une a lo que le sigue', () => {
    expect(citaDesde(['2', 'Al día siguiente había dejado de llover.', 'Otro.'])).toBe(
      '2 Al día siguiente había dejado de llover.'
    );
  });

  it('une varios diálogos cortos y se salta los vacíos', () => {
    expect(citaDesde(['—Sí.', '  ', '—No.', '—¿Y tú?'])).toBe('—Sí. —No.');
  });

  it('sin nada más detrás devuelve lo que hay, que no llega a cita', () => {
    expect(citaDesde(['FIN'])).toBe('FIN');
    expect(citaDesde([])).toBe('');
  });
});
