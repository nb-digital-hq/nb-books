import { describe, expect, it } from 'vitest';
import { en } from '$lib/i18n/locales/en';
import { es } from '$lib/i18n/locales/es';
import { type DatosDePosicion, detalleDePosicion } from './detalle-de-posicion';

const sinRitmo = () => null;
const capitulo: DatosDePosicion = {
  pagina: null,
  paginasTotales: null,
  capituloNumero: 34,
  capitulosTotales: 516,
  queda: null
};

describe('la línea de posición de la barra inferior', () => {
  it('se traduce con los mismos datos al cambiar de idioma, sin reabrir el libro', () => {
    expect(detalleDePosicion(capitulo, es.lector, sinRitmo)).toBe('Capítulo 34 de 516');
    expect(detalleDePosicion(capitulo, en.lector, sinRitmo)).toBe('Chapter 34 of 516');
  });

  it('prefiere la página al capítulo y añade lo que queda', () => {
    const datos = { ...capitulo, pagina: 3, paginasTotales: 120 };
    expect(detalleDePosicion(datos, en.lector, () => '2 h left')).toBe('Page 3 of 120 · 2 h left');
  });

  it('sin cifras no escribe nada', () => {
    const vacio = { ...capitulo, capituloNumero: null };
    expect(detalleDePosicion(vacio, es.lector, sinRitmo)).toBeNull();
  });
});
