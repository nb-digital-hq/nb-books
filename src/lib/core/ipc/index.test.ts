import { describe, expect, it, vi } from 'vitest';

// El puente de Tauri no existe fuera del webview: se simula para poder probar
// la capa de acceso de forma aislada, tal y como exige
// docs/developer/testing/unit.md
const invoke = vi.hoisted(() => vi.fn());
const listen = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke }));
vi.mock('@tauri-apps/api/event', () => ({ listen }));

const { NbError, componentStates, healthCheck, onDomainEvent, urlPortada } = await import(
  './index'
);

describe('capa de acceso al runtime', () => {
  it('devuelve el informe de salud tal y como lo emite el runtime', async () => {
    invoke.mockResolvedValueOnce({ version: '1.0.0', schemaVersion: 1 });

    await expect(healthCheck()).resolves.toEqual({ version: '1.0.0', schemaVersion: 1 });
    expect(invoke).toHaveBeenCalledWith('health_check', undefined);
  });

  it('devuelve el estado de los componentes', async () => {
    invoke.mockResolvedValueOnce([{ component: 'database', state: 'READY', reasonCode: null }]);

    await expect(componentStates()).resolves.toHaveLength(1);
    expect(invoke).toHaveBeenCalledWith('component_states', undefined);
  });

  it('traduce el error del runtime a NbError conservando el código canónico', async () => {
    invoke.mockRejectedValueOnce({ code: 'SCHEMA_MISMATCH' });

    await expect(healthCheck()).rejects.toBeInstanceOf(NbError);

    invoke.mockRejectedValueOnce({ code: 'SCHEMA_MISMATCH' });
    await expect(healthCheck()).rejects.toMatchObject({ code: 'SCHEMA_MISMATCH' });
  });

  it('clasifica como INTERNAL cualquier fallo que se salte el contrato', async () => {
    // Un fallo sin código canónico significa que algo no pasó por el tipo de
    // dominio de Rust. No se propaga su contenido: podría filtrar rutas del
    // usuario. Ver docs/architecture/ipc-contracts.md
    invoke.mockRejectedValueOnce('fallo al abrir /home/alguien/Documentos/libro.pdf');

    const fallo = await healthCheck().catch((e: unknown) => e);

    expect(fallo).toMatchObject({ code: 'INTERNAL' });
    expect(String(fallo)).not.toContain('/home/alguien');
  });

  it('entrega al consumidor solo la carga útil del evento', async () => {
    const recibidos: unknown[] = [];
    listen.mockImplementationOnce((_evento: string, handler: (e: { payload: unknown }) => void) => {
      handler({ payload: { type: 'ComponentStateChanged', component: 'database' } });
      return Promise.resolve(() => undefined);
    });

    await onDomainEvent('ComponentStateChanged', (event) => recibidos.push(event));

    expect(listen).toHaveBeenCalledWith('ComponentStateChanged', expect.any(Function));
    expect(recibidos).toEqual([{ type: 'ComponentStateChanged', component: 'database' }]);
  });
});

describe('identidad de los recursos visuales', () => {
  it('la URL es estable en la sesión y una revisión cambia solo su versión', () => {
    const primera = urlPortada('libro', 'edicion con espacios', 400);
    expect(primera).toBe(urlPortada('libro', 'edicion con espacios', 400));
    expect(primera).toMatch(/edicion%20con%20espacios\/400\?s=[a-z0-9]+$/);
    expect(urlPortada('libro', 'edicion con espacios', 400, 2)).toBe(`${primera}&v=2`);
  });

  it('reabrir la interfaz no reutiliza una respuesta inmutable de la sesión anterior', async () => {
    vi.resetModules();
    const reloj = vi.spyOn(Date, 'now').mockReturnValue(1000);
    try {
      const anterior = await import('./index');
      const urlAnterior = anterior.urlPortada('libro', 'edicion', 400);
      reloj.mockReturnValue(2000);
      vi.resetModules();
      const siguiente = await import('./index');
      expect(siguiente.urlPortada('libro', 'edicion', 400)).not.toBe(urlAnterior);
    } finally {
      reloj.mockRestore();
    }
  });
});
